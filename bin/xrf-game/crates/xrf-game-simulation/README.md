# xrf-game-simulation

Call of Pripyat's simulation rules, taken from its scripts (`sim_board.script`, `smart_terrain.script`,
`sim_squad_scripted.script`, `simulation_objects.script`): smart terrains spawning squads, squads choosing targets, and
characters picked for traders. It is a library, not a loop system. The game composition in
[xrf-game-state](../xrf-game-state/README.md) reads its configs, creates the start squads when a new game starts, and
creates each creature spawned in play by the same rules. The logic is vanilla for every tree; the config values come
from each tree.

## Config

`SimulationConfig::read` reads everything once per game start:

- **Start squads** (`StartSquad`) from `simulation.ltx`: vanilla's `[start_position_<level>]` sections in graph order,
  one line per squad and its smarts. Trees without them keep a section per smart, one line per squad and its count.
- **Squad sections** (`SquadDescription`, from `squad_descr*.ltx`): faction, fixed and weighted random members with
  their count, spawn point, script target and behaviour. Each squad's and member's visual and `character_profile` are
  read too (`SimulationCreature`).
- **Behaviour weights** (`SquadBehaviour`, from `squad_behaviours.ltx`) and **simulation object props**
  (`SimulationProps`, from `simulation_objects_props.ltx`, with the `sim_avail` condlist).
- **Smart terrains** (`SmartConfig`, from custom data or the smart's `cfg` file): kind, squad count, population
  condlist, respawn sections, respawn radius, idle time and arrival distance. Every smart terrain that is placed is an
  input.

The three simulation files live under `misc` or, in xrf-engine, `managers\simulation`; each is read from the first place
that has it.

Section lines follow engine order: X-Ray's `CInifile` sorts keys and keeps each once. Vanilla Zaton writes 37 start
lines with repeated keys, so it starts with 33 squads.

Unreadable entries, such as a missing squad or member section, an invalid condlist or a missing smart `cfg`, become
issues (`get_issues`) and are skipped; the game logs them. Unlike vanilla, levels without a start section are skipped
instead of stopping, and a smart's `respawn_radius` is used instead of a constant.

## Condlists

Each condlist of the configs is converted into a `Select` as it is read, a branch into a case with one condition
([xrf-game-expression](../xrf-game-expression/README.md)). `{+a -b ~33} x` becomes `a and not b and chance(0.33)`, which
picks `x`. The first case that holds is picked, as in `xr_logic.pick_section_from_condlist`.

- An info portion is the boolean fact of its name ([xrf-game-facts](../xrf-game-facts/README.md)). One that nothing
  declares never holds, and one issue names them all.
- Probabilities share one draw per pick, as X-Ray draws `math.random(100)` once.
- No condition function is implemented yet. They answer false where X-Ray aborts, and one issue names them all.
- A result is read as the type of its field: counts as whole numbers, `sim_avail` as a flag, the others as text. One
  that does not read is an issue, and its branch picks nothing.
- Branch effects are dropped.

## Start

`SimulationStart::create` creates a new game's start squads in config order:

1. The squad is created at its smart terrain and assigned to it.
2. Its spawn point is picked: the smart itself, or the first point of a patrol on the smart's level.
3. Fixed members are created once each, then random members (repeated names are drawn more often). Each is created on a
   ring around the spawn point (`RingFormation`), alive and under A-Life control, and joins the squad. The squad then
   stands at the spawn point.

`SimulationCreature::make` turns a created object into a creature, for start squads and in play: full health, its
visual, and for a stalker a trader row with a specific character. A `made` callback runs on each member before the next
object takes an id; the game gives supplies there.

Ids come from `ObjectRegistry::create` in order: a squad, its members, the next squad. Random draws use the game seed
and squad id, so a seed always starts the same game. Unlike vanilla, a missing patrol places the squad at its smart with
an issue instead of aborting.

Not implemented yet: member names, team and squad numbers, and smart population counts.

## Characters

`SimulationCharacters::pick` gives a trader its specific character, as X-Ray does for new objects: first the spawned
traders in id order (`pick_all`), then each stalker squad member as the start creates it. A placement's `CharacterPart`
may name the character, which is kept, or the profile, rank and reputation. It may also name a faction, which goes
before the character's.

The pick is the `simulation.choose_character` modifier hook. Its default, `CharacterHooks::choose`, follows X-Ray:

- A profile that names a character gets it.
- Otherwise, in index order, characters of the profile's class (any class if unset) that are not `no_random` are
  candidates. `team_default` ones are fallbacks; unused ones within ten points of rank and reputation are matches. A
  match is drawn, else a fallback.
- Without a fallback, the extended engine still draws from matches, while vanilla picks nothing. The extended engine
  never sets the values the comparison reads, so profiles with a rank or reputation get only fallbacks (except a profile
  rank of exactly 1, which matches everything through a 32-bit overflow).

The trader then takes the character's rank and reputation, if its spawn set none, drawn as X-Ray's `randI(min, max)`
with `max` exclusive. Missing profiles, empty picks and undeclared characters are reported as issues. The used set is
the registry's, in id order, so picks do not depend on a hash map's order.

## Checks

Run `cargo test --locked -p xrf-game-simulation` from the repository root.
