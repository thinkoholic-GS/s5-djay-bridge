# S5 LED probe (isolated Encdr test)

This adds one diagnostic binary to the existing Rust project. It does not modify main.rs, midi.rs, the S8 descriptor, or the S5 descriptor. It sends test values directly through Encdr to the S5 LED groups, without djay feedback or the bridge's LED-mapping logic.

## Install

Copy src/bin/s5_led_probe.rs into the existing project's src/bin/ directory. Cargo discovers it automatically; no Cargo.toml edit is required.

## Run

From the existing project root:

```sh
RUST_LOG=trace cargo run --release --bin s5_led_probe
```

Close the existing bridge first so it is not competing for the S5. Keep the S5 connected. The probe waits 15 seconds for the controller, prints the active descriptor and each LED-group buffer size, then tests:
- left deck report 0x80: play LED, pad 1 red/green/blue, touchstrip first/centre/last segment;
- right deck report 0x81: same sequence;
- mixer report 0x82: Cue A and Filter A.

It sends no MIDI messages and no screen frames. It does not alter any source file. On exit Encdr performs its normal LED cleanup.

## Interpretation

- All three groups respond: Encdr's S5 USB/HID LED transport and active descriptor work. The defect is above that layer, in bridge MIDI feedback, state caching, or LED-name mapping.
- Only one or two groups respond: the failing report group is isolated.
- No LEDs respond but Control interface ownership is YES: failure is below the bridge mapping layer; retain Encdr trace output.
- Ownership is NO: another process/service owns the S5 control interface; the probe deliberately sends nothing.
- Printed buffer sizes 118/118/73: Encdr's built-in S5 descriptor is active. 104/104/73: the project's S5 override is active.

The probe confirms calls reach Encdr's API; it cannot itself observe physical LED state or prove USB completion unless Encdr reports a transport error in its trace log.
