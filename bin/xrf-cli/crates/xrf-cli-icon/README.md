# xrf-cli-icon

The `icon` commands of `xrf-cli`, which draw inventory icons from item models. All three need a GPU but no display.

| Command        | Writes                                                                                              |
| -------------- | --------------------------------------------------------------------------------------------------- |
| `render`       | One model to one file: a BC7 `.dds` or a `.png`, by extension, with the view and look from flags    |
| `render-items` | One `<section>.dds` (or `.png` with `--format png`) per item a tree's configs declare               |
| `render-sheet` | One inventory sheet (`.dds` or `.png`), each slot drawn from its item's model over the tree's sheet |

`render-items` draws each category from its own angle and every weapon without addons. The native game and the editor
read rendered icons from `textures\ui\item_icons` of a tree. `render-sheet` writes the sheet every X-Ray engine reads.
`--force` replaces existing output; `--strict` writes nothing when an item cannot be drawn, instead of skipping it.

An icon's settings come from three sources, each overriding the next:

1. The flags given.
2. The section an item's configs name, when `--use-config` is set.
3. The item's category.

A flag left out never counts, whatever default its help shows.

Drawing belongs to `xrf-icon-renderer`, items to `xrf-item` and the sheet to `xrf-sprite`. This crate owns the
arguments, the written files and the reports.

## Layout

- `icon_group.rs`: `IconGroup`, the domain as the binary registers it.
- `icon_rendering.rs`: the renderer a command draws with.
- `arguments/`: the flags that decide a picture, item selection, and the tree whose items a command draws.
- One directory per command (`render/`, `render_items/`, `render_sheet/`), each holding `command.rs` and its result,
  `report.rs`.

## Checks

Run `cargo test -p xrf-cli-icon` from the repository root.
