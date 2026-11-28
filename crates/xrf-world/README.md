# xrf-world

Decides what is in a level each frame, for [xrf-renderer](../xrf-renderer/README.md) to draw: the cameras, the
weather, the level streaming into its scene, its skinned objects' poses, and the level's sound. It runs inline on the
render thread before each frame and hands the renderer one frame's input: the renderer draws, this crate decides what
there is to draw.

The desktop app owns one `World`, shares it with the renderer as its `RenderWorld`, and steers it from its viewport
commands.

## The world and its viewports

`World::new(workers)` makes a world that reads levels and weather on the renderer's `RenderWorkers` pool. Everything it
holds is keyed by `RenderViewportId`.

- **`attach(viewport, sink)`** starts a viewport's world; it is the only way one starts. A command or frame naming a
  viewport not attached (or since detached) does nothing. `detach` ends it.
- **The event sink** (`WorldEventSink`) receives the viewport's `WorldViewportEvent`s: `Camera` while the camera moves
  and once after it stops, and `Weather` as the weather changes, a few times a second at most.
- **`set_camera`** describes the viewport's camera, a `WorldCamera`:
  - `Fly`, turned by dragging and moved by keys, for walking a level;
  - `Orbit` around a target, for a model or texture preview.

  Described again from the same start, a camera keeps where it has been moved. `command_camera` and `send_input` move
  it.

- **`set_toggles`** sets what plays from the next frame (`WorldToggles`): rain, lightning, wind, campfires, ambient
  effects, which groups of spawned objects stream in, and which sound categories are heard. By default everything
  plays except the objects a new game releases.

## Levels and scenes

`show_level(viewport, source)` shows a level in a viewport and plays its weather there; `None` shows nothing. It returns
the `RenderSceneId` that load reports name.

The source is a `WorldLevelSource`, which the app implements. It extends the renderer's `RenderLevelSource` with every
read the world makes: packed sectors, lights, spawns and their models, grass, particles, motions, and the level's
weather (a `WorldLevelWeather` whose `render` part the renderer draws with). Each read is called from loader threads,
several at once.

### Shared scenes

Viewports whose sources return the same `get_scene_key` share one scene, streamed, posed and played once for all of
them.

- The first viewport showing it drives it: the scene streams around that viewport's camera and poses its skinned
  objects as that viewport asks (`pose_model`).
- When the driver leaves, the next viewer drives. When the last leaves, the scene is dropped.
- `reload_scene(key, source, reload)` moves a shared scene to a new source for the same level, keeping its id and
  viewers. Only the parts `reload` names (the renderer's `LevelParts`) are read again, each replacing what was drawn
  once read.
- `reopen_scene(key, source)` streams the level afresh as a new scene, which every viewer of the old one then shows.

### Objects

A scene stands its objects by key (`WorldObjectKey`, opaque to the world), each as a visual read by name through the
source's `read_spawn_models` and posted once as a model.

- By default they are the level's own spawn, read once through `read_spawn`, keyed by each object's index and lit as the
  source lit them.
- `set_object_feed(viewport, feed)` stands the objects of the viewport's scene from a host's `WorldObjectFeed` instead,
  as the game stands the objects its simulation brings online: what stood leaves, and the spawn is not read again. The
  feed is read on the render thread once a frame, under the world's lock: it appends every standing object
  (`WorldFedObject`: key, the name picks and the one-by-one hiding know it by, visual, place, and its spawn group,
  where one holds it; an object no group holds, as a creature, always stands), keys ascending, and answers the
  revision they are at, or answers `Unchanged` while that holds, so the world merges only when it moves. A feed
  `Waiting` for its first answer holds the scene's spawned objects unloaded. A fed object is lit by the source's
  `read_hemi` estimate where it stands, on the workers, before it stands; one whose visual, place, group or pick name
  changes stands again. The scene keeps the feed through a reopen and a renderer's restart.
- A model stays posted until the scene clears, even once no object stands as it.

### Reports

- `measure_surfaces` reports how much each shader table entry draws in the level a viewport shows.
- `describe_problems` reports what could not be drawn as asked.

### Weather

A scene reads its level's weather once; every viewer plays from that read. Weather plays per viewport:

- `play_weather`, `set_weather_control`, `seek_weather`;
- `play_weather_effect`;
- `play_ambient_effect`, near the driving camera and never indoors.

### Sound

One viewport is heard at a time, from its camera; every other scene plays on silent. The heard viewport is the one
`pin_listener` pins, else the one `set_listener` names, else the last to show a level.

- The source's `read_sounds` gives the level's static sounds and music tracks, and `open_sound` the `WorldSoundSink`
  the scene's sound frames go to; a source that opens none is not heard.
- `open_sound_cues(viewport)` answers where a host plays its one-off sounds in the viewport's scene (`WorldSoundCues`),
  as the game plays the player's footsteps. The host opens it once a level and plays into it from its own thread
  without the world: `play(cue)` (`WorldSoundCue`: a reference the source's `read_sound` finds, its kind, where, 2D or
  not, how loud) reads the sound there the first time it is asked for and queues the cue, which the scene's sound
  starts at its next frame.
- `has_sound` tells whether a viewport's scene plays sound, `report_sound` reports it, and `command_music` steers its
  music.

## Each frame

As the renderer's `RenderWorld`, the world answers the render thread before each frame:

1. **`advance_view`** moves each viewport's camera and weather and returns what its view draws. A frame for a viewport
   not attached does nothing.
2. **`advance_scenes`** moves every scene to the frame's time by its driving viewport and returns its updates
   (streamed sectors and models, poses, effects, progress). It takes in what the renderer reported about the last frame:
   sector and model failures, finished effects.

- The world allocates the handles of the items it posts with `xrf-renderer-core`'s `ProxyAllocator`, so the renderer
  inserts each at the handle the world already holds.
- When the renderer releases its GPU, `restart_scenes` streams every scene in again from the start.

## Contract and host

- The contract types (`World*` under `src/contract/`) cross IPC to the page. The `typescript-bindings` feature derives
  their Specta types for the generated mirrors.
- What the host provides (`src/host/`: the level source, its weather, ambients and sounds, the event and sound sinks,
  the view and object feeds) stays in-process.

## Checks

Run `cargo test --locked -p xrf-world` from the repository root.

Sources: [`World`](src/world.rs), its [level source](src/host/world_level_source.rs), the
[level](src/level/world_level.rs) and its [streaming](src/level/streaming/), the [weather](src/weather/) and the
[cameras](src/camera/).
