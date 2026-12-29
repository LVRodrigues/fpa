mod field;
mod publication;
mod texts;
mod versions;

use std::sync::Arc;

use gpui::prelude::FluentBuilder;
use gpui::{
    App, AppContext, Bounds, Context, CursorStyle, Decorations, Div, FontWeight, Image,
    ImageFormat, InteractiveElement, IntoElement, MouseButton, ParentElement, Render, ResizeEdge,
    StatefulInteractiveElement, Styled, Tiling, TitlebarOptions, Window, WindowBounds,
    WindowOptions, div, img, px, rgb, size,
};
use sea_orm::DatabaseConnection;

use crate::database;
use publication::Draft;
use texts::SelectedVersion;
use versions::{Section, VersionList};

pub fn open_main_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(960.0), px(640.0)), cx);
    let window = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(640.0), px(360.0))),
            titlebar: Some(TitlebarOptions {
                title: Some("FPA Admin".into()),
                ..Default::default()
            }),
            ..Default::default()
        },
        |window, cx| {
            let view = cx.new(MainWindow::new);
            let main = view.downgrade();
            window.on_window_should_close(cx, move |window, cx| {
                main.update(cx, |view, cx| view.should_close(window, cx))
                    .unwrap_or(true)
            });
            view
        },
    );
    cx.spawn(async move |cx| {
        let result = window.await;
        cx.update(|cx| match result {
            Ok(_) => cx.activate(true),
            Err(error) => {
                eprintln!("Failed to open the main window: {error:#}");
                cx.quit();
            }
        });
    })
    .detach();
}

enum DatabaseStatus {
    Connecting,
    Connected { connection: DatabaseConnection },
    Failed,
}

struct MainWindow {
    section: Section,
    versions: VersionList,
    selected: Option<SelectedVersion>,
    draft: Option<Draft>,
    preferred_locale: String,
    logo: Arc<Image>,
    database: DatabaseStatus,
}

impl MainWindow {
    fn new(cx: &mut Context<Self>) -> Self {
        let connection = tokio::spawn(database::connect());
        cx.spawn(async move |window, cx| {
            let database = match connection.await {
                Ok(Ok(database)) => DatabaseStatus::Connected {
                    connection: database,
                },
                Ok(Err(error)) => {
                    eprintln!("Database initialization failed: {error}");
                    DatabaseStatus::Failed
                }
                Err(error) => {
                    eprintln!("Database task failed: {error}");
                    DatabaseStatus::Failed
                }
            };
            let _ = window.update(cx, |window, cx| {
                window.database = database;
                window.load_versions(cx);
            });
        })
        .detach();
        Self {
            section: Section::ServiceTerms,
            versions: VersionList::Connecting,
            selected: None,
            draft: None,
            preferred_locale: "pt".into(),
            logo: Arc::new(Image::from_bytes(
                ImageFormat::Png,
                include_bytes!("fpa.png").to_vec(),
            )),
            database: DatabaseStatus::Connecting,
        }
    }

    fn load_versions(&mut self, cx: &mut Context<Self>) {
        self.selected = None;
        self.versions = match &self.database {
            DatabaseStatus::Connected { connection } => {
                VersionList::load(self.section, connection.clone(), cx)
            }
            DatabaseStatus::Connecting => VersionList::Connecting,
            DatabaseStatus::Failed => VersionList::Failed,
        };
        cx.notify();
    }

