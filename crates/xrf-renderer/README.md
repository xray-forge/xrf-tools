# xrf-renderer

The native renderer: one GPU and one render thread drawing viewports into the application's windows.

Every viewer in the editor draws through it, under a transparent webview: the level viewer, the mesh viewers and the
texture view. The native game draws its levels through it too.

- It is built on wgpu and on [xrf-renderer-core](../xrf-renderer-core/README.md)'s frame graph.
- Its settings, reports, host traits and level content are defined in
  [xrf-renderer-contract](../xrf-renderer-contract/README.md). A crate that names only those depends on that crate.
- What moves and plays in a level comes from [xrf-world](../xrf-world/README.md).
- DLSS comes from [xrf-dlss](../xrf-dlss/README.md).

## What the host provides

The renderer takes what it draws in memory and never opens a file. It knows its host only through these types:

| Type                | What the host gives                                                                        |
| ------------------- | ------------------------------------------------------------------------------------------ |
| `RenderLevelSource` | An open level as a scene draws it: its sector count and its materials                      |
| `RenderAssetSource` | Texture bytes by reference, within a scope two sources share when they read the same files |
| `RenderWindowHost`  | A window to draw into: its surface target, if any, client size, and whether it is hidden   |
| `RenderEventSink`   | A receiver of one viewport's `RenderViewportEvent`s; in the editor, its page's channel     |
| `RenderWorld`       | What moves and plays, run on the render thread before each frame (`xrf-world`'s `World`)   |
| `DerivedDataCache`  | A store kept between runs: the driver's pipelines, terrain heights and rebuilt diffuses    |
| `LibraryLocator`    | Paths of the native libraries the application ships: DXC, the DLSS runtimes                |
| `LoadWorkers`       | The application's pool and load queue ([xrf-streaming](../xrf-streaming/README.md))        |

`RenderWindowHost` is an `unsafe trait`. One with no surface target is offscreen: the renderer draws it into an image of
its own and presents nothing. The surface target any other returns must name a live window (or a layer drawn in
one) until every viewport attached with it is detached and the render thread has handled that detach
(`RenderQueue::wait_handled` returns anything but a timeout). The renderer presents into it until then.

Level content (packed sectors, lights, spawns, grass, particles, weather) is read by the host through `xrf-world`'s
`WorldLevelSource`, which extends `RenderLevelSource`, and handed over each frame. The contract's README lists
[what a scene is made of](../xrf-renderer-contract/README.md#what-a-scene-is-made-of), type by type, and the importers
that fill those types from a game's files.

## The render thread

`RenderQueue::new(workers, libraries, world)` is the entry point. It is cheap and touches no GPU until a viewport is
attached.

- Every `RenderCommand` is a message to the render thread, the only thread touching the GPU. Clones reach the same
  thread.
- The first `Attach` or `Retain` starts the thread; it stops a few seconds after the last detach and `Release`. A tool
  that never draws never starts a GPU, and one whose viewports come and go retains it.
- With no thread running, any command other than an attach or a retain does nothing, but `Settings` are kept for the
  next thread.
- The GPU starts in two steps: the device, then its passes on a separate thread, which takes about three seconds.
  Meanwhile, windows whose viewport was sent a `UiOverlay` (a native host's interface, such as a loading view) draw
  that UI overlay alone and report frames as usual. Scenes, captures and windows without one wait for the passes.

Commands:

- `Attach` gives a viewport its id, window host and event sink. `Layout`, `Options`, `Overlays` and `Selection` steer
  it.
- `Pick`, `Describe*`, `Capture`, `Screenshot`, `CaptureMap` and `CaptureObject` answer on a channel.
  `Pick`, `Capture` and `Screenshot` answer after the viewport's next frame, and never for a viewport that is not drawn,
  so wait with a timeout.
- `wait_handled(wait)` waits until every earlier command is handled; `stop(wait)` detaches every viewport and waits
  until the GPU is released.
- `with_derived_data_cache` sets the `DerivedDataCache`. `with_device_sink` tells a sink the device drawn on each time
  it changes. It hears a lost device with its reason too.
- A scene stages its sectors and loads its textures through its level's workers (`RenderSceneFrame::workers`). These
  loads run at the level's priority, and a released level drops what it queued.
- Released scenes and textures stay in streaming pools sized from the GPU: of the scenes only the one shown last. They
  are evicted, the least recently used first, once a pool exceeds its size or the GPU runs short of memory.

### Backends

`RenderBackend` is D3D12 or Vulkan where the platform builds them, tried in that order when the requested one cannot
start, and Metal alone on Apple platforms (experimental: no CI job builds or tests it).

`XRF_RENDER_BACKEND` overrides the settings' choice. [ENVIRONMENT.md](../../ENVIRONMENT.md) lists it with wgpu's own
switches, which the renderer honours.

## A frame

```mermaid
flowchart TB
  hostNode["Host: commands, windows, level and asset sources"] --> threadNode["Render thread"]
  worldNode["xrf-world: what moves and plays"] --> threadNode
  threadNode --> sceneNode["LevelScene: statics, lights, grass, particles, weather"]
  sceneNode --> viewNode["SceneView, one a viewport"]
  subgraph viewFrame["A view's frame"]
    decideNode["decide: exposure, then resolve, into ViewFrame"] --> prepareNode["prepare: SceneFeatures, then ViewStages"]
    finishNode["finish: lights, particle quads, present"] --> recordNode["record: scene, shadows, lighting, post"]
  end
  viewNode --> decideNode
  prepareNode -- "LightAsks" --> settleNode["RenderScene::settle: every view's lights, once"]
  settleNode --> finishNode
  recordNode --> frameGraph["FrameGraph: compile, execute (xrf-renderer-core)"]
  frameGraph --> windowPass["Window pass: present, overlays"]
```

A scene (`RenderScene`) holds a level's content (`LevelScene`) with its lights' shadows, and is shared by every view of
it. Each viewport draws the scene through a view (`SceneView`), once per frame:

1. **Decide.** The view prepares its exposure and temporal resolve first, and stores what the resolve decided (the
   noise frame, whether DLSS reconstructs rays) in `ViewFrame`, which every other unit reads.
2. **Prepare.** Every unit sets up its frame from its settings, the scene, the weather and `ViewFrame`. The view reports
   the lights it sees (`LightAsks`).
3. **Settle.** Once every view of a scene has prepared, the scene settles all their asks at once: the shadow faces each
   view wants, the driving view's casters, and the joined particle step.
4. **Finish.** Each view writes its lights, fills its particle quads and readies its present from the settled scene.
5. **Record.** The view declares its passes into the frame graph in running order: scene into the G-buffer, shadows,
   lighting, then what is laid over the lit frame and the resolve. The resolve returns an `ImageChain`, the image later
   layers are drawn over.

The window pass then presents each view's image.

### How the code is organised

The renderer is three crates. An application uses this one alone.

| Crate                                                       | Holds                                                                   |
| ----------------------------------------------------------- | ----------------------------------------------------------------------- |
| [xrf-renderer-scene](../xrf-renderer-scene/README.md)       | The GPU device, and a level's content on it                             |
| [xrf-renderer-features](../xrf-renderer-features/README.md) | The techniques a view is drawn with, their shaders, and how to add one  |
| `xrf-renderer`                                              | The views of a scene, captures, windows and the render thread over them |

A module uses only itself and those below it, lowest first: `view`, `capture`, `viewport`, `window`, `thread`. A test in
`xrf-testing` holds the order.

## Features

| Feature | Effect                                                                                |
| ------- | ------------------------------------------------------------------------------------- |
| `dlss`  | Upscales with NVIDIA DLSS on Vulkan and D3D12, built against its SDK (`xrf-dlss/sdk`) |

## Checks

Run `cargo test --locked -p xrf-renderer`. The GPU tests start a device as those of `xrf-renderer-scene` do.
`cargo test --locked -p "xrf-renderer*"` runs those of every crate of the renderer.
