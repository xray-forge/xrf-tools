# xray-particles

Reads, writes and edits `particles.xr` libraries. [xrf-particles](../xrf-particles/README.md) plays them.

A library holds named effects and groups:

- An **effect** (`ParticleEffect`, the engine's `CPEDef`) is a list of actions (a source emitting particles, gravity, a
  kill by age, and so on) stepped over a pool of particles, drawn as sprites of one shader and texture.
- A **group** (`ParticleGroup`) plays several effects, each from its start to its stop time on the group's clock, and
  can spawn child effects when a particle is born or dies.

## Read a library

```rust,no_run
use xray_particles::ParticlesFile;

fn main() -> xrf_error::XrfResult {
  let file = ParticlesFile::read_from_path(&"gamedata/particles.xr")?;

  println!("{} effects, {} groups", file.effects.effects.len(), file.groups.groups.len());

  Ok(())
}
```

## The file

`ParticlesFile` is the whole library: a `header` (version 1), an `effects` chunk and a `groups` chunk. Strings are
Windows-1251. Flags are raw `u32` fields; `ParticleEffectFlags` and `ParticleGroupEffectFlags` test and name their bits.

Reading follows `CPSLibrary::Load`:

- Only the header is required. A library without effects or without groups has none.
- Effects must be version 1 and groups version 3, the only versions the engine loads.
- An effect's sprite, frame, time limit, collision, velocity scale and rotation are optional, read only under their
  flags. Two of a modpack's effects draw no sprite.
- A group's effects and time limit are optional, reading as none and zero.

Reading refuses data the engine would silently drop, so a library writes back without loss:

- a root chunk the engine does not read;
- a first-generation chunk, which the engine skips;
- bytes left over in a chunk.

A missing required chunk or a malformed one is a parsing error naming it; malformed input never panics.

Effects and groups are sorted by name when read, and written in that order. A group's Shadow of Chernobyl effects
(`effects_old`) go to chunk 7, where that game reads them.

## Edit a library

Edits follow the SDK's particle editor:

- `ParticlesFile::insert_effect` and `insert_group` keep the lists in name order, and a name unique across both.
- `rename_effect` renames an effect and every group reference to it, children included; `rename_group` renames a group.
- `get`, `get_mut` and `remove` on `ParticlesEffectsChunk` and `ParticlesGroupsChunk` take an exact name.
- `validate` lists the faults the SDK refuses to save (`ParticlesFileIssue`): an effect with no `KillOld` action or with
  editor data that does not decode, a group playing an undefined effect, or a child flag with no child named. No shipped
  library has any.

### Editor actions

An effect keeps two copies of its actions: `actions`, which the engine plays, and `editor_data`, the SDK's named and
switchable property sets, which the SDK compiles into `actions` on every save. Every shipped effect carries both.

- `read_editor_actions` decodes the editor copy into `ParticleEditorAction`s.
- `set_editor_actions` replaces it and recompiles `actions` from the enabled ones.
- `ParticleEditorAction::new` starts an action at the SDK's defaults; `get_float`, `set` and their kin read and change
  its properties by name.

The engine never reads editor data, so it is kept as stored and decoded only on request. A library whose editor data
does not decode still reads.

Decoded editor data re-encodes byte for byte in every library checked:

- In the vanilla, Clear Sky, CoP-EE, extended, Gunslinger, modpack and xrf libraries it also compiles to the stored
  actions.
- In CoC and SGM, 1,119 effects compile to something other than what they play. Mostly, a converter wrote target colours
  as `Alpha, Scale, Color, TimeFrom, TimeTo`, which the SDK and this crate read in the SDK's own order. Saving those
  effects from their editor data changes how they play.

### Export as text

`export_to_path` unpacks a library into `header.ltx`, `effects.ltx` and `groups.ltx` in a directory: one section per
effect and group (tagged with `$type`), with sub-sections such as `<effect>.action.<index>` and `<effect>.sprite`.
`import_from_path` reads the directory back. `export` and `import` do the same in memory, through an
`xrf_fs::UnpackedDirectory`. The records are also `serde` types, for JSON.

## Checks

Run `cargo test --locked -p xray-particles` from the repository root. Malformed-input and editor tests build their bytes
by hand rather than through the writer, so a reader cannot pass just by agreeing with its own writer.
