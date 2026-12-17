# xrf-sprite

X-Ray UI sprite sheets: the inventory icon sheet the equipment sections lay out, and the sheets an XML texture
description lays out. It packs icons into a sheet, cuts a sheet back into icons, and checks a layout.

It sits above [xrf-texture](../xrf-texture/README.md), which reads, fits and writes the images, and below the CLI's
`sprite` commands and the editor's sprite editor.

## Choose an operation

- `EquipmentSpritePacker::pack_sprites` and `EquipmentSpriteUnpacker::unpack_sprites` pack and unpack the inventory icon
  sheet.
- `EquipmentSheetComposer::compose` makes an inventory sheet of a tree from the picture each of its items is shown by,
  models drawn by whoever calls it; `recompose` draws some of its slots again.
- `ItemIconPictures::read` reads the picture a tree holds of an item, a file or its cells of the sheet.
- `EquipmentGridVerifier::find_overlaps` finds overlapping inventory rectangles in resolved LTX.
- `EquipmentSprite::new_list_from_ltx` lists every section on the sheet, for showing it rather than writing it. What
  item a section is, and where its picture comes from when not the sheet, is [xrf-item](../xrf-item/README.md)'s.
- `DescriptionSpritePacker::pack_xml_descriptions` and `DescriptionSpriteUnpacker::unpack_xml_descriptions` pack and
  unpack the sheets an XML description lays out, both from a `DescriptionSpriteOptions`.

How they behave alike:

- Each pack and unpack takes an options value carrying its inputs, output paths and policy.
- Each pack and unpack prints nothing. It answers counts and hands each `SpriteNotice` (what it skipped or noticed) to
  its options' `listener`, in the order met. `SpriteRunPrinter::new_listener` prints the notices and its `print_*`
  functions the counts, as the CLI does.
- Resolve game configs with the intended LTX dialect before passing them to the equipment operations.

## Inventory sprites

The inventory sheet is a grid of square cells, 50 pixels a side unless the config's `[inventory]` section gives another
`icon_cell_size` ([xrf-item](../xrf-item/README.md)). A section is on it when it declares whole `inv_grid_x`, `inv_grid_y`,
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

**Composing** gives each slot of a sheet the picture of one of its items: the item's own
file, else the one rendered from its model, else what the caller draws of that model. This crate draws no models, so it
asks the caller which model an item has and for its picture (`xrf-cli-icon` gives it
[xrf-icon-renderer](../xrf-icon-renderer/README.md)). Every picture is fitted to the density asked, whatever it was made
at.

- `EquipmentSheetSlot::choose` settles a slot several items share, as configs put unlike ones together: it shows the
  model more than half of them have, by one of their commonest category. Where none is so common, the slot keeps what
  it showed.
- A slot whose picture cannot be had keeps what it showed too, as does all that no item claims.
- `EquipmentSheet` holds an image for each slot (`entries`) and what no slot covers (`ground`), sharing both between
  clones, so `compose_entries` and `replace` change one slot without the rest. `flatten` makes them one image and
  `encode` a file.
- Each entry says whose picture it shows and where that came from, or why it was kept (`SheetSlotContent`).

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
