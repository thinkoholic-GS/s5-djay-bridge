use anyhow::{Context, Result, bail};
use encdr::{ControllerFilter, Encdr, EncdrConfig, LedValue};
use encdr::core::event::DeviceId;
use std::{thread, time::{Duration, Instant}};

const HOLD: Duration = Duration::from_millis(650);

fn pause() {
    thread::sleep(HOLD);
}

fn set_single(encdr: &Encdr, device: DeviceId, group: &str, name: &str, value: LedValue) {
    encdr.set_led_in_group(device, group, name, value);
    pause();
}

fn probe_deck(encdr: &Encdr, device: DeviceId, group: &str, side: &str) {
    eprintln!("\n[{side}] Single-colour LED: play");
    set_single(encdr, device, group, "play", LedValue::Bright);
    set_single(encdr, device, group, "play", LedValue::Off);

    eprintln!("[{side}] RGB LED: pad_1 (red -> green -> blue -> off)");
    for value in [
        LedValue::Rgb { r: 255, g: 0, b: 0 },
        LedValue::Rgb { r: 0, g: 255, b: 0 },
        LedValue::Rgb { r: 0, g: 0, b: 255 },
        LedValue::Off,
    ] {
        encdr.set_led_in_group(device, group, "pad_1", value);
        pause();
    }

    eprintln!("[{side}] Touchstrip: first -> centre -> last orange segment");
    for index in [0usize, 12, 24] {
        let mut values = [0u8; 25];
        values[index] = 255;
        encdr.set_led_strip_in_group(device, group, "touchstrip_orange", &values);
        pause();
    }
    encdr.set_led_strip_in_group(device, group, "touchstrip_orange", &[0; 25]);
    pause();
}

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,encdr=trace")),
        )
        .init();

    let filter = ControllerFilter::from("NI Kontrol S5");
    let mut encdr = Encdr::new(EncdrConfig {
        descriptor_dirs: vec![format!("{}/descriptors", env!("CARGO_MANIFEST_DIR"))],
        supported_controllers: Some(filter.clone()),
        ..EncdrConfig::default()
    })
    .context("initializing Encdr for S5 LED probe")?;

    eprintln!("Waiting up to 15 seconds for Traktor Kontrol S5...");
    let device = encdr
        .wait_for_controller_timeout(filter, Duration::from_secs(15))
        .context("S5 was not detected")?;

    let descriptor = encdr
        .device_descriptor(device)
        .context("Encdr connected the S5 but returned no active descriptor")?;

    eprintln!("\nConnected: {} ({device:?})", descriptor.name);
    eprintln!("Active LED descriptor:");
    for group in &descriptor.leds {
        eprintln!("  {:<12} buffer={} bytes", group.id, group.buffer_size);
    }

    let deadline = Instant::now() + Duration::from_secs(4);
    while !encdr.has_control(device) && Instant::now() < deadline {
        thread::sleep(Duration::from_millis(50));
    }
    if !encdr.has_control(device) {
        bail!("Encdr sees the S5 but does not own its control interface; no LED test was sent");
    }
    eprintln!("Control interface ownership: YES. Sending isolated LED tests; no MIDI or screen code runs.");

    probe_deck(&encdr, device, "left_deck", "LEFT / report 0x80");
    probe_deck(&encdr, device, "right_deck", "RIGHT / report 0x81");

    eprintln!("\n[MIXER / report 0x82] Cue A and Filter A");
    set_single(&encdr, device, "mixer", "mixer_cue_a", LedValue::Bright);
    set_single(&encdr, device, "mixer", "mixer_cue_a", LedValue::Off);
    set_single(&encdr, device, "mixer", "mixer_filter_on_a", LedValue::Bright);
    set_single(&encdr, device, "mixer", "mixer_filter_on_a", LedValue::Off);

    eprintln!("\nProbe finished. Encdr will now shut down and clear its LED state.");
    Ok(())
}
