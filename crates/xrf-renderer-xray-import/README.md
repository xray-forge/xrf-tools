# xrf-renderer-xray-import

Turns what X-Ray's files hold into what [xrf-renderer](../xrf-renderer/README.md) draws, in the types of
[xrf-renderer-contract](../xrf-renderer-contract/README.md). The renderer then reads no X-Ray format itself.

| Type                        | Gives                                                                                |
| --------------------------- | ------------------------------------------------------------------------------------ |
| `XraySectorImport`          | The geometry of one sector of a level, as a `StaticSector`                           |
| `XraySectorSize`            | An upper bound of that geometry from the visuals' headers, as a `StaticSectorSize`   |
| `XrayGrassImport`           | The grass of a level, as a `RenderSceneGrass`                                        |
| `XrayAiMapImport`           | The AI map of a level, as a `RenderLevelAiMap` for the debug views                   |
| `XrayLightImport`           | A light of a level or an object, as a `RenderLight`                                  |
| `XrayParticleSpriteImport`  | How the particles of an effect are drawn, as a `RenderParticleSprite`                |
| `XrayTextureSequenceImport` | The frames of an animated texture from its `.seq` list, as a `RenderTextureSequence` |
| `XrayWetSurfacesImport`     | How rain wets a level's surfaces, as `RenderWetSurfaces`                             |

It needs no graphics device, so a loader thread can run it.

## Import a sector

```rust,no_run
use std::sync::Arc;

use xray_chunk::ChunkDataSource;
use xray_level::{LevelGeomSource, LevelSectorComposition, LevelVisualsChunk};
use xrf_material::Material;
use xrf_renderer_xray_import::XraySectorImport;

fn print_sector<D: ChunkDataSource>(
  visuals: &LevelVisualsChunk,
  geometry: &LevelGeomSource<D>,
  materials: &Arc<[Material]>,
  root: u32,
) {
  let composition = LevelSectorComposition::of(visuals, root);
  let imported = XraySectorImport::new(visuals, None, geometry, materials).import(0, &composition);

  println!("{} surfaces", imported.sector.sections.len());

  for skip in &imported.skipped {
    println!("visual {} left out: {}", skip.drawable, skip.reason);
  }
}
```

- **Sections.** Visuals that stand in one place are merged by surface. A progressive one is baked at its finest window.
- **Meshes.** A visual with a placement (`FTreeVisual`) is read once and lists every place it stands, with up to four
  detail bands taken from its slide windows.
- **Impostors.** Each `MT_LOD` visual becomes an impostor, and the trees it covers name it.
- **Space.** Positions, directions, placements and winding are converted to the renderer's space, as `convert_vector` of
  [xrf-visual](../xrf-visual/README.md) does.
- **Baked light.** A vertex's last word holds its lightmap coordinate, or its own baked colour when its declaration has
  none.

Importing never fails: a visual that cannot be read is left out and listed in `ImportedSector::skipped`.

## Import the grass

```rust,no_run
use xray_level::{LevelCformGeometry, LevelDetailsFile};
use xrf_renderer_xray_import::XrayGrassImport;

fn print_grass(details: &LevelDetailsFile, cutoffs: &[f32], collision: &LevelCformGeometry) {
  let grass = XrayGrassImport::new(details, cutoffs, collision, &|_material| false).import();

  println!("{} planted slots", grass.slots.len());
}
```

- **Slots.** A slot is kept when it plants something and a collision triangle lies under it. Each lists the triangles its
  tufts may stand on, without those of a material `is_passable` names.
- **Models.** Each keeps the range of scales it is planted at: half of the file's least, and 0.9 of its most.
- **Cutoffs.** One alpha cutoff a model, in the file's order. A model past the end of the list takes zero.

## Import a light

```rust,no_run
use xrf_engine_target::XrayEngine;
use xrf_renderer_xray_import::XrayLightImport;
use xrf_visual::LightDescription;

fn print_light(light: &LightDescription) {
  let imported = XrayLightImport::import(light, XrayEngine::Vanilla);

  println!("reaches {} m, shafts {}", imported.max_range, imported.volumetrics.is_enabled);
}
```

- **Bulb.** What gives the light sets the size of its bulb: a lamp, a campfire, a zone's glow.
- **Shafts.** The stock engine gives them to the lights that ask, and the extended one to every light that describes
  them, fainter and fading with distance.
- **At rest.** The light is imported as it is placed. Its animation, flicker and switching are for the caller to play.

## Import a particle sprite

```rust,no_run
use xray_particles::ParticleEffect;
use xrf_material::ParticleMaterial;
use xrf_renderer_xray_import::XrayParticleSpriteImport;

fn print_sprite(effect: &ParticleEffect, material: ParticleMaterial) {
  let sprite = XrayParticleSpriteImport::import(effect, material);

  println!("{}: {:?}", effect.name, sprite.alignment);
}
```

- **Flags.** An effect stores values that its flags leave unused. Only those in use are imported.
- **Standing still.** A sprite that follows its path has none while its particle stands still, so the effect's rotation
  lays it then.

## Checks

Run `cargo test --locked -p xrf-renderer-xray-import` from the repository root.
