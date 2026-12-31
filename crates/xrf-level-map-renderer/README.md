# xrf-level-map-renderer

Makes a map of a level seen from above, for the editor and other hosts of a renderer. It plans the map from its request,
receives the tiles that [xrf-renderer](../xrf-renderer/README.md) draws, and encodes the picture.

## Use

1. Fill a `LevelMapRequest`: the area, the heights, the pixels of the longer side and the quality. The constants
   `LEVEL_MAP_DEFAULT_*` are its defaults.
2. `LevelMapRequest::plan` returns a `LevelMapPlan`: the size in pixels, the tiles, the ground a pixel covers and the
   supersampling. It refuses what describes no map, before a level is read.
3. Send `LevelMapRequest::to_capture` to the renderer as `RenderCommand::CaptureMap`.
4. `LevelMapTiles::receive` waits for the tiles, reports them to a job and returns the map. Its alpha is the coverage,
   transparent where no geometry is.
5. `LevelMapPicture` resizes the map, lays it over a backdrop and encodes it as a `LevelMapFormat`: PNG, TGA or DDS.

## Limits

- The area is in engine space, as `bound_rect` of `level.ltx` is. The box of a level is in the renderer's space, where
  `z` is negated.
- The host shows the level in a viewport, and sets its weather, water, shadows and spawned objects before the capture.
  `LEVEL_MAP_WEATHER_CYCLE` names the weather of the engine's own maps, which not every game has.
- A supersampled tile must fit a texture of 8192 pixels, which every GPU draws.

## Checks

Run `cargo test -p xrf-level-map-renderer` from the repository root.
