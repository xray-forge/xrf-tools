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

`render` takes a `.glb`, a `.gltf` or an `.ogf`, and draws that file alone: a glTF file has its own materials, not those
that a definition puts in their place. Textures of either are looked up in the game data that holds the
model, then in `--gamedata`, then in the installation around it.

An icon's settings come from three sources, each overriding the next:

1. The given flags.
2. The section an item's configs name, when `--use-config` is set.
3. The item's category.

A flag left out never counts, even when its help shows a default.

`xrf-icon-renderer` draws the icons through a renderer with no window (`xrf-renderer-offscreen`), `xrf-item` reads the
items, and `xrf-sprite` builds the sheet. This crate owns the arguments, the written files and the reports.

## Checks

Run `cargo test -p xrf-cli-icon` from the repository root.
