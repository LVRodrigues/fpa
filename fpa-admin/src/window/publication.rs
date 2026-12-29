use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Context, Div, Entity, FontWeight, InteractiveElement, ParentElement,
    PromptButton, PromptLevel, Stateful, StatefulInteractiveElement, Styled, Task, Window, div, px,
    rgb,
};
use sea_orm::{DatabaseConnection, DbErr, RuntimeErr, SqlErr};
use time::{OffsetDateTime, PrimitiveDateTime, macros::format_description};

use super::{
    DatabaseStatus, MainWindow, Section, VersionList, field::Field, texts::LanguageSelector,
};
use crate::database::{self, Publication};

enum DraftStatus {
    Loading { _task: Task<()> },
    Failed,
    Editing,
    Saving,
}

pub(super) struct Draft {
    pub(super) selector: LanguageSelector,
    version: Entity<Field>,
    effective_at: Entity<Field>,
    portuguese: Entity<Field>,
    english: Entity<Field>,
    original_portuguese: String,
    original_english: String,
    requires_acceptance: bool,
    status: DraftStatus,
    error: Option<&'static str>,
}

impl Draft {
    fn load(
        section: Section,
        connection: DatabaseConnection,
        preferred_locale: &str,
        window: &Window,
        cx: &mut Context<MainWindow>,
    ) -> Self {
        let query = tokio::spawn(async move { section.texts(&connection, None).await });
        let task = cx.spawn_in(window, async move |view, cx| {
            let result = query.await;
            let _ = cx.update(|window, cx| {
                view.update(cx, |view, cx| {
                    let Some(draft) = &mut view.draft else { return };
                    match result {
                        Ok(Ok(rows)) => {
                            for (locale, body) in rows {
                                let (field, original) = match locale.as_str() {
                                    "pt" => (&draft.portuguese, &mut draft.original_portuguese),
                                    "en" => (&draft.english, &mut draft.original_english),
                                    _ => continue,
                                };
                                original.clone_from(&body);
                                field.update(cx, |field, cx| {
                                    field.value = body;
                                    cx.notify();
                                });
                            }
                            draft.status = DraftStatus::Editing;
                            let focus = draft.version.read(cx).focus.clone();
                            window.focus(&focus, cx);
                        }
                        Ok(Err(error)) => {
                            eprintln!("Failed to load previous texts: {error}");
                            draft.status = DraftStatus::Failed;
                        }
                        Err(error) => {
                            eprintln!("Previous text query task failed: {error}");
                            draft.status = DraftStatus::Failed;
                        }
                    }
                    cx.notify();
                })
            });
        });
        Self {
            selector: LanguageSelector::new(vec!["en".into(), "pt".into()], preferred_locale),
            version: cx.new(|cx| Field::new("Ex.: 1.1", false, cx)),
            effective_at: cx.new(|cx| Field::new("Imediata ou dd/mm/aaaa hh:mm", false, cx)),
            portuguese: cx.new(|cx| Field::new("Texto em português", true, cx)),
            english: cx.new(|cx| Field::new("Texto em inglês", true, cx)),
            original_portuguese: String::new(),
            original_english: String::new(),
            requires_acceptance: true,
            status: DraftStatus::Loading { _task: task },
            error: None,
        }
    }

    fn has_unsaved_texts(&self, cx: &App) -> bool {
        self.portuguese.read(cx).value != self.original_portuguese
            || self.english.read(cx).value != self.original_english
    }

