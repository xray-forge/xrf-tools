# xrf-editor-sprite-equipment

Equipment sprite sheets in XRF Editor: the inventory icon sheet (such as `ui\ui_icon_equipment`)
opened as a session with the configuration naming what sits on it, previewed and reloaded, packed back into a texture
as a job, and made anew from its items' models as a draft that is written only when asked.

## Layout

One type to a file, grouped by concern:

- `sprite/`: the opened sheet.
  - `EquipmentSpriteDocuments`: the open sheets, each held by the tool that opened it; a reload is a handle of its own
    that replaces the reloaded one once it commits.
  - `EquipmentSpriteOpen`: everything one opening of a sheet was asked to read.
  - `EquipmentSheetSource` and `EquipmentSheetLocation`: where a sheet is read from (a loose `.dds` file or the sheet
    its engine reference names in the roots), and where it was found and whether it is writable.
  - `EquipmentSpriteDocument` and `EquipmentSpriteMetadata`: one opened sheet with the picture it is drawn from, and
    what the editor is told about it.
- `draft/`: a sheet made anew from the items of an open one, and held apart from it.
  - `EquipmentSheetDraft` and `EquipmentSheetDraftMetadata`: the sheet and its slots; `compose` draws it, `redraw` draws
    one item of it again and `save` writes it.
  - `EquipmentDraftEntry`, `EquipmentDraftImage` and `EquipmentDraftImages`: one slot of it, an image served by an id
    of its own, and all of them, of which a redraw changes only what it drew.
  - `EquipmentSheetDrafting`: how making one ended, with the draft unless it was stopped.
  - `EquipmentSheetDrafts`: the drafts held, each by the tool that made it.
- `request/`: the requests of the commands and the route, one to a file.
- `commands/`: opening, restoring, reloading and closing a sheet, and packing every declared inventory icon into one
  sheet, and making, redrawing, saving and closing a draft.
- `routes/`: `read_preview` and `read_draft_image`, the bulk routes serving an open sheet and one image of a draft as
  PNG.
- `plugin` and `ipc`: `SpriteEquipmentPlugin` and its command domain.
- `tests`: the crate's tests.

## In the application

`SpriteEquipmentPlugin` manages `EquipmentSpriteDocuments` and `EquipmentSheetDrafts`. The `sprite-equipment` domain
serves the bulk routes `read_preview` and `read_draft_image` and runs the jobs `sprite-equipment.pack` and
`sprite-equipment.compose`, which draws with the application's renderer.

## Checks

Run `cargo test -p xrf-editor-sprite-equipment` from the repository root.
