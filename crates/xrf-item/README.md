# xrf-item

What a S.T.A.L.K.E.R. inventory item's config section says of it to anyone showing it: what sort of item it is, the
model it lies in the world as, the addons it takes, and its icon. The native game lists its items through it, and the
editor and [xrf-sprite](../xrf-sprite/README.md) the items of a tree, so all of them sort and picture an item alike.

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

## An item's icon

An icon is sized in cells (`inv_grid_width`, `inv_grid_height`), which are units of layout and never pixels: a screen
draws a cell as large as it likes, and a picture has as many pixels a cell as it was made with. Its picture comes from
the first of these the item has:

1. **Its own file**: `inv_icon`, a texture named as the engine names one (`inv_icon = ui\my_mod\medkit`). One the tree
   lacks is still the item's, so a mistake shows as a missing picture rather than as another item's.
2. **A picture rendered from its model**: the texture `ui\item_icons\<section>`, where the tree holds it. Nothing
   declares it: adding the file gives the item the picture, and removing it gives back the sheet's.
3. **The sheet**: the cell `inv_grid_x`, `inv_grid_y` of `ui\ui_icon_equipment`, as every X-Ray engine reads it.
4. **Its model alone**: an item with none of these that names how to draw one (`inv_icon_render`), so an item can be
   added without touching the sheet.

`inv_icon_render` names the section an icon is drawn from a model by (`Item::icon_render`), which
[xrf-icon-renderer](../xrf-icon-renderer/README.md) reads. Whoever shows items chooses whether that stands in for the
sheet's picture; it never stands in for a file. `none` in its place keeps an item from being drawn from a model at all,
so it shows the picture it has; saying nothing, or nothing after the sign, leaves it drawn as its category is
(`ItemIconRender`). A section inherits its parent's `inv_icon` like any key, so a child
drawn from its model clears it with an empty one.

`$inventory_icon = false` leaves a section without an icon, as it does for the packing tools.

The sheet has 50 pixels a cell unless `icon_cell_size` of the `[inventory]` section says otherwise
(`ItemIconSheet::read`). X-Ray engines always read 50, so a sheet of another size is for the native game alone.

## Items of a tree

`ItemList::read(&search, root, dialect)` resolves `system.ltx` of a tree and answers every item it declares, with the
sheet those without a picture of their own lie on. A caller that reads more of the configs than the items takes them
from `ItemList::read_configs` and the items from `ItemList::of_configs`.

## Sorts of items

`ItemCategory` is read from the section's `kind`, then its `weapon_class`, then its `class`. A quest item is `Quest`
whatever else it is.

## Checks

Run `cargo test --locked -p xrf-item`.
