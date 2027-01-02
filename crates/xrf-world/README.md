# xrf-world

Decides what is in a level each frame, for [xrf-renderer](../xrf-renderer/README.md) to draw: the cameras, the
weather, the level streaming into its scene, its skinned objects' poses, and the level's sound. It runs inline on the
render thread before each frame and gives the renderer that frame's input.

The editor and the game each own one `World`, share it with the renderer as its `RenderWorld`, and steer it: the editor
from its viewport commands, the game from its play.

## The world and its viewports

`World::new(workers)` creates a world that reads levels and weather on the application's `LoadWorkers`
([xrf-streaming](../xrf-streaming/README.md)). Everything it holds is keyed by `RenderViewportId`.

- **`attach(viewport, sink)`** starts a viewport's world; it is the only way one starts. A command or frame naming a
  viewport not attached (or since detached) does nothing. `detach` ends it.
- **The event sink** (`WorldEventSink`) receives the viewport's `WorldViewportEvent`s: `Camera` while the camera moves
  and once after it stops, and `Weather` as the weather changes, a few times a second at most.
- **`set_camera`** describes the viewport's camera, a `WorldCamera`:
  - `Fly`, turned by dragging and moved by keys, for walking a level;
  - `Orbit` around a target, for a model or texture preview.

  Described again from the same start, a camera keeps where it has been moved. `command_camera` and `send_input` move
  it.

  Each frame's camera carries its jumps (`CameraFrame::jumps`): a cut for a new start or kind of camera, a reset, and a
  host's view taken or let go, and whatever a host declares in `WorldHostView::jump`. The renderer measures no motion
  across a jump and starts its histories over on a cut; the listener crosses one at no speed. A camera whose driver
  declares every jump (`CameraJumps::is_complete`: the world's own, and a host whose `declares_jumps` says so, as the
  game's does) is never guessed to cut, so a flick or a fast flight keeps its histories.

- **`set_view_provider`** hands a viewport's camera to a host's `WorldViewProvider`, read each frame, and its weather
  clock too when the host runs the day. `set_camera` takes the camera back; `release_view_provider` drops the provider.
- **`set_covered`** marks the viewport's picture as covered by the host, as by a loading view. Its level then streams
  at load pace and posts up to 128 models a frame instead of 16.
- **`set_toggles`** sets what plays from the next frame (`WorldToggles`): rain, lightning, wind, campfires, ambient
  effects, which groups of spawned objects stream in, and which sound categories are heard. By default everything
  plays except the objects a new game releases.

## Levels and scenes

`show_level(viewport, source)` shows a level in a viewport and plays its weather there; `None` shows nothing. It returns
the `RenderSceneId` that load reports name.

The source is a `WorldSceneSource`, which the editor implements. It extends the renderer's `RenderAssetSource` with
every read the world makes: packed sectors, lights, spawns and their models, grass, particles, motions, and the level's
weather (a `WorldLevelWeather` whose `render` part the renderer draws with). A source gives its spawned objects; every
other read is empty by default. Each is called from loader threads, several at once. The world places each light in the
scene and plays what changes of it: colour animations, flicker, and campfires and zones that go out. It plays the level's particles (`WorldLevelParticles`) with
[xrf-particles](../xrf-particles/README.md): what plays where is decided before a frame, and the renderer then steps the
simulation for the views it draws, as a `RenderParticleSimulation`.

### Shared scenes

Viewports whose sources return the same `get_scene_key` share one scene, streamed, posed and played once for all of
them.

- The first viewport showing it drives it: the scene streams around that viewport's camera and poses its skinned
  objects as that viewport asks (`pose_model`).
- When the driver leaves, the next viewer drives. When the last leaves, a scene that was never ready or has no
  key is dropped. Any other is released: kept at the lowest priority until the renderer evicts it or a source asks for
  the level again.
- `reload_scene(key, source, reload)` moves a shared scene to a new source for the same level, keeping its id and
  viewers. Only the parts `reload` names (`WorldLevelParts`) are read again, each replacing what was drawn
  once read.
- `reopen_scene(key, source)` streams the level afresh as a new scene, which every viewer of the old one then shows.

### Kept levels

A host can keep a level loaded while no viewport shows it, as the game does with the level it preloads for travel:

- `load_level(source, objects)` keeps the level's scene and returns its `RenderSceneId`. Sources with the same key share
  one scene. Its parts stream in and nothing in it plays; a later `show_level` shows it already loaded.
- `set_level_priority(scene, priority)` sets the `StreamingPriority` of its loads while no viewport shows it. It starts
  low, behind every shown level, which streams at the highest.
- `preload_models(scene, models)` reads models into the kept scene before the objects that use them arrive, so they are
  drawn, traced and posed as soon as the level shows. `preload_lights(scene, lights)` does so for the lights they give.
- `unload_level(scene)` stops keeping the level. Once no viewport shows it, its scene is dropped or released as above.

### Objects

A scene places its objects by an opaque key (`WorldObjectKey`). Each visual is read by name through the source's
`read_spawn_models` and posted once as a model.

- By default the objects are the level's spawn, read once through `read_spawn`, keyed by index and lit as the source
  lit them.
- `set_object_provider(viewport, provider)` replaces the spawn with a host's `WorldObjectProvider`, as the game does for
  objects its simulation brings online. Current objects are removed and the spawn is not read again.
- Only a shown scene reads its provider: once per frame on the render thread, under the world's lock, through one `read`
  that fills a `WorldObjectFrame`: the frame's transforms, animation cycles, effects, lights, grass benders and shots,
  all from one sample of the host's state. It appends every current object (`WorldHostObject`: key, pick name, visual,
  transform and optional spawn group) in ascending key order with a revision, or returns `Unchanged`, so the world
  merges only on new revisions. With the objects it lists the light that each of them gives (`WorldHostObjectLight`),
  even an object that is not drawn. `Waiting` fills nothing and keeps the scene's objects unloaded until the first
  answer.
