mod configuration;
mod model;

use std::{error::Error, time::Duration};

use gpui::{
    App, AppContext, Bounds, Context, IntoElement, ParentElement, QuitMode, Render, Styled, Window,
    WindowBounds, WindowOptions, div, px, rgb, size,
};
use gpui_platform::application;
use sea_orm::{ConnectOptions, Database, DatabaseConnection};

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
        let connection = tokio::spawn(prepare_connection());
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

async fn prepare_connection() -> Result<DatabaseConnection, Box<dyn Error + Send + Sync>> {
    let config = configuration::prepare()?;
    let dburl = format!(
        "{}://{}:{}@{}:{}/{}",
        &config.database.engine,
        &config.database.username,
        &config.database.password,
        &config.database.server,
        &config.database.port,
        &config.database.name,
    );
    let mut options = ConnectOptions::new(dburl);
    options
        .sqlx_logging(false)
        .max_connections(config.database.connections_max)
        .min_connections(config.database.connections_min)
        .connect_timeout(Duration::from_secs(config.database.timeout_connect))
        .acquire_timeout(Duration::from_secs(config.database.timeout_acquire))
        .idle_timeout(Duration::from_secs(config.database.timeout_idle))
        .max_lifetime(Duration::from_secs(config.database.lifetime));
    Ok(Database::connect(options).await?)
}

#[tokio::main]
async fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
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
        });
}
