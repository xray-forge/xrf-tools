# xrf-sound-xray-import

Reads what X-Ray keeps in its sounds into the settings of [xrf-sound-definition](../xrf-sound-definition/README.md), and
turns them into rules that give them back to every sound. It reads a tree through an `XraySearch` and returns the text
of the files, so it never writes to the disk.

- `XraySoundImport::read_ogg` reads the comment of a game's sound, and `read_wave` the `.thm` beside the SDK's `.wav`.
- `XraySoundImport::read_settings` gives what a sound of a tree holds itself, from the start of an Ogg. A WAV or a
  FLAC holds none, so it has the defaults.
- `ImportedSoundDefinitions::create` writes the definition files of a whole tree.
- `ExistingSoundFiles` tells which files of a tree an import replaces, those with a preset or a rule, and checks that the
  others still read beside the new ones.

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
[sound_rule.voices]
directory = voices
max_distance = 40

[sound_rule.voices.fight]
files = voices\*\fight\*
max_distance = 150

[sound_rule.voices.bandit.fight.whisper]
files = voices\bandit\fight\whisper_*, voices\bandit\fight\sigh
max_distance = 10
```

- A directory gets the settings that most of its sounds have, those below it included. Its rule sets only what the
  directory around it does not.
- What differs in a directory gets rules for the directories below it, or masks across them, whichever is shorter to
  read. A mask is chosen when speakers or weapons have directories with the same names in them.
- Names that begin alike share a mask, `whisper_*`. It ends after a separator or before a number, and fits
  no name whose sounds mostly differ. A sound that still does has a rule of its own.
- A later rule is for some of the sounds of an earlier one and has a longer mask, so it wins.
- Settings that five rules of a file share become a `sound_preset`, which those rules then name.
- Each directory right under `sounds` has a file, `definitions\sounds\weapons.ltx`. Sounds in none of them are in
  `sounds.ltx`.
- A rule has the name of its directory or its first mask, without the `*`, and a preset that of its first rule. A number
  follows a name that is taken.
- **The files are exact.** They are read again and every sound is looked up, and one with other settings than X-Ray's is
  an error that names the rule.
- The text is in the LTX formatter's layout.

The `fixtures` feature exports `SoundFixture`, a sound with X-Ray's parameters in either form.

## Checks

Run `cargo test --locked -p xrf-sound-xray-import` from the repository root.
