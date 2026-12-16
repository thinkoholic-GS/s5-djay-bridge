# S5 djay Bridge – technical work status

**Date:** 2026-12-15  
**Project:** `s5-djay-bridge`  
**Dependency under investigation:** `encdr 0.9.18`  
**Status:** Investigation in progress; no protocol changes decided.

## Purpose

Record findings about the Native Instruments Traktor Kontrol S5 USB interfaces and LED output through encdr 0.9.18. The goal is to establish the correct LED protocol before changing code or descriptors.

## S5 USB interfaces and endpoints

The S5 descriptor (`ni_kontrol_s5.json`) specifies:

| Interface | Number | Endpoint | Type | Direction |
|---|---:|---|---|---|
| control | 3 | 0x83 | Interrupt | IN |
| control | 3 | 0x02 | Interrupt | OUT |
| screen | 4 | 0x03 | Bulk | OUT |

The descriptor therefore defines an Interrupt OUT endpoint on the control interface. This alone does not prove that all S5 LED commands must use it or that the packet format is correct.

### encdr write path

In `src/usb/device_thread.rs`, `Endpoint::write()` handles Bulk, Interrupt, HID and Service routes. Interrupt and bulk transfers have timeouts and are cancelled with `cancel_all()` if they do not complete.

**Conclusion:** encdr has a generic Interrupt OUT write path. The actual S5 LED protocol remains unverified.

## S5 LED groups

The descriptor currently specifies:

| Group | Interface | Buffer size | Prefix | Protocol |
|---|---|---:|---|---|
| left_deck | control | 118 | 0x80 | linear_8bit |
| right_deck | control | 118 | 0x81 | linear_8bit |
| mixer | control | 73 | 0x82 | linear_8bit |

Both deck groups define touchstrip positions at offsets 68–92 (blue) and 93–117 (orange). Four deck indicators are defined at offsets 118–121.

A buffer size of 118 has valid indices 0–117. The four deck indicators are therefore outside the declared buffer. This is a confirmed inconsistency between LED definitions and buffer size; the correct protocol-level correction is not established.

Possible explanations requiring investigation:
1. Buffer size is wrong and should be larger.
2. The four indicators belong to a separate transfer or report.
3. Descriptor format or LED builder has special handling not yet verified.

Do not increase the buffer to 122 based only on offsets.

## Feature Reports

A broader search found Feature Report support in encdr 0.9.18:
- `src/core/descriptor.rs`: `feature_report_leds`, `feature_report`, `default_feature_report_len`
- `src/usb/hid.rs`: `send_feature_report()`, `get_feature_report()`
- `src/usb/device_thread.rs`: initialization, feature-report LED handling, EP0 control-transfer LED flush and cleanup
- `src/device/loader.rs`: validation/tests for feature-report quirks

The S8 descriptor has a `feature_report_leds` configuration. The S5 descriptor was not found to have the corresponding configuration. encdr supports Feature Reports, but there is no evidence yet that S5 uses the same feature or report arrangement as S8. Do not copy the S8 configuration to S5 without protocol evidence.

## LedBuilder test

A test named `per_led_level_overrides` in `src/device/led_builder.rs` tests LED value handling in an already-created buffer. It does not prove that the buffer grows automatically when a LED definition has an offset beyond `buffer_size`.

Next code review should inspect exactly how `LedBuilder::new()` allocates the buffer and how `set()` handles out-of-range offsets.

## Verified vs. open

### Verified from reviewed excerpts
- S5 descriptor defines control interface 3.
- S5 descriptor defines Interrupt IN 0x83 and Interrupt OUT 0x02.
- S5 descriptor defines screen Bulk OUT 0x03 on interface 4.
- Left/right deck groups declare 118 bytes each.
- Touchstrip positions fill offsets 68–117.
- Four deck indicators are at offsets 118–121.
- encdr has a generic Interrupt OUT write path.
- encdr contains Feature Report support and a separate feature-report LED mechanism.
- S8 descriptor has a `feature_report_leds` configuration.
- No equivalent configuration was found in the S5 descriptor in the search performed.

### Still open
- Exact buffer allocation in `LedBuilder::new()`.
- Whether `LedBuilder::set()` ignores, rejects or otherwise handles offsets beyond the buffer.
- Whether prefixes 0x80, 0x81 and 0x82 are included in final USB payloads or handled separately.
- Whether S5 deck indicators belong in the same packet, a separate packet or another report.
- Whether S5 uses Feature Reports.
- Whether S5 needs special LED initialization or cleanup.
- Whether transfers work in practice and produce correct physical LED output.

## Next investigation

Inspect `LedBuilder` allocation, S8 feature-report configuration and feature-report LED flush in the installed encdr 0.9.18 source. These are read-only checks; do not modify files.

## Working rules

1. Do not change encdr source or Cargo registry files before understanding behavior.
2. Do not change S5 descriptor buffer sizes based on assumption.
3. Do not copy S8 Feature Report configuration to S5 without evidence.
4. Keep descriptor errors, buffer model, USB transport and LED protocol separate.
5. Make one change at a time and verify with a targeted test/build.
6. Distinguish a completed USB transfer from the correct physical LED lighting.

**Current assessment:** The clearest concrete discrepancy is that four S5 LED definitions point beyond the declared 118-byte buffers. The correct fix is not yet established. Next inspect LedBuilder allocation and compare Feature Report structures without assuming S5 behaves like S8.
