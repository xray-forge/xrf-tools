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
| `window`                      | Mode the game window opens in, and its size from 640 by 360 to 16384 a side.                                                                                                              |
| `input`                       | Mouse `sensitivity` (0.0025 rad per count), `lookout_toggle`, and key overrides.                                                                                                          |
| `audio`                       | `volumes`: master, music, ambience, world and previews, each from 0 to 1, all 1 by default.                                                                                               |
| `interface`                   | `item_pictures`: the source of items' pictures (`source`: `sheet` or `model`) and their quality (`density`, `texture_filtering`, `texture_quality`).                                      |
| `streaming`                   | `is_preloading` (off): preload the nearest two levels whose changers are within `preload_range` metres of game graph path (75, 25 to 300). A level is released past 1.5 times that range. |
| `cache`                       | `is_enabled` (on): keep built level collision, renderer pipelines, decoded textures and item pictures between runs. Read at start. Off, or `--no-cache`, rebuilds them on every load.     |

- `lookout_toggle` off makes the lean keys lean while held; on, a press toggles the lean, like X-Ray's
  `g_lookout_toggle`.
- `bindings` and `bindings_secondary` map the name of an action to an SDL key name, a choice of the key names the game
  supplies (`keys`). An action without a key keeps the tree's binding. The settings take any name of lowercase letters,
  digits and underscores that starts with a letter (`GameBindingPath`), as actions come from the game and its
  definitions, so the keys of a mod's actions stay in the file while the mod is not played.
- `render.gpu` is a choice of the machine's GPUs (`gpus`), written as its PCI vendor and device IDs
  (`[render] gpu = 10de:2684`).
- With `item_pictures.source` set to `model`, an item that the tree places only on the inventory sheet gets its picture
  rendered from its model once and cached on disk. An item with its own picture file keeps it. An item with no place on
  the sheet is rendered from its model under `sheet` too.
- `item_pictures.density` caps the pixels per cell side. Unset, it matches what the screen shows. `texture_filtering`
  and `texture_quality` apply only to rendered models and default to 16x and full, independent of `render`.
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

`GameSettingsStore` holds the running settings and is the only place they change. `set` changes a setting and returns
its new value. Changes are grouped by `GameSettingsGroup` until `take_changes`, so each part of the game applies only
its own groups. The store is created from the loaded settings and keeps their preset (`get_preset`), whose value a panel
resets a setting to.

## Saving

The store saves when the console's `save` runs and when the game quits. `GameSettings::save_changes(files, changes)`
writes to the first existing file in `files`, else creates the first.

- Changes apply over the file's own settings, so run-only `--preset` and `--set` values are never saved.
- Only the lines of the settings that changed are written; comments, unknown settings and layout stay as typed. A
  setting is set where the file has it, else added to its group's section. One put back to its preset's value is
  removed, or written out when its section inherits from another, whose value would apply instead.
- A new file starts with its preset. The write is atomic.
- An unreadable file is left unchanged and the save returns the error. A new setting is refused when an included file
  declares its group.

## Paths

`GameSettings` derives `SettingSchema`, which gives typed access to each setting by its keys (`render`, `frameRate`,
`limit`). The console, the file and the store use a dotted snake-case path of the same keys (`render.frame_rate.limit`):

- `get_entries` lists every setting in path order with its value as text (`SettingWords::format`), and the bindings that
  have a key. The console's variables are these entries, and the bindings of the game's other actions, which are `none`.
- `set_entry(path, value)` parses `value` (`SettingWords::parse`), sets it, clamps the settings to their bounds and
  returns the setting as it now reads. A refusal returns the reason and changes nothing. Every listed value can be set
  back unchanged. A whole-number setting also accepts `300.0`, but no value with a fraction.
- `format_entry(path, value)` writes a typed value as the text `set_entry` reads, such as for a console line.
- `describe_setting(path)` returns the setting's schema field, with choices spelled as the console writes them.
- `GameBindingPath` is the path of a binding, and `get_binding` returns its key. Typed access does not reach bindings.
- `format_path(keys)` turns the keys of typed access (`list_settings`) into the setting's path.

## Checks

Run `cargo test --locked -p xrf-game-settings` from the repository root.
