# xrf-sound-definition

Definitions of sounds: how far a sound carries, how loud it plays and how far creatures hear it. A definition of the
game names a `sound`, which lists its recordings. X-Ray's data names a recording by its path, and rules give that one
its settings. This crate reads and writes these definitions, finds the settings of a path, and describes them as
schemas.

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

## Sounds

A sound is a definition, in the syntax of [xrf-definition](../xrf-definition/README.md), as presets and rules are.
`SoundSchemas::create` describes the fields of each.

```ltx
[sound.weapons.ak74.shot]
noise_distance = 200
pitch_variation = 0.03
layers.near = { files = [sounds\weapons\ak74\shot_1.ogg, sounds\weapons\ak74\shot_2.ogg], min_distance = 5, volume = 2 }
layers.far = { files = [sounds\weapons\ak74\shot_far.ogg], min_distance = 100, max_distance = 600 }

[sound.ambient.cave.drip]
files = sounds\ambient\drip_1.wav, sounds\ambient\drip_2.wav
max_distance = 20
```

- Its layers play together, and each play takes one of a layer's files. The `files` of a sound itself are one more
  layer, so a sound with a single one needs no name for it.
- A file is a full path, with the directory `sounds` and the extension, and stands for that file alone: a mod's
  `shot.wav` does not replace `sounds\shot.ogg`. A `*` is refused.
- Each setting of a layer comes from the first that sets it: the layer, the sound, the sound's `preset`, the defaults.
  A rule for the path of a recording gives the sound nothing.
- Creatures hear a sound as a whole, so `noise_distance` is the sound's alone.
- `pitch_variation` and `volume_variation` are the largest change at each play, up or down: `0.03` is 3%. Both are zero
  by default.
- A mod changes one layer or adds another with a patch: `![sound.weapons.ak74.shot]` and `layers.far.volume = 0.5`.
- A header's name ends at `layers`, so no part of a sound's name can be that word.

`SoundDefinitions::sounds` holds them by name. Whether the tree has the recordings is not checked.

## Presets and rules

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

- A rule names a sound as X-Ray does, by its path under `sounds` without the extension. Case and the kind of slash do not matter.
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
- A path that no sound can have is refused: one with a `?`, or a directory with a `*`. A rule that fits
  no sound is not noticed.

## Files

`SoundDefinitions::read_layer` reads the files under `definitions\sounds` of a tree, and `SoundDefinitions::read` takes
them as layers, one for the base game and one for each mod. After any failure it declares nothing but the
names, by which others are checked, and each is reported at its line. That directory holds no other kind of definition.

The file beside a sound has its name, `sounds\weapons\ak74\ak74_shoot.ltx`. It holds settings or a `preset` with no
header, and `SoundDefinitions::read_sidecar` reads it:

```ltx
preset = gunshot
volume = 0.8
```

`SoundDefinitions::resolve` gives a path its settings in a tree, with the file beside the sound. In a tree that declares
no rule, the settings that the recording itself holds stand in, such as those of an X-Ray comment. One rule anywhere is
enough for every other path to have the defaults instead.

`SoundPaths` finds the file that plays as a sound. A full path is that file alone. A name of X-Ray's is a WAV or an Ogg
of that name: the WAV wins in one root, and a mod's file over the game's in any format.

`SoundDefinitionWriter` writes sounds, presets with rules, and the file beside a sound. Every number reads back exactly.

## Checks

Run `cargo test --locked -p xrf-sound-definition`.
