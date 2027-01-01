# xrf-level-map-renderer

Makes a map of a level seen from above, for the editor and other hosts of a renderer. It opens the level, plans the map
from its request, draws it through [xrf-renderer](../xrf-renderer/README.md), marks the level's objects on it, and
encodes the picture.

## Use

Without a view of the level:

1. `LevelMapTree::open` opens a level from a game's trees as a `LevelMapSource`. Its `get_volume` gives the level's
   own box, for the heights and for a level whose `level.ltx` places no map.
2. `LevelMapRenderer::attach` takes the queue and the world of a running renderer, such as the one of
   [xrf-renderer-offscreen](../xrf-renderer-offscreen/README.md), and `with_look` a `LevelMapLook`: the weather, the
   hour, what is shown, and console commands of light and colour.
3. `LevelMapRenderer::render` draws the map a `LevelMapRequest` describes and removes its level from the GPU. It returns
   a `LevelMapDrawing`: the picture, the weather that lit it and the parts of the level that could not be drawn. The
   light and the exposure are the look's, else those of the game's shipped console defaults, never those of a user.

With a viewport that shows the level already, as the editor's does:

1. Fill a `LevelMapRequest`: the area, the heights, the pixels of the longer side and the quality. The constants
   `LEVEL_MAP_DEFAULT_*` are its defaults.
2. `LevelMapRequest::plan` returns a `LevelMapPlan`: the size in pixels, the tiles, the ground a pixel covers and the
   supersampling. It refuses what describes no map, before a level is read.
3. Send `LevelMapRequest::to_capture` to the renderer as `RenderCommand::CaptureMap`.
4. `LevelMapTiles::receive` waits for the tiles, reports them to a job and returns the map.

The alpha of a map is its coverage, transparent where no geometry is. `LevelMapPicture` resizes the map, lays it over a
backdrop and encodes it as a `LevelMapFormat`: PNG, TGA or DDS.

To mark the level's objects, `LevelMapSource::read_annotations` or `LevelAnnotations::read` finds them.
`AnnotationCanvas::draw` draws the kinds asked for as an SVG over the map's area, and `AnnotationPicture::rasterise`
turns that SVG into a picture to lay over the map. `LevelAnnotations::list_unreadable` names the files of the level
whose objects are missing because they do not read.

## Limits

- The area is in engine space, as `bound_rect` of `level.ltx` is. The bounds of an open level are in the renderer's
  space, where `z` is negated; `LevelMapVolume` converts them.
- A host with its own viewport sets the weather, water, shadows and spawned objects there before the capture.
- `LEVEL_MAP_WEATHER_CYCLE` names the weather of the engine's own maps, which not every game has.
- Names in annotations use the system's fonts, so their pixels differ between machines. The SVG does not. On a system
  with no fitting font, `AnnotationPicture::rasterise` leaves the names out.
- A supersampled tile must fit a texture of 8192 pixels, which every GPU draws.

## Checks

Run `cargo test -p xrf-level-map-renderer` from the repository root.
