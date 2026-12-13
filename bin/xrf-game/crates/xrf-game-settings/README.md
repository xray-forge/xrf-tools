# xrf-game-settings

Game settings for rendering, the window, input and audio: presets, the settings file, a run's overrides, and the store
that holds them while the game runs. The game loads them at start; the console, and the bridge through it, change them
in the store.

## Settings

`GameSettings` reuses the renderer's settings types where they exist and adds the game's own groups:

| Group                         | Contents                                                                                    |
| ----------------------------- | ------------------------------------------------------------------------------------------- |
| `render`, `view`, `upscaling` | Renderer settings.                                                                          |
| `window`                      | How the game window opens, its size from 640 by 360 to 16384 a side.                        |
| `input`                       | Mouse `sensitivity` (0.0025 rad per count), `lookout_toggle`, and key overrides.            |
| `audio`                       | `volumes`: master, music, ambience, world and previews, each from 0 to 1, all 1 by default. |

- `lookout_toggle` off makes the lean keys lean while held; on, a press toggles the lean, as X-Ray's `g_lookout_toggle`.
- `bindings` and `bindings_secondary` hold one optional SDL key name per X-Ray action, a choice of the key names the
  game supplies (`keys`). Unset actions keep the tree's binding.
- `render.gpu` is a choice of the machine's GPUs (`gpus`), typed as the word its PCI vendor and device IDs make
  (`10de:2684`); the file and the console still hold its two IDs (`render.gpu.vendor` and `render.gpu.device`).
- The audio volumes replace X-Ray's `snd_volume_eff` and `snd_volume_music`.

## Loading order

Settings build up in layers:

1. a `GamePreset` (named in any case) sets every value over the renderer defaults;
2. the settings file changes what differs from its preset;
3. the run's `--set` overrides change that again.

`GameSettings::load(files, preset, sets)` uses the first existing file in `files`, starts from `preset` if given, else
the file's preset, else the default, then applies the file's values and each `<path>=<value>` in `sets`.

## Settings file

The file names its preset in `[settings]`. Other sections are group paths, and their keys are settings, written as X-Ray
writes keys:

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

- A value parses as the type the preset holds for that key: a flag (`true`, `on`, `yes`, `1` and their opposites), a
  number, a variant (`pbr_neutral` or `pbrNeutral`), or a comma-separated list that replaces the whole list.
- `none` leaves an optional setting unset, including supplied choices such as bindings.
- A change is kept only if all settings still read back with it. Unknown keys and rejected values are logged and
  skipped; the rest still apply.
- After merging, values are clamped as the renderer clamps them, so they read as they are drawn. For example,
  `view.grass.radius = 120.5` becomes a whole number and a volume of 2 becomes 1.0.

## Store

`GameSettingsStore` holds the running settings and is the only place they change. The game owns it and lends it to each
client in turn. `set` changes a setting and returns its new value. Changes are grouped by `GameSettingsGroup` until
`take_changes`, so each part of the game applies only its own groups.

## Saving

The store saves when the console's `save` runs and when the game quits. `GameSettings::save_changes(files, changes)`
writes to the first existing file in `files`, else creates the first.

- Changes apply over the file's own settings, so run-only `--preset` and `--set` values are never saved.
- The file is rewritten atomically with the preset and every setting that differs from it. Bindings are therefore
  written only when the player set them.

## Paths

`GameSettings::get_entries` lists every setting as the file writes it: a dotted snake-case path and a text value.
`with_setting(path, value)` sets one the same way, clamped, or says why it cannot. Every listed value sets back
unchanged. The console's variables are these entries.

`GameSettings` derives `SettingSchema` too: every group under its name, each setting read and written typed by its
keys (`render`, `frameRate`, `limit`) and held as its group holds it. `GameSettings::describe_setting(path)` answers a
dotted path with its field, its choices in the console's words. `GameSettingWords` turns a setting's text into its
typed value by the field the schema stores, and back, exactly as the paths write it: a whole number reads from a
fraction's text too (`300.0`), the access refusing one with a part after its point.

## Checks

Run `cargo test --locked -p xrf-game-settings` from the repository root.
