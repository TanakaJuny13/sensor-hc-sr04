use embassy_time::Instant;
use esp_idf_hal::{
    delay::{Ets, FreeRtos},
    gpio::{Input, Output, PinDriver, Pull},
    peripherals::Peripherals,
};

fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();

    let peripherals = Peripherals::take()?;

    let mut trig_pin: PinDriver<'_, Output> = PinDriver::output(peripherals.pins.gpio4)?;
    let echo_pin: PinDriver<'_, Input> = PinDriver::input(peripherals.pins.gpio5, Pull::Floating)?;

    let mut start: Instant;
    let mut end: Instant;

    loop {
        // Reset Pin Level to LOW
        trig_pin.set_low()?;
        Ets::delay_us(2);

        // Trigger 10us pulse
        trig_pin.set_high()?;
        Ets::delay_us(10);
        trig_pin.set_low()?;

        while echo_pin.is_low() {}
        start = Instant::now();

        while echo_pin.is_high() {}
        end = Instant::now();

        let distance = distance_cm(start, end);

        println!(">> Distance To Nearest Object: {} cm", distance);
        FreeRtos::delay_ms(100);
    }
}

fn distance_cm(start: Instant, end: Instant) -> f64 {
    let delta = end - start;

    delta.as_micros() as f64 / 58.0
}
