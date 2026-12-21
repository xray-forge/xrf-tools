# xrf-editor-audio

Sound in XRF Editor: one `xrf_audio::AudioServer` on the output device with Steam Audio acoustics, its
settings, and the previews a domain opens for the page to play. Playback, decoding, the device and the control thread
are `xrf-audio`. This crate knows no domain: the archives plugin, for one, opens an archived sound as a preview here.

## Layout

- `focus/`: `AudioFocus`, the focused windows. It sets the server's gains from the settings' volumes, and scales the
  master by the settings' background share while no window has the focus.
- `settings/`: `AudioSettings` (device, `xrf-audio-scene`'s `AudioVolumes`, background share and the resulting gains)
  and `AudioSettingsStore`, which keeps them in the backend's preferences under `audio.settings`, so they apply before
  any page loads.
- `preview/`: `PreviewTransports`, the previews open on the server's Previews bus by `xrf_audio::AudioTransportId`, each
  with its window, bytes and page channel; and `PreviewEvents`, the server's event sink, forwarding a preview's state
  changes to that channel (its position every 50 ms while playing).
- `commands/settings/`: the settings, the output device and why none plays, and the system's devices.
- `commands/preview/`: playing, pausing, stopping, seeking, looping, watching and closing a preview, and its waveform.
- `plugin` and `ipc`: `AudioPlugin` and its command domain.

## In the application

`AudioPlugin` manages the `AudioServer`, `AudioFocus`, `AudioSettingsStore` and `PreviewTransports`, and answers the
`audio` domain. It runs no jobs.

- A window's previews close when its page reloads or the window closes.
- While no window has the focus, the master plays at the settings' background share, which is silent by default.
- Steam Audio loads from the resources' `bin/`, which the Tauri maps fill in a development build too.
- The server shuts down when the application exits.

## Checks

Run `cargo test -p xrf-editor-audio` from the repository root.
