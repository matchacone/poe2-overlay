pub mod currency_exchange;
pub mod error;
pub mod gear_compare;
pub mod item_parser;
pub mod market_client;
pub mod overlay_shell;
pub mod price_check;

use overlay_shell::HealthStatus;
use tracing_subscriber::EnvFilter;

#[tauri::command]
fn health_check() -> HealthStatus {
    overlay_shell::build_health_status()
}

pub fn run() {
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt().with_env_filter(filter).try_init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![health_check])
        .run(tauri::generate_context!())
        .expect("error while running poe2-overlay");
}
