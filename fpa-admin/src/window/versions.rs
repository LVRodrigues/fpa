use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement,
    Styled, Task, div, px, relative, rgb,
};
use sea_orm::DatabaseConnection;
use time::{UtcOffset, macros::format_description};

use super::MainWindow;
use crate::database::{self, Version};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Section {
    ServiceTerms,
    PrivacyPolicy,
}

impl Section {
    pub(super) fn title(self) -> &'static str {
        match self {
            Self::ServiceTerms => "Termos de Serviço",
            Self::PrivacyPolicy => "Política de Privacidade",
        }
    }
}

pub(super) enum VersionList {
    Connecting,
    Loading { _task: Task<()> },
    Ready(Vec<Version>),
    Failed,
}

impl VersionList {
    pub(super) fn load(
        section: Section,
        connection: DatabaseConnection,
        cx: &mut Context<MainWindow>,
    ) -> Self {
        let query = tokio::spawn(async move {
            match section {
                Section::ServiceTerms => database::service_terms_versions(&connection).await,
                Section::PrivacyPolicy => database::privacy_policy_versions(&connection).await,
            }
        });
        // Replacing the list drops the previous task and prevents stale results from being shown.
        let task = cx.spawn(async move |window, cx| {
            let result = match query.await {
                Ok(Ok(versions)) => Self::Ready(versions),
                Ok(Err(error)) => {
                    eprintln!("Failed to load versions: {error}");
                    Self::Failed
                }
                Err(error) => {
                    eprintln!("Version query task failed: {error}");
                    Self::Failed
                }
            };
            let _ = window.update(cx, |window, cx| {
                window.versions = result;
                cx.notify();
            });
        });
        Self::Loading { _task: task }
    }

    pub(super) fn render(&self, window: &MainWindow, cx: &mut Context<MainWindow>) -> Div {
        let message = match self {
            Self::Connecting | Self::Loading { .. } => "Carregando versões…",
            Self::Failed => "Não foi possível carregar as versões.",
            Self::Ready(versions) if versions.is_empty() => "Nenhuma versão cadastrada.",
            Self::Ready(versions) => return table(window, versions, cx),
        };
        div().text_color(rgb(0x666662)).child(message)
    }
}

fn table(window: &MainWindow, versions: &[Version], cx: &mut Context<MainWindow>) -> Div {
    let section = window.section;
    let acceptance = (section == Section::ServiceTerms).then_some("Aceite");
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .when(window.selected.is_some(), |table| {
            table.min_h(px(96.0)).max_h(relative(0.35))
        })
        .text_size(px(14.0))
        .child(
            row("Versão", "Vigência (UTC)", acceptance)
                .flex_none()
                .bg(rgb(0xf7f7f5))
                .font_weight(FontWeight::SEMIBOLD),
        )
        .child(
            div()
                .id(section.title())
                .min_h_0()
                .overflow_y_scroll()
                .children(versions.iter().map(|version| {
                    let effective_at = version.effective_at.to_offset(UtcOffset::UTC);
                    let date = effective_at
                        .format(format_description!(
                            "[day]/[month]/[year] [hour]:[minute]:[second]"
                        ))
                        .unwrap_or_else(|_| effective_at.to_string());
                    let acceptance = version
                        .requires_acceptance
                        .map(|required| if required { "Sim" } else { "Não" });
                    let name = version.version.clone();
                    let selected = window
                        .selected
                        .as_ref()
                        .is_some_and(|item| item.version == name);
                    row(&name, date, acceptance)
                        .id(name.clone())
                        .cursor_pointer()
                        .when(selected, |row| {
                            row.bg(rgb(0xf8e9c3)).text_color(rgb(0x573b0b))
                        })
                        .when(!selected, |row| row.hover(|style| style.bg(rgb(0xf7f7f5))))
                        .on_click(cx.listener(move |window, _, _, cx| {
                            window.select_version(name.clone(), cx);
                        }))
                })),
        )
}

fn row(version: &str, date: impl Into<String>, acceptance: Option<&'static str>) -> Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .px_3()
        .py_3()
        .border_b_1()
        .border_color(rgb(0xe3e3df))
        .child(div().flex_1().min_w_0().child(version.to_owned()))
        .child(div().w(px(160.0)).flex_none().child(date.into()))
        .when_some(acceptance, |row, value| {
            row.child(div().w(px(54.0)).flex_none().child(value))
        })
}
