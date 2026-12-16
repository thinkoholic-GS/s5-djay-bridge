# S8 Bridge TODO

This list tracks remaining work for Codex on the Traktor Kontrol S8 and djay Pro bridge. The bridge uses Encdr 0.9.18 and SkiaDualScreenView. The SysEx VU architecture is deferred.

## Verified on the S8

- [x] Test the latest Kontrol S8 Bridge.djayMidiMapping in djay. Confirm play, cue, sync, pads, mixer controls, and headphone cue buttons use the bridge's CC messages.
- [x] Test headphone cue buttons A–D and confirm matching djay channel monitor cues and S8 LEDs.
- [x] Confirm channel A/B VU LEDs and screen meters stay clear when loading a stopped track and follow audio during playback.
- [x] Test both Skia rendered screens on the S8.

## Follow-up fixes

- [ ] Find a djay control for audible paused scrubbing and tune flick momentum. Paused scrubbing currently uses silent seeks.
- [x] Isolate mixer VU startup report: HID feature report F4 24 0F with 30 trailing zero bytes.
- [x] Confirm audio works normally with isolated startup report.
- [x] Complete FX assignments, browse, beat jumps, pad modes, pad LED feedback, Flux, touch strip nudging.
- [ ] Verify needle-drop accuracy at both ends of both strips.
- [ ] Capture incoming MIDI CC stream if VUs still peak while stopped.
- [x] Update README for Skia dual-screen rendering and MIDI CC mappings.
- [x] Remove unused bridge dependencies and fix build warnings.

## Completed in current implementation

- [x] Switch to SkiaDualScreenView and remove WebView fallback.
- [x] Send button events as CC messages and handle CC feedback for transport, sync, mixer headphone cue controls, and A/B meter values.
- [x] Add mappings for four S8 mixer headphone cue buttons and map feedback to controller LEDs.
- [x] Reset screen and hardware VU levels on track-title changes and filter full-scale load spikes until playhead advances.
- [x] Keep mixer knobs and faders as Fader/Knob controls by omitting controlType; map deck faders to stem levels.
