# xrf-cli-icon

The `icon` commands of `xrf-cli`, drawing inventory icons from the models items lie in the world as. `render` draws one
model into one file, turned and lit by its flags. `render-items` draws every item a tree's configs declare into
`<section>.dds`, each kind of item from its own side and every weapon bare of addons: the files a tree holds under
`textures\ui\item_icons`, where the native game and the editor look for an item's rendered icon. `render-sheet` writes
one inventory sheet, as every X-Ray engine reads: each slot drawn from its item's model, over the sheet the tree holds.
Drawing is `xrf-icon-renderer`'s work, items are `xrf-item`'s and the sheet `xrf-sprite`'s; this crate owns the
arguments, what is written and the reports.

What decides an icon comes from three places, each over the next: the flags given, the section an item's configs name
where `--use-config` asks for them, and the item's category. A flag left out never counts, whatever default its help
shows.

All need a GPU and no display.

## Layout

- `icon_group.rs`: `IconGroup`, the domain as the binary registers it.
- `icon_rendering.rs`: the renderer a command draws with.
- `item_tree.rs`: the tree a command draws the items of.
- `arguments/`: the flags that decide a picture.
- One directory per command (`render/`, `render_items/`, `render_sheet/`), each holding `command.rs` and its result,
  `report.rs`.

## Checks

Run `cargo test -p xrf-cli-icon` from the repository root.
