use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};
use sea_orm::DatabaseConnection;

use crate::database;

pub fn open_main_window(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(500.0), px(500.0)), cx);
    let window = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        |window, cx| {
            window.set_window_title("FPA Admin");
            cx.new(MainWindow::new)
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
    Connected { _database: DatabaseConnection },
    Failed,
}

struct MainWindow {
    database: DatabaseStatus,
}

impl MainWindow {
    fn new(cx: &mut Context<Self>) -> Self {
        let connection = tokio::spawn(database::connect());
        cx.spawn(async move |window, cx| {
            let database = match connection.await {
                Ok(Ok(database)) => DatabaseStatus::Connected {
                    _database: database,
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
                cx.notify();
            });
        })
        .detach();
        Self {
            database: DatabaseStatus::Connecting,
        }
    }
}

impl Render for MainWindow {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let status = match &self.database {
            DatabaseStatus::Connecting => "Connecting to the database…",
            DatabaseStatus::Connected { .. } => "Connected to the database",
            DatabaseStatus::Failed => {
                "Database connection failed. Check config.yaml and PostgreSQL."
            }
        };
        div()
            .size_full()
            .flex()
            .flex_col()
            .gap_2()
            .justify_center()
            .items_center()
            .bg(rgb(0x505050))
            .border_1()
            .border_color(rgb(0x0000ff))
            .text_xl()
            .text_color(rgb(0xffffff))
            .child("Hello, World!")
            .child(div().text_sm().child(status))
    }
}
