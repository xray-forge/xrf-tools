# xrf-game-settings

Game settings for rendering, the world, the window, input, audio, interface, level streaming and caching: presets, the
settings file, a run's overrides, and the store that holds them while the game runs. The game loads them at start; the
console, and the bridge through it, change them in the store.

## Settings

`GameSettings` reuses the renderer's settings types where they exist and adds the game's own groups:

| Group                         | Contents                                                                                                                                                                                  |
| ----------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `render`, `view`, `upscaling` | Renderer settings.                                                                                                                                                                        |
| `world`                       | `WorldSettings` from xrf-world: `grass`, which creatures and shots bend the grass.                                                                                                        |
| `window`                      | How the game window opens, its size from 640 by 360 to 16384 a side.                                                                                                                      |
| `input`                       | Mouse `sensitivity` (0.0025 rad per count), `lookout_toggle`, and key overrides.                                                                                                          |
| `audio`                       | `volumes`: master, music, ambience, world and previews, each from 0 to 1, all 1 by default.                                                                                               |
| `interface`                   | `item_pictures`: where items' pictures come from (`source`: `sheet` or `model`) and how finely (`density`, `texture_filtering`, `texture_lod`).                                           |
| `streaming`                   | `is_preloading` (off): preload the nearest two levels whose changers are within `preload_range` metres of game graph path (75, 25 to 300). A level is released past 1.5 times that range. |
| `cache`                       | `is_enabled` (on): keep built level collision, renderer pipelines, terrain heights and item pictures between runs. Read at start. Off, or `--no-cache`, rebuilds them on every load.      |

- `lookout_toggle` off makes the lean keys lean while held; on, a press toggles the lean, as X-Ray's `g_lookout_toggle`.
- `bindings` and `bindings_secondary` hold one optional SDL key name per X-Ray action, a choice of the key names the
  game supplies (`keys`). Unset actions keep the tree's binding.
- `render.gpu` is a choice of the machine's GPUs (`gpus`), written as the word its PCI vendor and device IDs make
  (`[render] gpu = 10de:2684`).
- With `item_pictures.source` set to `model`, an item that the tree places only on the inventory sheet gets its
  picture rendered from its model once and cached on disk, whatever kind of item it is. An item with its own picture
  file keeps it. An item with no place on the sheet is rendered from its model under `sheet` too.
- `item_pictures.density` caps the pixels per cell side. Unset, it matches what the screen shows. `texture_filtering`
  and `texture_lod` apply only to rendered models and default to 16x and full, whatever `render` sets.
- The audio volumes replace X-Ray's `snd_volume_eff` and `snd_volume_music`.
- `streaming.is_preloading` is off by default because Call of Pripyat moves the player between levels by guides, not
  changers. Shadow of Chernobyl and Clear Sky cross at changers, where preloading makes travel seamless.

## Loading order

Settings build up in layers:

1. a `GamePreset` (named in any case) sets every value over the renderer defaults;
2. the settings file changes what differs from its preset;
3. the run's `--set` overrides change that again.

`GameSettings::load(files, preset, sets)` uses the first existing file in `files`, starts from `preset` if given, else
the file's preset, else the default, then applies the file's values and each `<path>=<value>` in `sets`. It returns the
settings with the preset they start from (`GameLoadedSettings`).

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

- A value reads as the kind its schema describes (`SettingWords`): a flag (`true`, `on`, `yes`, `1` and their
  opposites), a number, a variant (`pbr_neutral` or `pbrNeutral`), a supplied word, or a comma-separated list that
  replaces the whole list.
- `none` leaves an optional setting unset, including supplied choices such as bindings.
- Unknown keys and refused values are logged and skipped; the rest still apply.
- After merging, values are clamped as the renderer clamps them, so they read as they are drawn. For example,
  `view.grass.radius = 120.5` becomes a whole number and a volume of 2 becomes 1.0.

## Store

`GameSettingsStore` holds the running settings and is the only place they change. The game owns it and lends it to each
client in turn. `set` changes a setting and returns its new value. Changes are grouped by `GameSettingsGroup` until
`take_changes`, so each part of the game applies only its own groups. The store is created from the loaded settings and
keeps their preset (`get_preset`), whose value a panel resets a setting to.

## Saving

The store saves when the console's `save` runs and when the game quits. `GameSettings::save_changes(files, changes)`
writes to the first existing file in `files`, else creates the first.

- Changes apply over the file's own settings, so run-only `--preset` and `--set` values are never saved.
- Only the lines of the settings that changed are written; comments, unknown settings and layout stay as typed. A setting
  is set where the file says it, else added to its group's section. One put back to its preset's value is taken out, so
  the file holds only what the player set.
- A new file starts with its preset. The write is atomic.
- A file that does not read is left as it is, and the save says why. So is one whose `#include` declares the group a new
  setting belongs to.

## Paths

`GameSettings` derives `SettingSchema`: every group under its name, each setting read and written typed by its keys
(`render`, `frameRate`, `limit`) and held as its group holds it. The console, the file and the store reach a setting
through it by a dotted snake-case path, the keys in snake case:

- `get_entries` lists every setting in path order, its value written in its words (`SettingWords::format`). The
  console's variables are these entries.
- `set_entry(path, value)` reads `value` in the setting's words (`SettingWords::parse`), sets it and holds the
  settings to their bounds, answering the setting as it now reads, or says why it cannot, the settings unchanged.
  Every listed value sets back unchanged. A whole number reads from a fraction's text too (`300.0`), the access
  refusing one with a part after its point.
- `format_entry(path, value)` writes a typed value in the setting's words, as `set_entry` reads it back: how a panel's
  typed edit becomes its console line.
- `describe_setting(path)` answers with its field, its choices in the console's words.
- `format_path(keys)` names the keys typed access lists (`list_settings`) by their path, so a typed listing, such as a
  panel's in declared order, carries the paths the console takes.

## Checks

Run `cargo test --locked -p xrf-game-settings` from the repository root.
