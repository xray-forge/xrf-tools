# xrf-level-map-renderer

Makes a map of a level seen from above, for the editor and other hosts of a renderer. It opens the level, plans the map
from its request, draws it through [xrf-renderer](../xrf-renderer/README.md), and encodes the picture.

## Use

Without a view of the level:

1. `LevelMapTree::open` opens a level from a game's trees as a `LevelMapSource`.
2. `LevelMapRenderer::attach` takes the queue and the world of a running renderer, such as the one of
   [xrf-renderer-offscreen](../xrf-renderer-offscreen/README.md), and `with_look` a `LevelMapLook`: the weather, the
   hour and what is shown.
3. `LevelMapRenderer::render` draws the map a `LevelMapRequest` describes and removes its level from the GPU. It returns
   a `LevelMapDrawing`: the picture, the weather that lit it and the parts of the level that could not be drawn.

With a viewport that shows the level already, as the editor's does:

1. Fill a `LevelMapRequest`: the area, the heights, the pixels of the longer side and the quality. The constants
   `LEVEL_MAP_DEFAULT_*` are its defaults.
2. `LevelMapRequest::plan` returns a `LevelMapPlan`: the size in pixels, the tiles, the ground a pixel covers and the
   supersampling. It refuses what describes no map, before a level is read.
3. Send `LevelMapRequest::to_capture` to the renderer as `RenderCommand::CaptureMap`.
4. `LevelMapTiles::receive` waits for the tiles, reports them to a job and returns the map.

The alpha of a map is its coverage, transparent where no geometry is. `LevelMapPicture` resizes the map, lays it over a
backdrop and encodes it as a `LevelMapFormat`: PNG, TGA or DDS.

## Limits

- The area is in engine space, as `bound_rect` of `level.ltx` is. The box of a level is in the renderer's space, where
  `z` is negated.
- A host with its own viewport sets the weather, water, shadows and spawned objects there before the capture.
- `LEVEL_MAP_WEATHER_CYCLE` names the weather of the engine's own maps, which not every game has.
- A supersampled tile must fit a texture of 8192 pixels, which every GPU draws.

## Checks

Run `cargo test -p xrf-level-map-renderer` from the repository root.
