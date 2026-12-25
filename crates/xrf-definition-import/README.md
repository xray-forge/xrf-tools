# xrf-definition-import

Writes the native game's definition files from a tree's X-Ray configs. The game reads definitions alone, so a tree made
for X-Ray is imported once, and from then on the files written are what is edited.

`DefinitionImport::read` takes the resolved `system.ltx` and gives the files as text, with a note for each thing it did
not carry over. `DefinitionImport::write` puts them in a directory, refusing to replace any already there unless forced.
The crate links no game crate: it writes the names the game's own types declare, and the game's tests load what it
writes.

## Items

Every section whose class makes an inventory item gives an `[item.<section>]`, templates included, in the file of its
sort: `items/ammo.ltx`, `artefacts.ltx`, `consumables.ltx`, `outfits.ltx`, `weapons.ltx` or `miscellaneous.ltx`. Its
class, weight and cost are always written, and of the rest only what is not the game's default:

- its slot is numbered from 1, where a section numbers from 0;
- what worn gear and artefacts give is read by the keys the item's class or slot reads in X-Ray, so a key the engine
  passes over is not written;
- `is_listed = false` marks a section the SDK's spawn list does not offer (no `$spawn`) and a weapon or ammo varying
  another section (`parent_section`);
- the picture is its own texture (`inv_icon`) and its cells on the sheet, unless `$inventory_icon` is off.

## Food and medicine

Every section of class `S_FOOD` also gives, after its item:

- `[item.<section>.usage]`: its uses (`max_uses`, else `eat_portions_num`), whether it goes once spent
  (`remove_after_use`), its sound (`use_sound`) and the effects a use puts on, in order. 255 uses, which X-Ray never
  takes from, become `uses = unlimited`. What stands at the game's default is left out.
- `[effect.<section>]`: an instant effect of its `eat_*` changes and `wounds_heal_perc`.
- `[effect.<section>_<booster>]`: a lasting effect for each `boost_*` above 0, for `boost_time` seconds. Boosters of one
  kind share a stack group, so a new one replaces the last whatever item it came from. An immunity's booster lowers the
  factor hits are taken by; every other one raises its rate, weight or protection.

A dot in a section's name is written as an underscore, as a definition's name holds none.

Noted and not written: a slot below 0 other than -1; `eat_max_power` and `apply_time_sec`, which the game does not
model; a booster with no time to last; the use of a section that can never be used, or whose use would do nothing, such
as a template others inherit.

## Checks

Run `cargo test --locked -p xrf-definition-import` from the repository root.
