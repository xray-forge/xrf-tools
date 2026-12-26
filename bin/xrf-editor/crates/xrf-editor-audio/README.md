# xrf-editor-audio

Sound in XRF Editor: one `xrf_audio::AudioServer` on the output device with Steam Audio acoustics, the audio settings,
and previews of sounds for the page to play.

[`xrf-audio`](../../../../crates/xrf-audio/README.md) owns playback, decoding, the device and the control thread. Domains
play their own sounds through this crate: the archives plugin, for one, opens an archived sound as a preview.

## Behaviour

- The settings are the output device, the volumes, the background share and the placement of spatial sounds. They are
  stored in the backend's preferences under `audio.settings`, so they apply before any page loads.
- While no window has the focus, the master volume is scaled by the background share, which is silent by default.
- A preview can be played, paused, stopped, moved, looped and watched, and its waveform read. A watching page receives
  every state change, and the position every 50 ms while the preview plays.
- A window's previews close when its page reloads or the window closes.
- Steam Audio loads from `bin/` in the application's resources, which Tauri's resource maps also fill in a development
  build.

## In the application

`AudioPlugin` serves the `audio` domain. It manages the `AudioServer`, `AudioFocus`, `AudioSettingsStore` and
`PreviewTransports`, and runs no jobs. The server shuts down when the application exits.

## Checks

Run `cargo test -p xrf-editor-audio` from the repository root.