    fn select_version(&mut self, version: String, cx: &mut Context<Self>) {
        if let DatabaseStatus::Connected { connection } = &self.database {
            self.selected = Some(SelectedVersion::load(
                self.section,
                version,
                connection.clone(),
                cx,
            ));
            cx.notify();
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> Div {
        div()
            .w(px(256.0))
            .flex_none()
            .flex()
            .flex_col()
            .gap_1()
            .p_3()
            .bg(rgb(0xf7f7f5))
            .border_r_1()
            .border_color(rgb(0xe3e3df))
            .children(
                [Section::ServiceTerms, Section::PrivacyPolicy].map(|section| {
                    div()
                        .id(section.title())
                        .flex()
                        .items_center()
                        .h(px(44.0))
                        .px_3()
                        .rounded_md()
                        .when(self.draft.is_none(), |item| item.cursor_pointer())
                        .when(self.section == section, |item| {
                            item.bg(rgb(0xf8e9c3))
                                .text_color(rgb(0x573b0b))
                                .font_weight(FontWeight::SEMIBOLD)
                        })
                        .when(self.section != section && self.draft.is_none(), |item| {
                            item.hover(|style| style.bg(rgb(0xecece8)))
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            if this.draft.is_some() {
                                return;
                            }
                            this.section = section;
                            this.load_versions(cx);
                        }))
                        .child(section.title())
                }),
            )
    }

    fn status_bar(&self) -> Div {
        let (color, status) = match self.database {
            DatabaseStatus::Connecting => (0xb7790e, "Conectando ao banco de dados…"),
            DatabaseStatus::Connected { .. } => (0x228453, "Conectado ao banco de dados"),
            DatabaseStatus::Failed => (0xc53939, "Falha na conexão com o banco de dados"),
        };
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap_2()
            .h(px(36.0))
            .px_4()
            .bg(rgb(0xf7f7f5))
            .border_t_1()
            .border_color(rgb(0xe3e3df))
            .text_size(px(13.0))
            .text_color(rgb(0x555553))
            .child(div().size(px(8.0)).rounded_full().bg(rgb(color)))
            .child(status)
    }

    fn title_bar(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let controls = window.window_controls();
        div()
            .flex()
            .flex_none()
            .items_center()
            .h(px(44.0))
            .bg(rgb(0xffffff))
            .border_b_1()
            .border_color(rgb(0xe3e3df))
            .child(
                div()
                    .flex_1()
                    .h_full()
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_4()
                    .font_weight(FontWeight::SEMIBOLD)
                    .on_mouse_down(MouseButton::Left, |event, window, _| {
                        if event.click_count == 2 {
                            window.zoom_window();
                        } else {
                            window.start_window_move();
                        }
                    })
                    .child(img(self.logo.clone()).size(px(22.0)))
                    .child("FPA Admin"),
            )
            .when(controls.minimize, |bar| {
                bar.child(
                    title_button("minimize", "−")
                        .hover(|style| style.bg(rgb(0xecece8)))
                        .on_click(|_, window, _| window.minimize_window()),
                )
            })
            .when(controls.maximize, |bar| {
                let symbol = if window.is_maximized() { "❐" } else { "□" };
                bar.child(
                    title_button("maximize", symbol)
                        .hover(|style| style.bg(rgb(0xecece8)))
                        .on_click(|_, window, _| window.zoom_window()),
                )
            })
            .child(
                title_button("close", "×")
                    .hover(|style| style.bg(rgb(0xc53939)).text_color(rgb(0xffffff)))
                    .on_click(cx.listener(|view, _, window, cx| {
                        if view.should_close(window, cx) {
                            window.remove_window();
                        }
                    })),
            )
    }
}

fn title_button(id: &'static str, symbol: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(46.0))
        .h_full()
        .text_size(px(18.0))
        .child(symbol)
}

fn resize_handles(tiling: Tiling) -> Div {
    let grip = px(6.0);
    let handle = |edge, cursor| {
        div().absolute().occlude().cursor(cursor).on_mouse_down(
            MouseButton::Left,
            move |_, window, cx| {
                window.start_window_resize(edge);
                cx.stop_propagation();
            },
        )
    };
    let horizontal = |edge| {
        handle(edge, CursorStyle::ResizeUpDown)
            .left_0()
            .w_full()
            .h(grip)
    };
    let vertical = |edge| {
        handle(edge, CursorStyle::ResizeLeftRight)
            .top_0()
            .h_full()
            .w(grip)
    };
    let corner = |edge, cursor| handle(edge, cursor).size(grip * 2.0);
    div()
        .absolute()
        .inset_0()
        .when(!tiling.top, |root| {
            root.child(horizontal(ResizeEdge::Top).top_0())
        })
        .when(!tiling.bottom, |root| {
            root.child(horizontal(ResizeEdge::Bottom).bottom_0())
        })
        .when(!tiling.left, |root| {
            root.child(vertical(ResizeEdge::Left).left_0())
        })
        .when(!tiling.right, |root| {
            root.child(vertical(ResizeEdge::Right).right_0())
        })
        .when(!tiling.top && !tiling.left, |root| {
            root.child(
                corner(ResizeEdge::TopLeft, CursorStyle::ResizeUpLeftDownRight)
                    .top_0()
                    .left_0(),
            )
        })
        .when(!tiling.top && !tiling.right, |root| {
            root.child(
                corner(ResizeEdge::TopRight, CursorStyle::ResizeUpRightDownLeft)
                    .top_0()
                    .right_0(),
            )
        })
        .when(!tiling.bottom && !tiling.left, |root| {
            root.child(
                corner(ResizeEdge::BottomLeft, CursorStyle::ResizeUpRightDownLeft)
                    .bottom_0()
                    .left_0(),
            )
        })
        .when(!tiling.bottom && !tiling.right, |root| {
            root.child(
                corner(ResizeEdge::BottomRight, CursorStyle::ResizeUpLeftDownRight)
                    .bottom_0()
                    .right_0(),
            )
        })
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let compact = self.draft.is_some() && window.viewport_size().height < px(480.0);
        let handles = match window.window_decorations() {
            Decorations::Client { tiling }
                if window.is_resizable() && !window.is_maximized() && !window.is_fullscreen() =>
            {
                Some(resize_handles(tiling))
            }
            _ => None,
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x292927))
            .text_size(px(15.0))
            .on_key_down(|event, window, cx| {
                if event.keystroke.key == "tab" {
                    if event.keystroke.modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    cx.stop_propagation();
                }
            })
            .when(
                matches!(window.window_decorations(), Decorations::Client { .. }),
                |root| root.child(self.title_bar(window, cx)),
            )
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .child(self.sidebar(cx))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .when(compact, |body| body.gap_2().px_4().py_2())
                            .when(!compact, |body| body.gap_5().p_6())
                            .child(self.header(cx))
                            .when_some(self.draft.as_ref(), |body, draft| {
                                body.child(draft.render(self.section, compact, cx))
                            })
                            .when(self.draft.is_none(), |body| {
                                body.child(self.versions.render(self, cx)).children(
                                    self.selected.as_ref().map(|selected| selected.render(cx)),
                                )
                            }),
                    ),
            )
            .child(self.status_bar())
            .children(handles)
    }
}
