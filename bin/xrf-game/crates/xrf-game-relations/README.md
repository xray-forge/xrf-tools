# xrf-game-relations

How factions and species regard each other: who is hostile, neutral or friendly to whom. Each game declares its own
factions, species and levels in definition files, and this crate names none of them.

X-Ray judges two people by their factions (its communities) and every other pair by species, so the two are separate
kinds with the same rules.

```ini
[relation_scale.faction]
levels.enemy = { attitude = hostile }
levels.neutral = { from = -400, attitude = neutral }
levels.friend = { from = 500, attitude = friendly }

[faction.dolg]
regards = { dolg = 5000, freedom = -5000, military = -500 }

[faction.actor_dolg]
derives_from = dolg
regards = { dolg = 600 }

[faction.freedom]
regards = { dolg = -5000, freedom = 5000 }

[faction.military]
others = -5000
from_others = -5000
regards = { military = 5000 }
```

## Kinds

- **`relation_scale`** cuts a relation's number into named levels, each with an attitude. The scale `faction` is for
  factions and `species` for species. A level begins at its `from`, and the lowest has none.
- **`faction`** and **`species`** say how one regards others:
  - `regards` gives the number for each one named;
  - `others` is for everyone that `regards` leaves out;
  - `from_others` is how those that say nothing of this one regard it.
- **`derives_from`** lets a faction say only what differs from another, as the player's own faction does from the one
  it joined. A base derives from nothing itself. Species have no such field.

## Which line decides

A relation has a direction: `dolg` may regard `military` in another way than `military` does `dolg`. To find how a
holder regards a target:

1. Look in the holder's `regards` for the target, then for what the target derives from. Then take its `others`.
2. Do the same in what the holder derives from.
3. Take the target's `from_others`, then that of what it derives from.
4. Nothing said makes 0.

`others` and `from_others` never apply between a faction and itself, its base, or another with the same base.

In the example `actor_dolg` regards `freedom` at -5000, by the line of `dolg`, and `freedom` regards `military` at
-5000, by `from_others`. `RelationTable::get` gives the number and its level, worked out once for every pair at the
load, and `get_source` the field that decided (`RelationSource`). The console shows them by `relations faction` and
`relations species`.

In a patch, `regards = { .. }` replaces every value, `regards.freedom = 0` changes one, and `!regards.freedom`
removes one, so that a default decides again.

## Who is asked about

`Relations::find` answers how one object of a running game regards another:

- two people are judged by their factions. The player, every stalker, and whatever else has a faction, as a squad does,
  are people. Where one of the two has no faction, nothing is said, which makes 0, as in X-Ray;
- every other pair is judged by species, where both have one. So are two people in a game without factions;
- otherwise nothing tells, and the answer is `None`. A squad of monsters without a faction and a stalker are such a pair.

A creature's species is its definition's (`CreatureSpecies`), never saved. A faction is state of its own, a `FactionId`
for each person and squad, which the game gives a new object and saves by name. The console shows both, and the relation
both ways, by `relations object`.

## Issues

A load fails for a name that nothing declares, a faction whose base derives from another, factions or species with no
scale, and a scale with no levels, with two that begin at one number, without exactly one lowest, or where a higher
level has a worse attitude. A scale of another name is a warning, since nothing reads it.

## X-Ray's tables

[xrf-game-xray-definition-import](../xrf-game-xray-definition-import/README.md) writes these definitions from a tree's
`game_relations.ltx`.

## Limits

Relations are as declared: nothing changes them, or anyone's faction, in play yet.

## Checks

Run `cargo test --locked -p xrf-game-relations` from the repository root.
