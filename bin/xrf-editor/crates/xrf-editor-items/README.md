# xrf-editor-items

Backs the inventory items page of XRF Editor. It lists every item a folder's configs declare, with its category, model,
addons and icon source, and draws one item's icon from its model with the settings being tried.

[`xrf-item`](../../../../crates/xrf-item/README.md) reads the items and
[`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md) draws them; this crate answers the page. Saving
render settings, together with the sheet the items lie on, belongs to
[`xrf-editor-sprite-equipment`](../xrf-editor-sprite-equipment/README.md).

## Layout

- `commands/`: list the items of a set of roots, read how one item's icon is drawn, and format a render as a config
  section to copy.
- `routes/`: `draw_icon`, the bulk route that draws one item's icon with the given settings, ignoring its configs, and
  returns a PNG with coverage in alpha.
- `request/`: `ItemRequest`, the item and the roots declaring it, and what the route adds to it.
- `plugin` and `ipc`: `ItemsPlugin` and its command domain.

## In the application

`ItemsPlugin` answers the `items` domain. It keeps nothing open and runs no jobs. Commands read the configs from disk
on each call. The application's renderer draws an icon while the page waits. Existing item pictures are textures of the
same roots, which the page reads like any other texture.

## Checks

Run `cargo test -p xrf-editor-items` from the repository root.
