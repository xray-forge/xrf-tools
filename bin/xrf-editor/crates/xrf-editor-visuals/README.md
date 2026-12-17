# xrf-editor-visuals

Visuals in XRF Editor: OGF models opened with their motions, each its own session, browsed by directory
and shown in a viewport through `xrf-editor-render`. The format is `xrf-ogf`, and `xrf-visual` packs a model for the
renderer. An SDK `.object` opens as the model it compiles to through `xrf-object-visual`, which also describes how each
submesh of any model draws.

## Layout

One type to a file, grouped by what is opened:

- `model/`: the opened model.
  - `VisualModels`: the open models, each held by the tool that opened it.
  - `SelectedVisual` and `SelectedVisualDescription`: one opened model, ready for the renderer, and what the viewer
    shows of it, both made once at the open. The model itself and the scene it is drawn as are
    [`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md)'s `SceneModel` and `ModelScene`.
- `pose/`: `VisualPoses` and `PosedVisualMotion`, the motions viewers pose their models by, each baked for an open
  model and held as the viewer's own opening, since playback is view state, not part of the model.
- `browse/`: `VisualBrowses`, the roots each model browser lists, held apart from any model it opens.
- `icon/`: `VisualIcon`, the icon of the model a viewport shows, taken through that viewport.
- `commands/`: opening, restoring and closing a browse and a model; listing, opening, describing and closing a model's
  motions; showing a model in a viewport; measuring the model as it stands; saving its icon;
  and reading how configs draw an item's icon, or writing the section that draws it so.
- `routes/`: the icon as a PNG for the page.
- `request/`: what the page sends a command or a route that takes more than it spells out.
- `plugin` and `ipc`: `VisualsPlugin` and its command domain.

## In the application

`VisualsPlugin` manages `VisualModels`, `VisualPoses` and `VisualBrowses` and answers the `visuals` domain. It runs no
jobs: an icon takes a moment, and the page asks for the next as each edit rests.

## Checks

Run `cargo test -p xrf-editor-visuals` from the repository root.
