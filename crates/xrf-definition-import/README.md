# xrf-definition-import

Writes the native game's definition files from a tree's X-Ray configs. The game reads definitions alone, so a tree made
for X-Ray is imported once, and from then on the files written are what is edited.

`DefinitionImport::read` takes the resolved `system.ltx` and gives the files as text, with a note for each thing it did
not carry over. `DefinitionImport::write` puts them in a directory, refusing to replace any already there unless forced.
The crate links no game crate: it writes the names the game's own types declare, and the game's tests load what it
writes.

## Food and medicine

Every section of class `S_FOOD` gives, in `items/consumables.ltx`:

- `[item.<section>.usage]`: its uses (`max_uses`, else `eat_portions_num`), whether it goes once spent
  (`remove_after_use`), its sound (`use_sound`) and the effects a use puts on, in order. 255 uses, which X-Ray never
  takes from, become `uses = unlimited`. What stands at the game's default is left out.
- `[effect.<section>]`: an instant effect of its `eat_*` changes and `wounds_heal_perc`.
- `[effect.<section>_<booster>]`: a lasting effect for each `boost_*` above 0, for `boost_time` seconds. Boosters of one
  kind share a stack group, so a new one replaces the last whatever item it came from. An immunity's booster lowers the
  factor hits are taken by; every other one raises its rate, weight or protection.

A dot in a section's name is written as an underscore, as a definition's name holds none.

Noted and not written: `eat_max_power` and `apply_time_sec`, which the game does not model; a booster with no time to
last; a section that can never be used, or whose use would do nothing, such as a template others inherit.

## Checks

Run `cargo test --locked -p xrf-definition-import` from the repository root.
