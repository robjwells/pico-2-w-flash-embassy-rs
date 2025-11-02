#![no_std]
#![no_main]

use cyw43_pio::{PioSpi, RM2_CLOCK_DIVIDER};
use embassy_executor::Spawner;
use embassy_rp::bind_interrupts;
use embassy_rp::gpio::{Level, Output};
use embassy_rp::peripherals::{DMA_CH0, PIO0, USB};
use embassy_rp::pio::{InterruptHandler, Pio};
use embassy_rp::usb::Driver as UsbDriver;
use embassy_time::{Duration, Timer};
use embassy_usb_logger::{DummyHandler, LoggerState, UsbLogger};
use log::{info, LevelFilter};
use panic_halt as _;
use static_cell::StaticCell;

bind_interrupts!(struct Irqs {
    PIO0_IRQ_0 => InterruptHandler<PIO0>;
    USBCTRL_IRQ => embassy_rp::usb::InterruptHandler<USB>;
});

static USB_LOGGER: UsbLogger<1024, DummyHandler> = UsbLogger::new();
static USB_LOGGER_STATE: StaticCell<LoggerState<'static>> = StaticCell::new();

#[embassy_executor::task]
async fn cyw43_task(
    runner: cyw43::Runner<'static, Output<'static>, PioSpi<'static, PIO0, 0, DMA_CH0>>,
) -> ! {
    runner.run().await
}

#[embassy_executor::task]
async fn usb_logger_task(
    driver: UsbDriver<'static, USB>,
    state: &'static mut LoggerState<'static>,
) -> ! {
    USB_LOGGER.run(state, driver).await
}

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());
    let fw = include_bytes!("../firmware/43439A0.bin");
    let clm = include_bytes!("../firmware/43439A0_clm.bin");

    let logger_state = USB_LOGGER_STATE.init(LoggerState::new());
    let usb_driver = UsbDriver::new(p.USB, Irqs);
    spawner.spawn(usb_logger_task(usb_driver, logger_state).unwrap());

    log::set_logger(&USB_LOGGER).unwrap();
    log::set_max_level(LevelFilter::Info);

    info!(
        "Starting CYW43 bring-up (fw {} bytes, clm {} bytes)",
        fw.len(),
        clm.len()
    );

    let pwr = Output::new(p.PIN_23, Level::Low);
    let cs = Output::new(p.PIN_25, Level::High);
    let mut pio = Pio::new(p.PIO0, Irqs);
    let spi = PioSpi::new(
        &mut pio.common,
        pio.sm0,
        RM2_CLOCK_DIVIDER,
        pio.irq0,
        cs,
        p.PIN_24,
        p.PIN_29,
        p.DMA_CH0,
    );

    static STATE: StaticCell<cyw43::State> = StaticCell::new();
    let state = STATE.init(cyw43::State::new());
    let (_net_device, mut control, runner) = cyw43::new(state, pwr, spi, fw).await;
    info!("Firmware loaded, starting background runner");
    spawner.spawn(cyw43_task(runner).unwrap());

    control.init(clm).await;
    info!("CYW43 control channel initialized");
    control
        .set_power_management(cyw43::PowerManagementMode::PowerSave)
        .await;
    info!("Power management configured");

    let mac = control.address().await;
    info!("CYW43 MAC address: {:02x?}", mac);
    info!("Starting heartbeat LED toggle loop");

    let delay = Duration::from_millis(250);
    let mut heartbeat = 0u32;
    loop {
        control.gpio_set(0, true).await;
        Timer::after(delay).await;

        control.gpio_set(0, false).await;
        Timer::after(delay).await;

        heartbeat = heartbeat.wrapping_add(1);
        info!("Heartbeat {}", heartbeat);
    }
}
