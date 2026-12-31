# xrf-game-sound

Chooses the sounds of game objects in the game loop, so a replay chooses the same and scripts can change them.
Presentation only plays them.

`MaterialSounds::step` keeps no state. Each tick it takes the contacts of objects with materials (a step, a
jump or a landing) and picks cues (`SoundCue`, from [xrf-game-contract](../xrf-game-contract/README.md)) from the
material pair's sounds in `gamemtl.xr`, using the actor's `creatures\actor` pairs (`MaterialSoundTable`):

- **Steps** play one of the pair's step sounds at the step's power, never the same one twice in a row on the same
  ground, as X-Ray's `material_sound::play_next` does.
- **Jumps and landings:** X-Ray plays no sound of its own for them and leaves both to scripts. The defaults sound a
  jump as a running step and a soft landing as a running step. A landing faster than 4 m/s sounds as a sprinting step
  plus one of the pair's collide sounds, with volume scaled between `[sound] snd_collide_min_volume` and
  `snd_collide_max_volume`. Every step sound is a `SoundKind::Step`, the collide sound a `SoundKind::Collision`.
- **Wading** is not a special case: the contact has the passable material the body stands in, such as water or bushes,
  instead of the ground.

Every cue plays 0.5 m above the feet, where X-Ray plays a third-person step. Random draws use the game seed and tick.
Each object's last step sound is a `LastStepSound` row in the world's stores, the only saved state; the sound table and
volumes are static data.

`SoundHooks` has a modifier hook per contact kind: `sound.footstep`, `sound.jump` and `sound.landing`. Each receives the
contact and the default cues and returns the cues to play, so a script can keep, swap, rescale or silence them. An empty
list is silence.

## Sound ranges

`SoundRangeCache` maps a `SoundReference` to the distance at which creatures hear it, its `noise_distance`.

- It reads through a `SoundRangeSource`, which the server implements by
  [xrf-sound-definition](../../../../crates/xrf-sound-definition/README.md): a sound definition has the distance itself,
  and a path has that of the settings found for it in the tree.
- A new game reads every sound its configs and materials name before the first step. Any other sound is read when it
  is first played. A step gets the same result either way.
- A sound that does not read, or has no recording in the tree, logs one warning, and no creature hears it. A definition
  that lacks only some of its recordings is heard, and one warning names them.
- The cache is neither saved nor digested, and the game keeps it across level travel.

The `fixtures` feature builds `FixtureSoundRanges`, a fixed set for a dependent crate's tests.

## Checks

Run `cargo test --locked -p xrf-game-sound` from the repository root.
