# Edit icon sheets

The game keeps many small pictures in one texture, a sheet. The [`sprite`](/cli/sprite/) commands cut a sheet into
single files that you can edit, and put them together again.

There are two kinds. The places of [inventory icons](#inventory-icons) are in the configs of the items. The places of
[other pictures of the interface](#other-pictures-of-the-interface) are in XML files.

## Inventory icons

```powershell
xrf-cli sprite unpack-equipment ./gamedata/textures/ui/ui_icon_equipment.dds `
  --system-ltx ./gamedata/configs/system.ltx --dest ./icons
```

Each icon is written to a file named after the section of its item, such as `wpn_ak74.dds`. If one is there already, the
command stops, so your changes are safe; [`--force`](/cli/sprite/unpack-equipment#force) replaces them. After your
changes, put the icons together:

```powershell
xrf-cli sprite pack-equipment ./icons --system-ltx ./gamedata/configs/system.ltx `
  --dest ./gamedata/textures/ui/ui_icon_equipment.dds --strict --force
```

- You can save an icon as `.png`. If there is a `.png` and a `.dds` of the same name, the `.png` is used.
- An icon of another size is scaled to fit its place, without changing its proportions.
- With `--strict`, nothing is written if an icon is missing. Without it, the place of a missing icon stays as it was.
- If a warning says that two items claim a slot with different icons, they share one place. Change the icons of both.

If there is a sheet at `--dest`, the command stops without `--force`. With it, the icons are drawn over the sheet and
everything else on it stays. So you can [mark](#mark-the-items) only the items that you want to change. Keep a copy of
the sheet, as the old icons are replaced.

If there is no sheet at `--dest`, the new one has only the marked items. A warning then says how many places are empty.
After you move many icons, start with a new sheet like this, so that no old pictures are left at their former places.

### Mark the items

The commands include only sections that have `$inventory_icon = true` and all four fields of the place:

```ini
[wpn_ak74]
$inventory_icon = true
inv_grid_x = 0
inv_grid_y = 10
inv_grid_width = 5
inv_grid_height = 2
```

The numbers are cells of 50 by 50 pixels. The configs of the original games do not have the mark, so without changes the
commands find no icons in them. Sections that inherit from a marked one are marked too. The mark does not affect the
game.

### Check for overlaps

Before you move or enlarge an icon, check that its new place is free:

```powershell
xrf-cli sprite verify-equipment ./gamedata/configs/system.ltx
```

It exits with code 3 if two marked icons share a part of their places. Several items with exactly the same place are
allowed, as variants of a weapon often have.

## Other pictures of the interface

An XML file in `configs/ui/textures_descr` names the sheets and the pictures on them:

```powershell
xrf-cli sprite unpack-description ./gamedata/configs/ui/textures_descr/ui_actor_upgrades.xml `
  --base ./gamedata/textures --dest ./pictures
```

```txt
Unpacked 505 sprite(s) from 6 sheet(s) in 280 ms
```

After your changes:

```powershell
xrf-cli sprite pack-description ./gamedata/configs/ui/textures_descr/ui_actor_upgrades.xml `
  --base ./pictures --dest ./gamedata/textures --strict --force
```

- Here a picture must be a `.dds` file with exactly the size of its place. To scale one,
  [crop it to fit](/cli/guides/convert-textures#crop-a-part).
- `--base` is the `textures` directory. If it is wrong, the first command reports `Unpacked 0 sprite(s)`.
- `--force` replaces sheets or pictures that are there already, so keep a copy of the sheets. Without it, both commands
  stop.
- Name `--dest` in both commands. Without it, they write to the directory they read from.
- To work on one sheet only, add `--file` with its name, such as `ui_actor_weapons`.
