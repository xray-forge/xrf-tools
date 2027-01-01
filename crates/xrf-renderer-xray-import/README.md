# xrf-renderer-xray-import

Turns what X-Ray's files hold into what [xrf-renderer](../xrf-renderer/README.md) draws, in the types of
[xrf-renderer-contract](../xrf-renderer-contract/README.md). The renderer then reads no X-Ray format itself.

| Type                   | Gives                                                                              |
| ---------------------- | ---------------------------------------------------------------------------------- |
| `XraySectorImport`     | The geometry of one sector of a level, as a `StaticSector`                         |
| `XraySectorSize`       | An upper bound of that geometry from the visuals' headers, as a `StaticSectorSize` |
| `RenderSkeletonImport` | The skeleton of a skinned visual, as a `RenderModelSkeleton`                       |

It needs no graphics device, so a loader thread can run it.

## Import a sector

```rust,no_run
use xray_chunk::ChunkDataSource;
use xray_level::{LevelGeomSource, LevelSectorComposition, LevelVisualsChunk};
use xrf_renderer_xray_import::XraySectorImport;

fn print_sector<D: ChunkDataSource>(visuals: &LevelVisualsChunk, geometry: &LevelGeomSource<D>, root: u32) {
  let composition = LevelSectorComposition::of(visuals, root);
  let imported = XraySectorImport::new(visuals, None, geometry).import(0, &composition);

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

## Checks

Run `cargo test --locked -p xrf-renderer-xray-import` from the repository root.
