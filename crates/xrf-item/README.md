# xrf-item

Reads what an inventory item's config section says to anything that shows it: its category, world model, weapon addons,
icon cells and icon picture. The native game, the editor and [xrf-sprite](../xrf-sprite/README.md) all read items
through it, so they sort and picture an item the same way.

```rust
use xrf_math::Rect;
use xrf_item::{Item, ItemCategory, ItemIconSource};
use xrf_ltx::Ltx;

let ltx: Ltx = Ltx::read_from_str(
  "[wpn_ak74]\nclass = WP_AK74\nvisual = weapons\\ak74\n\
   inv_grid_x = 25\ninv_grid_y = 4\ninv_grid_width = 5\ninv_grid_height = 2\n",
)
.unwrap();

let item: Item = Item::read(&ltx, "wpn_ak74", &|_| false).unwrap();

assert_eq!(item.category, ItemCategory::Rifles);
assert_eq!((item.icon.cells.columns, item.icon.cells.rows), (5, 2));
assert_eq!(item.icon.source, ItemIconSource::Sheet { cells: Rect::new(25, 4, 5, 2) });

let rendered: Item = Item::read(&ltx, "wpn_ak74", &|path| path.as_str().ends_with("item_icons\\wpn_ak74.dds")).unwrap();

assert!(matches!(rendered.icon.source, ItemIconSource::Rendered { .. }));
```

## Icons

An icon's size is in cells (`inv_grid_width`, `inv_grid_height`). A cell is a layout unit, not a pixel count: a screen
draws it at any size, and a picture has whatever pixels per cell it was made with.

The picture comes from the first source the item has (`ItemIconSource`):

1. **Own file**: `inv_icon` names a texture as the engine does (`inv_icon = ui\my_mod\medkit`). The file is not looked
   up, so a missing one shows as a missing picture, never as another item's.
2. **Rendered file**: `ui\item_icons\<section>`, when the tree holds it. No key declares it: adding the file gives the
   item that picture, and removing it restores the sheet's.
3. **Sheet**: the cell at `inv_grid_x`, `inv_grid_y` on `ui\ui_icon_equipment`, as every X-Ray engine reads it.
4. **Model**: an item with none of the above that sets `inv_icon_render` is drawn from its model. An item can then be
   added without touching the sheet.

`inv_icon_render` (`ItemIconRender`) names the section that says how to draw the item from its model.
[xrf-icon-renderer](../xrf-icon-renderer/README.md) reads that section. The caller decides whether a model render
replaces the sheet picture; it never replaces an own file.

| `inv_icon_render` value | Meaning                                               |
| ----------------------- | ----------------------------------------------------- |
| absent or empty         | Drawn as its category is (`inv_icon_render_defaults`) |
| `none`                  | Never drawn from a model; keeps the picture it has    |
| a section name          | Drawn as that section says, stored in lower case      |

A section inherits its parent's `inv_icon` like any key, so a child drawn from its model clears it with an empty value.
`$inventory_icon = false` leaves a section without an icon, as it does for the packing tools.

The sheet has 50 pixels per cell unless `[inventory]` sets `icon_cell_size` (`ItemIconSheet::read`). X-Ray engines
always read 50, so a sheet with another cell size works only in the native game. Reading fails when the cell size is not
a whole number of pixels.

A game keeping its items in data of its own finds the same picture through `ItemIconSource::find`, given what that data
says as an `ItemIconDeclaration`.

## Items of a tree

`ItemList::read(&search, root, dialect)` resolves a tree's `system.ltx` and returns every item with an icon, in
declaration order, with the sheet texture and its cell size. A caller that reads more of the configs takes them from
`ItemList::read_configs` and the items from `ItemList::of_configs`. `of_configs` fails on an
`[inv_icon_render_defaults]` key that names no category.

`ItemPlaceEdit` writes new sheet places (`inv_grid_x`, `inv_grid_y`) through an `LtxTreeEditor`, opened over configs
read with field origins (`ItemList::explain_configs`). A line shared through a parent is edited in place when every
section it places moves together; otherwise each moved item gets its own line, and sections that stay keep their place.
It fails when an item has no sheet place, moves twice or to cells of another size, or its configs changed since they
were read.

## Categories

`ItemCategory` comes from `quest_item = true` first, then the section's `kind`, `weapon_class` and `class`, in that
order. A section none of these place is `Other`.

## Checks

Run `cargo test --locked -p xrf-item`. `cargo bench -p xrf-item` times listing a tree's items, with the real configs
where `XRF_BENCH_CORPUS` names a gamedata directory, and moving items on the sheet.
