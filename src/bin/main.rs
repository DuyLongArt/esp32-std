#![no_std]
#![no_main]

use esp_backtrace as _; // This provides the panic handler so you don't need the empty one
use esp_hal::clock::CpuClock;
use esp_hal::gpio::{Level, Output, OutputConfig}; // Added for LED control
use esp_hal::main;
use esp_hal::delay::Delay; // Easier way to delay
use esp_println::println; // Added for terminal output

esp_bootloader_esp_idf::esp_app_desc!();

#[main]
fn main() -> ! {
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    // 1. Initialize the Delay tool
    let delay = Delay::new();

    // 2. Configure GPIO 2 (standard LED pin for many ESP32 dev boards)
    // If your LED is on a different pin, change GPIO2 to your pin number
    let mut led = Output::new(peripherals.GPIO2, Level::Low, OutputConfig::default());

    println!("Success! The Rust app has started.");

    loop {
        led.toggle();

        if led.is_set_high() {
            println!("LED is ON");
        } else {
            println!("LED is OFF");
        }

        delay.delay_millis(500);
    }
}