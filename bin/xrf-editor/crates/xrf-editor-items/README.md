# xrf-editor-items

Inventory items in XRF Editor. The plugin lists every item the configs of a folder declare, with its category, model,
addons and icon source, and draws an item's icon from its model with trial settings.

[`xrf-item`](../../../../crates/xrf-item/README.md) reads the items and
[`xrf-icon-renderer`](../../../../crates/xrf-icon-renderer/README.md) draws them.
[`xrf-editor-sprite-equipment`](../xrf-editor-sprite-equipment/README.md) saves render settings, together with the sheet
the items lie on.

## Behaviour

- Commands list the items of a set of roots, read the render settings of one item's icon, and format settings as a
  config section to copy. They read the configs from disk on each call.
- The bulk route `draw_icon` draws one item's icon with the given settings, ignoring its configs, and returns a PNG with
  coverage in alpha. The application's renderer draws it while the page waits.
- Existing item pictures are textures of the same roots, which the page reads like any other texture.

## In the application

`ItemsPlugin` serves the `items` domain. It keeps nothing open and runs no jobs.

## Checks

Run `cargo test -p xrf-editor-items` from the repository root.
