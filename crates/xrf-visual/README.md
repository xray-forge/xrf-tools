# xrf-visual

Prepares models and X-Ray levels for a renderer, each with a serializable description.

- Converts models to renderer space, and packs a level's sectors, its grass and its lights.
- Bakes skeletal motions.
- Resolves a model's texture and motion dependencies.

The native renderer and the editor's model and level viewers draw its packages. The crate itself does not render;
surface alpha and THM materials are in [xrf-material-xray-import](../xrf-material-xray-import/README.md).

## Prepare a model for a viewer

```rust,no_run
use xray_ogf::OgfFile;
use xrf_visual::VisualPacker;

fn main() -> xrf_error::XrfResult {
  let file = OgfFile::read_from_path(&"gamedata/meshes/example.ogf")?;
  let package = VisualPacker::pack(&file);

  for part in package.list_drawn() {
    let level = part.geometry.get_default_level();

    println!("{:?}: {} of {} indices", part.submesh.texture_name, level.count, part.geometry.index_count);
  }

  Ok(())
}
```

- A `VisualPackage` pairs one `VisualDescription` with a `VisualMesh` for each submesh that can be drawn. Clones of a
  package share its meshes, so copying one is cheap.
- `VisualPacker::pack_model` packs the meshes of [xrf-mesh](../xrf-mesh/README.md) the same way, with the skeleton that
  moves them. `VisualPacker::pack_meshes` does so for rigid ones, such as those of `VisualShape`. An OGF's
  parts are read into the same type before they are packed.

## Geometry and draw ranges

**Coordinates.** Packing converts to renderer space by negating `z`, and reverses triangle winding to match.
`convert_vector` and `convert_declared_bounds` apply the same conversion to anything placed beside the model.

**Skipped parts.** Packing never fails. A submesh without drawable geometry becomes `VisualSubmeshContent::Skipped`,
with a `VisualSkipCause` (`Unsupported` storage or `Malformed` geometry) and a reason. Check each submesh: a package can
hold parts that cannot be drawn. `VisualPacker::pack` packs skinned vertices only, and `VisualPacker::pack_static` the
static ones of a rigid object.

**Geometry.** A `VisualMesh` holds positions, normals, tangents, binormals, UVs, indices and an optional skin. Its
`VisualGeometry` holds what is known of it without reading it: counts, detail levels and bounds.

- `detail_levels` lists every range that can be drawn, finest first and never empty; `get_default_level` returns the
  finest.
- Do not draw the whole index buffer: a progressive mesh stores several detail levels in it.

**Bounds.** The description keeps both the declared bounds (converted) and the computed bounds of the packed geometry.
Computed bounds are absent when no submesh produced geometry.

**Skinning.** A skin binds each vertex to bones of the model's list. `VisualPoser::pose` freezes a skinned package in a
rest pose as static geometry; parts without a skin stay shared with the package.

## Resolve external assets

```rust,no_run
use xray_ogf::OgfFile;
use xrf_vfs::{XrayMountMode, XraySearchPlan};
use xrf_visual::{VisualDependencies, VisualPacker};

fn main() -> xrf_error::XrfResult {
  let file = OgfFile::read_from_path(&"gamedata/meshes/example.ogf")?;
  let package = VisualPacker::pack(&file);
  let search = XraySearchPlan::new()
    .with_root_mode("gamedata", "gamedata", XrayMountMode::Directory)?
    .open()?;
  let dependencies = VisualDependencies::resolve(&package.description, &search);

  println!("First submesh texture: {:?}", dependencies.find_texture(0));

  Ok(())
}
```

- Texture dependencies keep their submesh index and resolve as the renderer does, substituting
  `ed\ed_not_existing_texture` for a missing one.
- Motion references (`.omf` libraries) have no substitute. One containing a mask can resolve to several assets. Of
  several motions with one name, that of the last library plays.
- Embedded motions are already in the model and are not external dependencies.
- Resolution never fails as a whole; a reference that cannot be looked up reports a rejected resolution.
- The caller decides which roots the search covers, and in what order.
- A submesh keeps its shader and texture as names. `XraySurfaceResolver::describe_submesh` of `xrf-material-xray-import`
  describes the surface they draw.

## Animation

`VisualMotionBaker::bake` takes the skeleton's bones, their bind data, its partitions and one `SkeletonMotion`, a
definition paired with its payload. It returns every frame as model-space bone transforms in renderer space,
`VisualTransform::FLOATS` floats each. `VisualMotionBaker::describe` returns the frame count, duration and number of
animated bones without posing a frame.

- Find motions through a `SkeletonMotionBank` (`find_motion`), which pairs them by ordinal, not by payload label.
- Each key run is matched to a bone by name, as the engine does. Bones no motion drives keep their bind transforms.
- The frame count is that of the decoded keys, not the count the motion declares.
- Baking fails when the bind records do not match the bones, or the key payload does not match the partitions.

`VisualMotions::of` keeps the skeleton and embedded motions of an OGF, so that posing a motion does not read the file
again. It returns `None` for a visual without a bind pose. `VisualMotions::of_skeleton` does the same from an
`OgfSkeleton`; `VisualDependencies::resolve_motions` then locates only the animation files.

- `bake_named` and `describe_named` find a motion by name in the visual's own motions first, then in its OMF files,
  which are parsed once where the search's cache retains them.
- `list_names` returns every playable motion, in that order.
- `read_skeleton` returns an `AnimatedSkeleton` with all of them.

`AnimatedSkeleton` and `AnimationMixer` play motions as the game does, on the types of
[xrf-skeleton](../xrf-skeleton/README.md) alone, so they play a `Skeleton` and `ClipSet`s from any file. An
`AnimationLibrary` holds one `ClipSet`, which every skeleton that plays it shares.

## Levels

- `SectorPacker` packs everything one sector reaches into one buffer: baked geometry, instance groups of placed visuals
  with their detail bands, and impostors. An unreadable visual is recorded as a `SectorSkip` and does not fail the
  sector.
- Sectors and grass are packed into one byte buffer each. A `VisualSection` is a little-endian byte range of it.
- `DetailsPacker` packs a level's grass: its detail models, and each planted slot with the collision triangles under it.
- `LightsPacker` collects a level's lights: hanging lamps on their bones, idle lights of zones, trail lights of
  artefacts, and the level file's own lights except the sun. `describe_own_light` gives the light of one object
  (`ObjectLight`) in the object's own space, for a host whose objects carry their lights; `LightDescription::placed_at`
  then places it. Colour animations come from `lanims.xr`.
- `HemiEstimator` estimates the hemisphere lighting of an object from the level's collision and lights.

## Checks

Run `cargo test --locked -p xrf-visual` from the repository root.

The optional `typescript-bindings` feature derives frontend types for the descriptions. Meshes and buffers stay in Rust.
