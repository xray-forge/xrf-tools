# xrf-game-sound

The sounds game objects make, chosen in the game loop so a replay chooses alike and scripts may change them.
Presentation only plays what the loop chose.

`MaterialSounds::step` keeps no state of its own. Each tick it takes the contacts objects made with materials, a step, a jump or a
landing, and chooses cues from the sounds of the owner material and the ground's pair in `gamemtl.xr`
(`MaterialSoundTable`, the actor's `creatures\actor` pairs):

- A step plays one of the pair's step sounds at its power, never the last one again on the same ground, as X-Ray's
  `material_sound::play_next` does.
- X-Ray plays no jump or landing sound of its own and leaves both to scripts (`CActor_on_jump`, `CActor_on_land`). The
  defaults sound a jump as a running step and a landing as a step: a soft one as a running step, one faster than 4 m/s
  as a sprinting step with one of the pair's collide sounds, its volume by X-Ray's character impact scale between
  `[sound] snd_collide_min_volume` and `snd_collide_max_volume` (`MaterialSoundsConfig`).
- Wading needs nothing here: the contact names the passable material the body stands in, such as water or bushes,
  before the ground under it, as X-Ray's character takes its last material.

Every cue plays 0.5 m above the feet, where X-Ray's step manager plays a third-person step. The draws use the game seed
at the tick. Each object's last step sound is a `LastStepSound` row in the game world's stores, the only state
saved and digested; the table and volumes live in the game's static data.

`SoundHooks` holds a modifier hook for each contact kind: `sound.footstep`, `sound.jump` and `sound.landing`. Each gets
the contact and the default cues and returns the cues to play, so a script may keep, swap, re-scale or silence them; an
empty list is silence. The defaults keep the cues.
