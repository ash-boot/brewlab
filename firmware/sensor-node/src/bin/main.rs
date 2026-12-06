//! Point d'entrée du nœud capteur. M0 : démarrage et identité seulement ; aucun réseau,
//! aucune configuration lue (sonde, Wi-Fi et MQTT arrivent en M5).

#![no_std]
#![no_main]
#![deny(
    clippy::mem_forget,
    reason = "mem::forget est rarement sûr avec les types d'esp-hal, en particulier ceux qui \
    tiennent un tampon pendant un transfert."
)]
#![deny(clippy::large_stack_frames)]

use brew_core as _;
use brew_proto as _;
use esp_backtrace as _;
use esp_hal::clock::CpuClock;
use esp_hal::main;
use esp_hal::time::{Duration, Instant};
use esp_println::println;

// Descripteur d'application exigé par le bootloader esp-idf.
esp_bootloader_esp_idf::esp_app_desc!();

const VERSION: &str = env!("CARGO_PKG_VERSION");
const COMMIT: &str = env!("BREWLAB_GIT_COMMIT");

#[allow(
    clippy::large_stack_frames,
    reason = "main peut allouer de gros tampons sur sa pile"
)]
#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let _peripherals = esp_hal::init(config);

    println!("sensor-node {VERSION} ({COMMIT})");

    loop {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(500) {}
    }
}