- A host's effects, sounds and other lights stand at a `WorldHostAnchor`: a socket of an object, as a weapon's muzzle, a
  place by an object, as a rocket's trail, or a fixed place, as an explosion's.
- A `WorldHostEffect` plays once. A `WorldHostSustainedEffect` or `WorldHostSustainedSound` lasts while the host lists
  its key (`WorldEffectKey`) and moves with its anchor. Once unlisted, the effect emits no more and its living particles
  die out, and the sound, which loops, fades.
- A `WorldHostLaunch` draws an object on its way from a socket to its true place, by a `share` that the host lowers
  to 0. The way is measured when the launch is first listed. The object's anchored effects, sounds and lights come along.
- Hosted objects are lit by the source's `read_hemi` estimate on the workers before they are placed. Objects without a
  spawn group, such as creatures, are always shown. A change of visual, transform, group, pick name or the bones it
  shows (`bone_visibility`) re-places the object. The scene keeps the provider across reopens and renderer restarts.
- In play an object is placed only once its model's textures were uploaded or failed and the skeleton that poses it is
  read, so it is never drawn blank or unposed. While the level opens or the host covers the picture, objects are placed
  at once, as the load waits for both.
- `WorldObjectFrame::resident_models` names models to keep loaded with no object using them, such as the weapons a
  player carries.
- An object may be attached to a bone of another (`WorldHostAttachment`). It is placed once its parent stands and the
  parent's skeleton is read, follows the bone as the parent is posed, and is lit as its parent. Without the bone it is
  not drawn, with a warning. Attaching to a model and hiding its bones both need its skeleton
  (`WorldObjectModel::is_animated`).
- An object's light (`WorldObjectLight`: the light, and the visual whose bone it hangs on) is read once on the workers
  (`read_object_lights`) and stands from then on, without waiting for the object's model. It moves with the object and
  goes when the object is no longer listed.
- A shown scene keeps a posted model that no object uses for 30 s, so an object that returns soon, or a preloaded
  model, finds it already read. Past 128 unused models the oldest are dropped, at most 16 a frame. A scene no viewport
  shows keeps every model, so preloaded models are ready when it shows.

### Reports

- `measure_surfaces` reports how much each shader table entry draws in the level a viewport shows.
- `describe_findings` reports what could not be drawn as asked.

### Weather

A scene reads its level's weather once; every viewer plays from that read. Weather plays per viewport:

- `play_weather`, `set_weather_control`, `seek_weather`;
- `play_weather_effect`;
- `play_ambient_effect`, near the driving camera and never indoors.

### Sound

One viewport is heard at a time, from its camera; every other scene plays on silent. The heard viewport is the one
`pin_listener` pins, else the one `set_listener` names, else the last to show a level.

- The source's `read_sounds` gives the level's static sounds and music tracks, and `open_sound` the `WorldSoundSink`
  the scene's sound frames go to. The sink is opened the first time a viewport shows the level, so a level kept
  loaded builds no acoustics. A source that opens none is not heard.
- `open_one_shot_sounds(viewport)` returns a `WorldOneShotSounds` for one-off host sounds in the viewport's scene, such
  as the player's footsteps. Open it once per level and play from the host's thread without the world. `play(cue)` takes
  a `WorldOneShotSound` (reference for the source's `read_sound`, kind, position, 2D flag, volume, speed and the
  settings that replace the recording's own), reads the sound on first use, and queues it to start on the scene's next
  sound frame. `stop_all()` ends those played before it, as when the host loads another state.
- `has_sound` tells whether a viewport's scene plays sound, `report_sound` reports it, and `command_music` steers its
  music.

## Each frame

As the renderer's `RenderWorld`, the world is called on the render thread before each frame:

1. **`advance_view`** moves each viewport's camera and weather and returns what its view draws. A frame for a viewport
   not attached does nothing.
2. **`advance_scenes`** moves every scene to the frame's time by its driving viewport and returns its updates
   (streamed sectors and models, poses, effects, progress). It takes in what the renderer reported about the last frame:
   sector and model failures, models whose textures settled, finished effects.

- The world allocates the handles of the items it posts with `xrf-renderer-core`'s `ProxyAllocator`, so the renderer
  inserts each at the handle the world already holds.
- When the renderer releases its GPU, `restart_scenes` streams every scene in again from the start.

## Contract and host

- The contract types (`World*` under `src/contract/`) cross IPC to the page. The `typescript-bindings` feature derives
  their Specta types for the generated mirrors.
- What the host provides (`src/host/`: the level source, its weather, ambients and sounds, the event and sound sinks,
  the view and object providers) stays in-process.

## Checks

Run `cargo test --locked -p xrf-world` from the repository root. `cargo bench -p xrf-world --bench spawn_model` times
packing a spawned object's model.
