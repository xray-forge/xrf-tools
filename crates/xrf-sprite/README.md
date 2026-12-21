# xrf-sprite

X-Ray UI sprite sheets: the inventory icon sheet the equipment sections lay out, and the sheets an XML texture
description lays out. It packs icons into a sheet, cuts a sheet back into icons, and checks a layout.

It sits above [xrf-texture](../xrf-texture/README.md), which reads, fits and writes the images, and below the CLI's
`sprite` commands and the editor's sprite editor.

## Choose an operation

- `EquipmentSpritePacker::pack_sprites` and `EquipmentSpriteUnpacker::unpack_sprites` pack and unpack the inventory icon
  sheet.
- `EquipmentSheetComposer::compose` builds a tree's inventory sheet from each item's picture, with models drawn by the
  caller; `recompose` redraws some of its slots.
- `ItemIconPictures::read` reads the picture a tree holds for an item: a file, or its cells on the sheet.
- `EquipmentGridVerifier::find_overlaps` finds overlapping inventory rectangles in resolved LTX.
- `EquipmentSprite::new_list_from_ltx` lists every section on the sheet, for showing it rather than writing it.
  [xrf-item](../xrf-item/README.md) decides what item a section is and where its picture comes from when not the sheet.
- `DescriptionSpritePacker::pack_xml_descriptions` and `DescriptionSpriteUnpacker::unpack_xml_descriptions` pack and
  unpack the sheets an XML description lays out, both from a `DescriptionSpriteOptions`.

How they behave alike:

- Each pack and unpack takes an options value carrying its inputs, output paths and policy.
- Each pack and unpack prints nothing. It answers counts and hands each `SpriteNotice` (what it skipped or noticed) to
  its options' `listener`, in the order met. `SpriteRunPrinter::new_listener` prints the notices and its `print_*`
  functions the counts, as the CLI does.
- Resolve game configs with the intended LTX dialect before passing them to the equipment operations.

## Inventory sprites

The inventory sheet is a grid of square cells, 50 pixels a side unless `icon_cell_size` in the `[inventory]` section
sets another ([xrf-item](../xrf-item/README.md)). A section is on it when it declares whole `inv_grid_x`, `inv_grid_y`,
`inv_grid_width` and `inv_grid_height` values, with extents of at least one cell. Packing, unpacking and the overlap
check take only the sections that also resolve `$inventory_icon = true`: variants inherit the grid fields from the
sections that own the art. `EquipmentSprite::claim` says which a section is.

Check the layout before packing:

```rust
use xrf_ltx::Ltx;
use xrf_sprite::EquipmentGridVerifier;

fn main() -> xrf_error::XrfResult {
  let config = Ltx::read_from_str(
    "[wpn_long]\n\
     $inventory_icon = true\n\
     inv_grid_x = 15\n\
     inv_grid_y = 5\n\
     inv_grid_width = 4\n\
     inv_grid_height = 1\n\
     [wpn_short]\n\
     $inventory_icon = true\n\
     inv_grid_x = 16\n\
     inv_grid_y = 5\n\
     inv_grid_width = 2\n\
     inv_grid_height = 1\n",
  )?;
  let overlaps = EquipmentGridVerifier::find_overlaps(&config);

  assert_eq!(overlaps.len(), 1);
  assert_eq!((overlaps[0].first.as_str(), overlaps[0].second.as_str()), ("wpn_long", "wpn_short"));
  assert_eq!((overlaps[0].cell, overlaps[0].overlapping_cells), ((16, 5), 2));

  Ok(())
}
```

- Identical rectangles are not reported; variants share a slot by design.
- It checks rectangles, not whether the pixels show the right item.

**Packing** reads each icon as `<section>.png` or `<section>.dds` from the source directory (or from
`$inventory_icon_path`), fits it into its rectangle, and writes the whole sheet once at the end, so a cancelled run
replaces nothing.

- An unreadable icon is skipped with a notice, or fails the run when `is_strict` is set. A run that reads none fails
  either way, so it never writes a blank sheet over the one there.
- A slot claimed by two sections with different art gets a notice; the last packed wins.
- A sheet written over one of another size or mip chain gets a notice.

**Unpacking** writes one `<section>.dds` per declared icon and skips an icon outside the sheet. It ignores
`$inventory_icon_path`.

**Composing** gives each sheet slot the picture of one of its items. The picture is the item's own file, else the file
rendered from its model, else what the caller draws from that model. This crate draws no models, so it asks the caller
for an item's model and its picture; `xrf-cli-icon` passes [xrf-icon-renderer](../xrf-icon-renderer/README.md). Every
picture is scaled to the requested density, whatever density it was made at.

- `EquipmentSheetSlot::choose` settles a slot that several items share, since configs group unlike items. An item a
  person picked wins. Otherwise it shows the model more than half of them use, through an item of their most common
  category, which decides how the model is turned. When no model is that common, the slot keeps its current picture.
- A slot whose picture cannot be produced keeps its current picture, and so does any area no item claims.
- `EquipmentSheet` holds an image per slot (`entries`) and the area no slot covers (`ground`), both shared between
  clones. `compose_entries` and `replace` change one slot without copying the rest. `flatten` merges them into one
  image and `encode` writes a file.
- Each entry records whose picture it shows and its source, or why the old picture was kept (`SheetSlotContent`).

## XML description sheets

A description is an XML file, or a directory of them read by name. Its `<file>` nodes name sheets and their `<texture>`
nodes place sprites in pixels. Sheet names compare without case and with either separator, so one sheet described in
several files is packed once, from all of them.

- With `is_strict` a run fails where it would otherwise skip with a notice: an unreadable sheet or sprite, or a sprite
  outside its sheet.
- A `<texture>` node that places its sprite by something other than whole pixels is passed over with a notice.
- A sheet none of whose sprites can be read is passed over, so packing never writes it blank.
- Sheets are worked on in parallel. Their notices come out in selection order once every sheet is done, and a failure
  is the first in that order, however many workers the run has.

A sheet may be at most 32,768 pixels a side, in either family.

## Output names

Description packing and unpacking and equipment unpacking name files after content (sprite IDs, section names). They
check every name before the first write, and write below their output through their options' `link_policy`, so a
refused name leaves no partial output. A description run and an equipment unpack put their files in place together, once
every one is written, so a run that fails before then changes none.

## Errors

These are errors: mismatched sprite sizes, refused names, a sheet too large, and read or write failures. Check results
too: skipped counts and cancelled outcomes describe runs that returned `Ok`.

The optional `typescript-bindings` feature derives frontend type metadata.

## Checks

Run `cargo test --locked -p xrf-sprite` from the repository root. `cargo bench -p xrf-sprite` times reading a config's
slots and checking them for overlaps.

Sources: the [public operations](src/lib.rs), their options in [description](src/description) and
[equipment](src/equipment), the [canvas](src/sheet) both lay sprites out on, and the notices and printer in
[report](src/report).