    fn publication(
        &self,
        section: Section,
        versions: &VersionList,
        cx: &App,
    ) -> Result<Publication, &'static str> {
        let version = self.version.read(cx).value.trim();
        if version.is_empty() {
            return Err("Informe o número da versão.");
        }
        if let VersionList::Ready(rows) = versions {
            if rows.iter().any(|row| row.version == version) {
                return Err("Esta versão já está cadastrada.");
            }
        }
        let date = self.effective_at.read(cx).value.trim();
        let effective_at = if date.is_empty() {
            None
        } else {
            let date = PrimitiveDateTime::parse(
                date,
                format_description!("[day]/[month]/[year] [hour]:[minute]"),
            )
            .map_err(|_| "Use dd/mm/aaaa hh:mm em UTC ou deixe a vigência em branco.")?
            .assume_utc();
            if date <= OffsetDateTime::now_utc() {
                return Err(
                    "Informe uma data futura ou deixe a vigência em branco para publicar agora.",
                );
            }
            Some(date)
        };
        if let VersionList::Ready(rows) = versions {
            if let Some(latest) = rows.first() {
                if effective_at.unwrap_or_else(OffsetDateTime::now_utc) <= latest.effective_at {
                    return Err("A vigência deve ser posterior à da última versão.");
                }
            }
        }
        let portuguese = &self.portuguese.read(cx).value;
        let english = &self.english.read(cx).value;
        if portuguese.trim().is_empty() {
            return Err("Informe o texto em português.");
        }
        if english.trim().is_empty() {
            return Err("Informe o texto em inglês.");
        }
        Ok(Publication {
            version: version.to_owned(),
            effective_at,
            requires_acceptance: (section == Section::ServiceTerms)
                .then_some(self.requires_acceptance),
            portuguese: portuguese.clone(),
            english: english.clone(),
        })
    }

    pub(super) fn render(
        &self,
        section: Section,
        compact: bool,
        cx: &mut Context<MainWindow>,
    ) -> Div {
        let message = match self.status {
            DraftStatus::Loading { .. } => Some("Carregando textos da última versão…"),
            DraftStatus::Failed => Some("Não foi possível carregar os textos da última versão."),
            DraftStatus::Saving => return div().child("Aguardando a publicação da versão…"),
            DraftStatus::Editing => None,
        };
        if let Some(message) = message {
            return div()
                .flex()
                .items_center()
                .gap_4()
                .child(message)
                .child(cancel_button(cx));
        }
        let editor = if self.selector.locale() == "pt" {
            &self.portuguese
        } else {
            &self.english
        };
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .flex_col()
            .when(compact, |form| form.gap_2())
            .when(!compact, |form| form.gap_3())
            .child(
                div()
                    .id("publication")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .when(!compact, |body| body.pb_2())
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .h_full()
                            .when(compact, |body| body.gap_2())
                            .when(!compact, |body| body.gap_4())
                            .child(
                                div()
                                    .flex()
                                    .flex_none()
                                    .gap_4()
                                    .child(label("Versão", &self.version))
                                    .child(
                                        label("Vigência (UTC)", &self.effective_at)
                                            .min_w(px(248.0)),
                                    ),
                            )
                            .when(section == Section::ServiceTerms, |form| {
                                form.child(
                                    div()
                                        .id("requires-acceptance")
                                        .flex()
                                        .flex_none()
                                        .items_center()
                                        .gap_2()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|window, _, _, cx| {
                                            if let Some(draft) = &mut window.draft {
                                                draft.requires_acceptance =
                                                    !draft.requires_acceptance;
                                                cx.notify();
                                            }
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .items_center()
                                                .justify_center()
                                                .size(px(18.0))
                                                .border_1()
                                                .rounded_sm()
                                                .border_color(rgb(0xb7790e))
                                                .when(self.requires_acceptance, |box_| {
                                                    box_.bg(rgb(0xf8e9c3)).child("✓")
                                                }),
                                        )
                                        .child("Exigir aceite da nova versão"),
                                )
                            })
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .min_h(px(if compact { 96.0 } else { 152.0 }))
                                    .child(self.selector.render(cx))
                                    .child(editor.clone()),
                            ),
                    ),
            )
            .children(self.error.map(|message| {
                div()
                    .text_size(px(14.0))
                    .text_color(rgb(0xb02a2a))
                    .child(message)
            }))
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .gap_3()
                    .child(cancel_button(cx))
                    .child(
                        button("publish", "Publicar versão", true)
                            .on_click(cx.listener(|view, _, window, cx| view.publish(window, cx))),
                    ),
            )
    }
}

fn cancel_button(cx: &mut Context<MainWindow>) -> Stateful<Div> {
    button("cancel", "Cancelar", false)
        .on_click(cx.listener(|view, _, window, cx| view.cancel_draft(window, cx)))
}

fn label(title: &'static str, field: &Entity<Field>) -> Div {
    div()
        .flex()
        .flex_col()
        .flex_1()
        .min_w_0()
        .gap_1()
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(field.clone())
}

fn button(id: &'static str, title: &'static str, primary: bool) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .px_3()
        .h(px(36.0))
        .rounded_md()
        .text_size(px(14.0))
        .font_weight(FontWeight::SEMIBOLD)
        .cursor_pointer()
        .when(primary, |button| {
            button
                .bg(rgb(0xf8e9c3))
                .text_color(rgb(0x573b0b))
                .hover(|style| style.bg(rgb(0xf2dc9f)))
        })
        .when(!primary, |button| {
            button
                .border_1()
                .border_color(rgb(0xd4d4cf))
                .hover(|style| style.bg(rgb(0xf7f7f5)))
        })
        .child(title)
}

