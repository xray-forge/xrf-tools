# xrf-sound-xray-import

Reads what X-Ray keeps in its sounds into the settings of [xrf-sound-definition](../xrf-sound-definition/README.md), and
writes the rules that give them back to every sound. It does not access the disk.

- `XraySoundImport::read_ogg` reads the comment of a game's sound, and `read_wave` the `.thm` beside the SDK's `.wav`.
- `ImportedSoundDefinitions::create` writes the definition files of a whole tree.

| X-Ray                | Setting          |
| -------------------- | ---------------- |
| Minimum distance     | `min_distance`   |
| Maximum distance     | `max_distance`   |
| Base volume          | `volume`         |
| Maximum AI distance  | `noise_distance` |
| Type "World ambient" | `is_occluded`    |

- X-Ray's walls muffle every sound but an ambient one, so only that type gives `is_occluded = false`.
- `ImportedSound` holds the rest: the type for the AI, and the quality that the SDK encodes a sound with. No setting has
  them.
- A sound without a comment, or a `.wav` without a `.thm`, has the defaults, which are the same as X-Ray's.

## The rules

```ltx
[sound_rule.weapons.pm]
directory = weapons\pm
max_distance = 20

[sound_rule.weapons.pm.reload]
files = weapons\pm\reload, weapons\pm\reload_empty
volume = 0.5
```

- A directory gets the settings that most of its sounds have, those below it included. Its rule sets only what the
  directory around it does not.
- A sound that differs is named. The sounds of one directory with the same settings share a rule.
- Each directory right under `sounds` has a file, `definitions\sounds\weapons.ltx`. Sounds in none of them are in
  `sounds.ltx`.
- A rule has the name of its directory or its first sound. A number follows a name that is taken.
- **The files are exact.** They are read again and every sound is looked up, and one with other settings than X-Ray's is
  an error that names the rule.

The `fixtures` feature exports `SoundFixture`, a sound with X-Ray's parameters in either form.

## Checks

Run `cargo test --locked -p xrf-sound-xray-import` from the repository root.
