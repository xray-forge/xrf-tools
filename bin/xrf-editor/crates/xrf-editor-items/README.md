# xrf-editor-items

Inventory items in XRF Editor: every item the configs of a folder declare, with its sort, model, addons and where its
icon comes from, and how the icon of one is drawn from its model: read, tried and saved into its configs. Reading items
is [`xrf-item`](../../../../crates/xrf-item/README.md), drawing them and planning the edit
[`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md); this crate answers the page.

## Layout

- `commands/`: listing the items of a set of roots, reading how one item's icon is drawn, saving it, and writing it as a
  config section to copy.
- `routes/`: `draw_icon`, the bulk route drawing one item's icon with the settings given, as a PNG.
- `request/`: `ItemRequest`, the item asked for and the roots declaring it, and what the route adds to it.
- `icon/`: `SavedIconRender`, the section and file a save wrote.
- `plugin` and `ipc`: `ItemsPlugin` and its command domain.

## In the application

`ItemsPlugin` answers the `items` domain. It holds nothing open and runs no jobs: an icon is drawn by the application's
renderer while the page waits, and the pictures items already have are textures of the same roots, which the page reads
as any other. A save is one transaction through the mounted roots, which refuses archived files.

## Checks

Run `cargo test -p xrf-editor-items` from the repository root.
