# xrf-game-settings

Game settings for rendering, window, input and audio: presets, the settings file, a run's overrides, and the store
holding them while the game runs. The game binary loads them; its console, and the bridge through it, change them in
the store.

## Settings

`GameSettings` reuses the renderer's contracts where they exist and adds the game's own groups:

- `render`, `view` (view features) and `upscaling`: renderer settings.
- `window`: how the game window opens.
- `input` (`GameInputSettings`): mouse `sensitivity` (0.0025 rad per count), `lookout_toggle` (off: the lean keys
  lean while held; on: a press toggles, as X-Ray's `g_lookout_toggle`) and key overrides, `bindings` and
  `bindings_secondary`, one optional SDL key name per X-Ray action. Unset actions keep the tree's binding.
- `audio` (`GameAudioSettings`): `volumes`, `xrf-audio`'s `AudioVolumes` as the desktop app uses them. Master, music,
  ambience, world and previews range from 0 to 1, all 1 by default, in place of X-Ray's `snd_volume_eff` and
  `snd_volume_music`.

A `GamePreset`, parsed by name in any case, sets every value over the renderer defaults; the settings file changes
what differs, and a run's overrides change that again. `GameSettings::load(files, preset, sets)` uses the first
existing file in `files`, starts from `preset` if given, else the file's preset, else the default, then applies the
file's values and each `<path>=<value>` in `sets`.

## Settings file

The file names the preset in `[settings]`; other sections are group paths and their keys are settings, written as
X-Ray writes keys:

```ini
[settings]
preset = high

[view.shadows]
resolution = 2048

[view.shadows.contact]
steps = 16

[window]
mode = windowed
width = 1600
height = 900
```

- Values parse as the type the preset holds at that key: a flag (`true`, `on`, `yes`, `1` and opposites), a number, a
  variant (`pbr_neutral` or `pbrNeutral`), or a comma-separated list replacing the preset's whole list.
- `none` leaves an optional setting unset, including text settings such as bindings.
- A change is kept only if the whole settings still read back with it. Unknown keys and rejected values are logged and
  skipped; the rest still apply.
- After merging, values are clamped as the renderer clamps them (`hold_to_bounds`), so they read as drawn:
  `view.grass.radius = 120.5` becomes a whole number and a volume of 2 becomes 1.0. `get_view_options` returns the
  resulting view options.

## Store

`GameSettingsStore` holds the running settings and is the single place they change. The game owns it and lends it to
each client in turn; `set` changes a setting and returns it as it now reads. Changes are kept by `GameSettingsGroup`
(render, view, upscaling, window, input, audio) until `take_changes`, so each game part applies only its groups.
Unsaved changes are kept for `save`.

## Saving

`GameSettings::save_changes(files, changes)` writes runtime changes to the first existing file in `files`, else the
first, creating it. Changes apply over the file's own settings, so run-only `--preset` and `--set` values are never
saved. The file is rewritten atomically with `[settings] preset` and every setting differing from that preset
(`create_settings_ltx`), so bindings are written only when the player set them. The store saves when the console's
`save` runs and when the game quits.

## Paths

`GameSettings::get_entries` lists every setting as the file writes it (`GameSettingEntry`: dotted snake-case path and
text value). `with_setting(path, value)` sets one the same way, clamped, or returns why it cannot. Every listed value
sets back unchanged. The console's variables are these entries.

## Checks

Run `cargo test --locked -p xrf-game-settings` from the repository root.
