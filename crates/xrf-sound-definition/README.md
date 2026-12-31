# xrf-sound-definition

Settings of sounds: how far a sound carries, how loud it plays and how far creatures hear it. Rules give them to sound
files by path. This crate reads and writes their definitions, finds the settings of a sound, and describes the
definitions as schemas.

Files are read through an `XraySearch` of [xrf-vfs](../xrf-vfs/README.md), or passed as bytes.

```rust
use xrf_collections::BTreeMap;
use xrf_sound_definition::{
  SoundDirectory, SoundRule, SoundRuleScope, SoundSettings, SoundSettingsOverride, SoundSettingsTable,
};

let gunshot = SoundSettings {
  min_distance: 5.0,
  noise_distance: 55.0,
  ..SoundSettings::default()
};
let rule = SoundRule {
  name: String::from("ak74"),
  scope: SoundRuleScope::Directory(SoundDirectory::new("weapons\\ak74")?),
  settings: SoundSettingsOverride {
    preset: Some(String::from("gunshot")),
    ..SoundSettingsOverride::default()
  },
};
let table = SoundSettingsTable::new(BTreeMap::from([(String::from("gunshot"), gunshot)]), vec![rule])?;

assert_eq!(table.resolve("weapons\\ak74\\ak74_shoot", None)?, gunshot);
assert_eq!(table.resolve("music\\outro", None)?, SoundSettings::default());
# xrf_error::XrfResult::Ok(())
```

## Settings

| Field            | Meaning                                                | Default |
| ---------------- | ------------------------------------------------------ | ------- |
| `min_distance`   | Distance in metres up to which it plays at full volume | 1       |
| `max_distance`   | Distance in metres from which it is silent             | 300     |
| `volume`         | Factor on the volume of the recording                  | 1       |
| `noise_distance` | Distance in metres up to which creatures hear it       | 300     |
| `is_occluded`    | Whether walls muffle it                                | true    |

## Presets and rules

Both are definitions, in the syntax of [xrf-definition](../xrf-definition/README.md). `SoundSchemas::create` describes
their fields.

```ltx
[sound_preset.gunshot]
min_distance = 5
noise_distance = 55

[sound_rule.ak74]
directory = weapons\ak74
preset = gunshot

[sound_rule.ak74_reload]
files = weapons\ak74\ak74_reload*
max_distance = 20
noise_distance = 2
```

- A sound is named by its path under `sounds`, without the extension. Case and the kind of slash do not matter.
- A rule has one of two. `directory` is for every sound in it and below it. `files` lists sounds, where `*` stands for
  any characters but a `\`.
- Each setting comes from the first that sets it:
  1. the file beside the sound
  2. a rule with the sound's exact path
  3. a mask, the one with the most characters besides `*` first
  4. the nearest directory, then those around it
  5. the defaults
- **A preset is complete.** What names one sets every setting, so nothing after it is looked at.
- Of rules that fit equally well, the first by name wins, whichever mod it is from. So a mod changes a rule with a
  patch, `![sound_rule.ak74]`, and not with a second rule for the same directory.
- `SoundSettingsTable::list_rules` returns the rules that fit a sound, the closest first, to tell which one sets a
  value.
- A path that no sound can have is refused: one with a `?`, or a directory with a `*`. A rule that fits no sound is not noticed.

## Files

`SoundDefinitions::read_layer` reads the files under `definitions\sounds` of a tree, and `SoundDefinitions::read` takes
them as layers, one for the base game and one for each mod. Any failure refuses them all, and each is reported at its
line. That directory holds no other kind of definition.

The file beside a sound has its name, `sounds\weapons\ak74\ak74_shoot.ltx`. It holds settings or a `preset` with no
header, and `SoundDefinitions::read_sidecar` reads it:

```ltx
preset = gunshot
volume = 0.8
```

`SoundDefinitions::resolve` gives a sound its settings in a tree, with the file beside it. In a tree that declares no
preset and no rule, the settings that the recording itself holds stand in for them, such as those of an X-Ray comment.
One rule or preset anywhere is enough for every other sound to have the defaults instead.

`SoundPaths` finds the file that plays as a sound: a WAV or an Ogg of its name. The WAV wins in one root, and a mod's file
over the game's in any format.

`SoundDefinitionWriter` writes both kinds of file. Every number reads back exactly.

## Checks

Run `cargo test --locked -p xrf-sound-definition`.
