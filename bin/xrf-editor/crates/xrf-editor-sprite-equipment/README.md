# xrf-editor-sprite-equipment

Equipment sprite sheets in XRF Editor: the inventory icon sheet, such as `ui\ui_icon_equipment`, with the configuration
that names its items. The plugin previews a sheet, moves and edits its items, composes it again from their models and
packs one from loose icons.

[`xrf-sprite`](../../../../crates/xrf-sprite/README.md) reads and lays out the sheets, and
[`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md) draws items from their models.

## Behaviour

- A sheet opens from a loose `.dds` file or by its engine reference in the roots. A reload reads it into a new handle,
  which replaces the old one once it succeeds.
- Composing draws every item of the roots' inventory sheet into a draft and writes nothing. An item with its own picture
  keeps it. A sheet opened as a loose file has no items to compose.
- A redraw makes a new draft from an earlier one and leaves that one unchanged. Slots composed before with the same
  inputs, such as an undone edit, come from the content store. Drafts showing the same image hold and serve it once.
- A picture on the clipboard can be pasted over an item, fitted whole and centred in its slot. Pictures of a sheet, a
  draft or a paste can be copied.
- A save writes item renders and places to the configs, and the sheet when its pictures or slots changed, in one commit.
  It is refused when a file is archived or changed on disk, and for configs read with the DLTX dialect.
- Saving as another file, a `.dds` or a `.png`, leaves the open sheet and the configs unchanged. The target must not be
  a file the roots read as the open sheet.

## In the application

`SpriteEquipmentPlugin` serves the `sprite-equipment` domain. It manages `EquipmentSpriteDocuments`,
`EquipmentSheetDrafts` and `EquipmentPastedPictures`, each entry owned by the tool that opened it.

- Bulk routes, all PNG: `read_preview` for an open sheet, `read_draft_image` for one image of a draft and
  `read_pasted_picture` for a pasted picture.
- Jobs: `sprite-equipment.pack`, and `sprite-equipment.compose`, which draws with the application's renderer.

## Checks

Run `cargo test -p xrf-editor-sprite-equipment` from the repository root.
