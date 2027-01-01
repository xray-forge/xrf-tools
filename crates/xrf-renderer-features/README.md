# xrf-renderer-features

The renderer's techniques, with their passes and shaders. [xrf-renderer](../xrf-renderer/README.md) draws its views with
them. They know the scene ([xrf-renderer-scene](../xrf-renderer-scene/README.md)) and no window, thread or viewport.

It is a part of the renderer, not a library of its own: an application uses `xrf-renderer`, and what this crate lists
changes with it.

## How it is organised

A module uses only itself and those below it, lowest first: `asset`, `shader`, `pass`, `feature`. A test in
`xrf-testing` holds the order.

A view's units are grouped by how much of the frame they draw in:

- Units that record in several phases, or are read by every phase, are view-level (`SceneFeatures`).
- Units drawing in one part of the frame belong to that part's stage, private from the other stages.

Their passes are built once for every view, held by `FeaturePasses` and grouped the same way; each holds its pipelines
in a `PipelineSet`.

| Location               | Holds                                                                                           |
| ---------------------- | ----------------------------------------------------------------------------------------------- |
| `src/feature/<group>/` | One group of passes: `scene`, `lighting`, `tracing`, `weather`, `effects`, `image`              |
| `<group>_passes.rs`    | The group's passes                                                                              |
| `<group>_stage.rs`     | The group's stage, where it has one                                                             |
| `<group>/<feature>/`   | One feature (such as `image/bloom/`): unit, passes, parameters, uniforms, the types it produces |
| `src/feature/page/`    | What is drawn around and over a view: the backdrop, the grid, helpers, overlays and picking     |
| `src/feature/view/`    | What a unit answers (`ViewFeature`) and is handed (`ViewPrepare`, `ViewFrame`, `LevelPasses`)   |
| `src/pass/`            | What passes are built from                                                                      |

## Where a feature plugs in

**An effect drawn in one part of the frame**, such as a post effect after the resolve:

1. Add its directory under its group (`feature/image/<name>/`: unit, pass, parameters, uniform) and its shader under
   `shaders/`.
2. Add the pass to the group's passes: a field, a build line and a refresh line, plus its parameters and uniform in
   `declare_shaders`.
3. Add the unit to the stage: a field, a `prepare` line, a record line (after the resolve, in
   `ImageStage::add_over_resolved`), and a `view_units!` entry.
4. A pass after the resolve that deliberately reads a drawn target tags the read (`JitterGuard::READS_*`), with the
   reason beside the tag.
5. Put the setting in `xrf-renderer-contract`, and an applied readout in the stage's `describe`.

**A feature recording in several phases:** a unit in `SceneFeatures`, called from the view's aspects
(`view/scene_view/` of `xrf-renderer`) in frame order.

**New level data:** the host reads it through `xrf-world`'s `WorldLevelSource` and hands it over as a
`RenderSceneUpdate`, which `LevelScene` applies.

- A store a unit draws (statics, grass, lights) is read from the scene by that unit.
- A value any unit may read while readying a view (the clock, the gust, the wetness, what the view sees, placed
  volumes) joins `LevelPrepare` (`scene/level/level_prepare.rs`), which the view takes from the scene once per frame
  and passes to its units and stages.

**A new drawable kind** beside the static scene (such as grass, `feature/scene/grass/`): add a variant to each
enum that the all-kinds consumers dispatch through (`feature/scene/drawable/`).

- The scene group draws it into the G-buffer in phases: `DrawableKindSource` readies it before the static scene draws;
  `DrawableKindReadied` culls it against that depth, prepares its casters, and draws it before or after the reflections
  keep their depth.
- The sun's cascades and the lights' shadows take its casters as values (`DynamicCasters`, `LightCasters`), drawn
  through `DrawableKindRef`. The view's ray-tracing top level takes its instances (`DrawableTraceInstance`). None of
  these know the kind.
- A kind that ray hits read has its own bindings in `TraceParameters` and the trace shaders.

**Another output**, such as HDR: the window's format (`window/render_window.rs` of `xrf-renderer`) and the present
(`feature/image/present/`), whose pipelines are kept one set per format (`PipelineMap`).

## Shaders

The renderer's WGSL lives in `shaders/`, that of the host's drawing over a viewport included, whose pass is in
`xrf-renderer` (`viewport/ui_overlay/`).

- A module is named by its path under `shaders/`, without the extension; `#import` inlines another.
- An import needing a feature the device lacks is composed as its fallback (the scene trace without ray queries).
- `build.rs` embeds every file under `shaders/`, so adding a module is adding its file. A debug build also reads them
  from the checkout and watches them, so an edit shows on the next reload.
- Every file under `assets/` (SMAA's lookups, the water and rain maps) is embedded the same way and read by its path
  there (`RenderAssets`). The build fails on a Git LFS pointer, so pull LFS files first.
- `EmbeddedShaders` lists the embedded modules and writes them out as files (`export`). An application overrides
  modules with `RenderCommand::ShaderOverrides`; the queue keeps the overrides for threads it starts later.
- An override the same as its embedded module counts as no override. A module composing an override compiles with
  every runtime check, since only the embedded modules are trusted without bounds checks. If its overrides fail to
  compile, or the pipeline refuses their bindings, it draws from its embedded source and logs a warning naming them.

`shaders/generated/` is written from Rust:

- the structs shaders share with Rust (`ShaderStruct`);
- each module's bindings, gathered from the parameters of every pass drawing with it (`PassParameters`).

Each group of passes declares the structs and modules its passes use (`declare_shaders`). The test
`keeps_every_generated_module_as_its_snapshot` fails on a stale file and writes nothing; rerun it with
`XRF_TEST_UPDATE_SNAPSHOTS=1` to rewrite the file, then review and commit it.

## Third-party work

The shaders adapt third-party work, AMD FSR among it; [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md) holds their
credits.

## Checks

Run `cargo test --locked -p xrf-renderer-features`. The GPU tests start a device as those of `xrf-renderer-scene` do.
