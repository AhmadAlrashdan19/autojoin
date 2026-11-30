mod configurations;
mod bootstrap;
mod snapshot;
mod website;
mod fs_mng;
mod alarm;
mod teams;

use crate::alarm::alarm;
use crate::bootstrap::bootstrap;
use crate::fs_mng::cfg_file_create;

#[tokio::main]
async fn main() {
    if let Err(e) = cfg_file_create::create_config_file() {
        eprintln!("config setup: {e:#}");
    }
    
    if let Err(e) = bootstrap().await {
        eprintln!("FATAL: {e:#?}");
        alarm(&format!("autojoin failed to start: {e}")).await;
        std::process::exit(1);
    }
}
