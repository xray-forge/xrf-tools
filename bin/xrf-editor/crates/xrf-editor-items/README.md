# xrf-editor-items

Inventory items in XRF Editor: every item the configs of a folder declare, with its sort, model, addons and where its
icon comes from. Reading an item is [`xrf-item`](../../../../crates/xrf-item/README.md); this crate resolves the configs
and answers the page.

## Layout

- `item/`: `ItemList`, the items of one tree and the sheet those without a picture of their own lie on.
- `commands/`: listing the items of a set of roots.
- `plugin` and `ipc`: `ItemsPlugin` and its command domain.

## In the application

`ItemsPlugin` answers the `items` domain. It holds nothing open and runs no jobs: the pictures themselves are textures
of the same roots, which the page reads as any other.

## Checks

Run `cargo test -p xrf-editor-items` from the repository root.
