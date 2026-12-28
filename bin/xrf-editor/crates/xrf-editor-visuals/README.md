# xrf-editor-visuals

Models in XRF Editor: OGF visuals and SDK `.object` files, browsed by directory, opened with their motions and shown in
a viewport through `xrf-editor-render`. The format is `xray-ogf`, and `xrf-visual` packs a model for the renderer. An
`.object` opens as the model it compiles to through `xrf-object-visual`, which also describes how each submesh of any
model draws. The scene and its model are `ModelScene` and `SceneModel` of
[`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md).

`VisualsPlugin` answers the `visuals` domain and manages three kinds of sessions, each held by the tool that opened it:

- `VisualModels`: the open models. A model and its description are made once, at the open.
- `VisualPoses`: the motions that viewers pose their models by, baked per open model. Playback is view state, so a
  posed motion is not part of its model.
- `VisualBrowses`: the roots each model browser lists, independent of the opened models.

The icon of the model a viewport shows is drawn through that viewport. The `capture_icon` route returns it as a PNG, and
the save command writes the same picture to a file.

The domain runs no jobs: an icon takes a moment, and the page requests the next one after each edit settles.

## Checks

Run `cargo test -p xrf-editor-visuals` from the repository root.
