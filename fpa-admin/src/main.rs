mod configuration;
mod database;
mod model;
mod window;

use gpui::QuitMode;
use gpui_platform::application;

#[tokio::main]
async fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(window::open_main_window);
}
