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
    let _ = cfg_file_create::create_config_file().is_ok();
    
    if let Err(e) = bootstrap().await {
        eprintln!("FATAL: {e:#?}");
        alarm(&format!("autojoin failed to start: {e}")).await;
        std::process::exit(1);
    }
}
