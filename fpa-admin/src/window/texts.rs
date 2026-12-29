use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, ScrollHandle, SharedString,
    StatefulInteractiveElement, Styled, Task, anchored, deferred, div, px, rgb,
};
use sea_orm::{DatabaseConnection, DbErr};

use super::{MainWindow, Section};
use crate::database;

pub(super) struct SelectedVersion {
    pub(super) version: String,
    texts: Texts,
}

enum Texts {
    Loading { _task: Task<()> },
    Ready(Translations),
    Empty,
    Failed,
}

struct Translations {
    selector: LanguageSelector,
    bodies: Vec<SharedString>,
    text_scroll: ScrollHandle,
}

pub(super) struct LanguageSelector {
    locales: Vec<String>,
    current: usize,
    open: bool,
    menu_scroll: ScrollHandle,
}

impl Section {
    pub(super) async fn texts(
        self,
        connection: &DatabaseConnection,
        version: Option<&str>,
    ) -> Result<Vec<(String, String)>, DbErr> {
        match self {
            Self::ServiceTerms => database::service_terms_texts(connection, version).await,
            Self::PrivacyPolicy => database::privacy_policy_texts(connection, version).await,
        }
    }
}

impl SelectedVersion {
    pub(super) fn load(
        section: Section,
        version: String,
        connection: DatabaseConnection,
        cx: &mut Context<MainWindow>,
    ) -> Self {
        let key = version.clone();
        let query = tokio::spawn(async move { section.texts(&connection, Some(&key)).await });
        let task = cx.spawn(async move |window, cx| {
            let result = query.await;
            let _ = window.update(cx, |window, cx| {
                if let Some(selected) = &mut window.selected {
                    selected.texts = match result {
                        Ok(Ok(rows)) if rows.is_empty() => Texts::Empty,
                        Ok(Ok(rows)) => {
                            Texts::Ready(Translations::new(rows, &window.preferred_locale))
                        }
                        Ok(Err(error)) => {
                            eprintln!("Failed to load document texts: {error}");
                            Texts::Failed
                        }
                        Err(error) => {
                            eprintln!("Document text query task failed: {error}");
                            Texts::Failed
                        }
                    };
                    cx.notify();
                }
            });
        });
        Self {
            version,
            texts: Texts::Loading { _task: task },
        }
    }

    pub(super) fn render(&self, cx: &mut Context<MainWindow>) -> Div {
        match &self.texts {
            Texts::Loading { .. } => div().child("Carregando textos…"),
            Texts::Failed => div().child("Não foi possível carregar os textos desta versão."),
            Texts::Empty => div().child("Nenhum texto cadastrado para esta versão."),
            Texts::Ready(translations) => translations.render(cx),
        }
    }
}

fn language_name(locale: &str) -> &str {
    match locale {
        "pt" => "Português",
        "en" => "Inglês",
        _ => locale,
    }
}

impl Translations {
    fn new(mut rows: Vec<(String, String)>, preferred: &str) -> Self {
        rows.sort_by(|a, b| language_name(&a.0).cmp(language_name(&b.0)));
        let (locales, bodies) = rows
            .into_iter()
            .map(|(locale, body)| (locale, body.into()))
            .unzip();
        Self {
            selector: LanguageSelector::new(locales, preferred),
            bodies,
            text_scroll: ScrollHandle::new(),
        }
    }

    fn render(&self, cx: &mut Context<MainWindow>) -> Div {
        div()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .border_1()
            .border_color(rgb(0xe3e3df))
            .rounded_md()
            .child(self.selector.render(cx))
            .child(
                div()
                    .id("document-text")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.text_scroll)
                    .p_4()
                    .text_size(px(14.0))
                    .line_height(px(22.0))
                    .child(self.bodies[self.selector.current].clone()),
            )
    }
}

impl LanguageSelector {
    pub(super) fn new(locales: Vec<String>, preferred: &str) -> Self {
        let current = locales
            .iter()
            .position(|locale| locale == preferred)
            .or_else(|| locales.iter().position(|locale| locale == "pt"))
            .unwrap_or(0);
        Self {
            locales,
            current,
            open: false,
            menu_scroll: ScrollHandle::new(),
        }
    }