impl MainWindow {
    fn can_discard(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
        on_confirm: impl FnOnce(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> bool {
        if window.has_active_prompt() {
            return false;
        }
        if !self
            .draft
            .as_ref()
            .is_some_and(|draft| draft.has_unsaved_texts(cx))
        {
            return true;
        }

        let answer = window.prompt(
            PromptLevel::Warning,
            "Descartar alterações?",
            Some("As edições serão perdidas."),
            &[
                PromptButton::ok("Descartar alterações"),
                PromptButton::cancel("Continuar editando"),
            ],
            cx,
        );
        cx.spawn_in(window, async move |view, cx| {
            if answer.await == Ok(0) {
                let _ = view.update_in(cx, on_confirm);
            }
        })
        .detach();
        false
    }

    pub(super) fn should_close(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        self.can_discard(window, cx, |_, window, _| window.remove_window())
    }

    fn cancel_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let discard = |view: &mut Self, _: &mut Window, cx: &mut Context<Self>| {
            view.draft = None;
            cx.notify();
        };
        if self.can_discard(window, cx, discard) {
            discard(self, window, cx);
        }
    }

    pub(super) fn header(&self, cx: &mut Context<Self>) -> Div {
        let title = div()
            .font_weight(FontWeight::SEMIBOLD)
            .text_size(px(24.0))
            .child(self.section.title());
        div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap_2()
            .child(title)
            .when(
                self.draft.is_none() && matches!(self.database, DatabaseStatus::Connected { .. }),
                |header| {
                    header.child(
                        button("new-version", "+ Nova versão", true)
                            .flex_none()
                            .on_click(cx.listener(|view, _, window, cx| {
                                if let DatabaseStatus::Connected { connection } = &view.database {
                                    view.draft = Some(Draft::load(
                                        view.section,
                                        connection.clone(),
                                        &view.preferred_locale,
                                        window,
                                        cx,
                                    ));
                                    cx.notify();
                                }
                            })),
                    )
                },
            )
    }

    fn publish(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let DatabaseStatus::Connected { connection } = &self.database else {
            return;
        };
        let Some(draft) = &mut self.draft else { return };
        if !matches!(draft.status, DraftStatus::Editing) {
            return;
        }
        let publication = match draft.publication(self.section, &self.versions, cx) {
            Ok(publication) => publication,
            Err(error) => {
                draft.error = Some(error);
                cx.notify();
                return;
            }
        };
        let message = format!(
            "Publicar a versão {} de {}?",
            publication.version,
            self.section.title()
        );
        let answer = window.prompt(
            PromptLevel::Warning,
            &message,
            Some("Após a publicação, a versão e os textos não poderão ser alterados ou excluídos."),
            &["Publicar", "Cancelar"],
            cx,
        );
        draft.status = DraftStatus::Saving;
        draft.error = None;
        cx.notify();
        let connection = connection.clone();
        cx.spawn(async move |view, cx| {
            let error = if answer.await == Ok(0) {
                match tokio::spawn(async move { database::publish(&connection, publication).await }).await {
                    Ok(Ok(())) => {
                        let _ = view.update(cx, |window, cx| {
                            window.draft = None;
                            window.load_versions(cx);
                        });
                        return;
                    }
                    Ok(Err(error)) if matches!(error.sql_err(), Some(SqlErr::UniqueConstraintViolation(_))) => {
                        Some("Já existe uma versão com esse número ou data de vigência.")
                    }
                    Ok(Err(DbErr::Exec(RuntimeErr::SqlxError(error))))
                        if error.as_database_error().is_some_and(|db| db.code().as_deref() == Some("42501")) =>
                    {
                        Some("Esta conta não tem permissão para publicar. Use uma conta administrativa.")
                    }
                    Ok(Err(error)) => {
                        eprintln!("Publication failed: {error}");
                        Some("Não foi possível publicar. Confira a vigência e as permissões do banco.")
                    }
                    Err(error) => {
                        eprintln!("Publication task failed: {error}");
                        Some("Falha ao publicar a versão.")
                    }
                }
            } else {
                None
            };
            let _ = view.update(cx, |window, cx| {
                if let Some(draft) = &mut window.draft {
                    draft.status = DraftStatus::Editing;
                    draft.error = error;
                    cx.notify();
                }
            });
        }).detach();
    }
}
