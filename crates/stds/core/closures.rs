use std::{thread, time::Duration};

fn simulated_expensive_calc(intensity: u32) -> u32 {
    println!("calculation slowly...");
    thread::sleep(Duration::from_secs(2));
    intensity
}

fn main() {
    simulated_expensive_calc(10);
}