    pub(super) fn locale(&self) -> &str {
        &self.locales[self.current]
    }

    fn choose(&mut self, index: usize) {
        self.current = index.min(self.locales.len() - 1);
        self.open = false;
    }

    pub(super) fn render(&self, cx: &mut Context<MainWindow>) -> Div {
        let current = self.current;
        let open = self.open;
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_3()
            .px_4()
            .py_2()
            .bg(rgb(0xf7f7f5))
            .rounded_t_md()
            .text_size(px(14.0))
            .child(div().font_weight(FontWeight::SEMIBOLD).child("Idioma"))
            .child(
                div()
                    .id("language")
                    .relative()
                    .flex()
                    .items_center()
                    .justify_between()
                    .w(px(180.0))
                    .h(px(32.0))
                    .px_3()
                    .rounded_md()
                    .bg(rgb(0xffffff))
                    .border_1()
                    .border_color(rgb(0xd4d4cf))
                    .focusable()
                    .tab_stop(true)
                    .focus(|style| style.border_color(rgb(0xb7790e)))
                    .cursor_pointer()
                    .on_click(cx.listener(move |window, _, _, cx| {
                        window.set_languages_open(!open, cx);
                    }))
                    .on_key_down(
                        cx.listener(move |window, event: &gpui::KeyDownEvent, _, cx| {
                            match event.keystroke.key.as_str() {
                                "up" => window.choose_language(current.saturating_sub(1), cx),
                                "down" => window.choose_language(current + 1, cx),
                                "escape" => window.set_languages_open(false, cx),
                                _ => return,
                            }
                            cx.stop_propagation();
                        }),
                    )
                    .child(language_name(self.locale()).to_owned())
                    .child("▾")
                    .when(self.open, |button| button.child(self.menu(cx))),
            )
    }

    fn menu(&self, cx: &mut Context<MainWindow>) -> Div {
        let menu = div()
            .id("languages")
            .occlude()
            .w(px(180.0))
            .max_h(px(180.0))
            .overflow_y_scroll()
            .track_scroll(&self.menu_scroll)
            .bg(rgb(0xffffff))
            .border_1()
            .border_color(rgb(0xd4d4cf))
            .rounded_md()
            .shadow_md()
            .on_mouse_down_out(cx.listener(|window, _, _, cx| window.set_languages_open(false, cx)))
            .children(self.locales.iter().enumerate().map(|(index, locale)| {
                div()
                    .id(index)
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .when(index == self.current, |row| row.bg(rgb(0xf8e9c3)))
                    .hover(|style| style.bg(rgb(0xecece8)))
                    .on_click(
                        cx.listener(move |window, _, _, cx| window.choose_language(index, cx)),
                    )
                    .child(language_name(locale).to_owned())
            }));
        div()
            .absolute()
            .top_full()
            .left_0()
            .child(deferred(anchored().snap_to_window().child(menu)))
    }
}

impl SelectedVersion {
    fn translations(&mut self) -> Option<&mut Translations> {
        match &mut self.texts {
            Texts::Ready(translations) => Some(translations),
            _ => None,
        }
    }
}

impl MainWindow {
    fn language_selector(&mut self) -> Option<&mut LanguageSelector> {
        if let Some(draft) = &mut self.draft {
            return Some(&mut draft.selector);
        }
        self.selected
            .as_mut()?
            .translations()
            .map(|texts| &mut texts.selector)
    }

    fn set_languages_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if let Some(selector) = self.language_selector() {
            selector.open = open;
            if open {
                selector.menu_scroll.scroll_to_item(selector.current);
            }
            cx.notify();
        }
    }

    fn choose_language(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(draft) = &mut self.draft {
            draft.selector.choose(index);
        } else if let Some(texts) = self
            .selected
            .as_mut()
            .and_then(SelectedVersion::translations)
        {
            texts.selector.choose(index);
            texts.text_scroll = ScrollHandle::new();
            self.preferred_locale = texts.selector.locale().to_owned();
        }
        cx.notify();
    }
}
