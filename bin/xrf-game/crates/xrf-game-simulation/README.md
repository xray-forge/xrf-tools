# xrf-game-simulation

Call of Pripyat's simulation rules from its scripts (`sim_board.script`, `smart_terrain.script`,
`sim_squad_scripted.script`, `simulation_objects.script`): smart terrains spawning squads and squads choosing targets.
It is a library, not a loop system; A-Life (`xrf-game-alife`) runs it as the offline behaviour of scheduled objects.
The logic is vanilla's for every tree, while config values come from each tree.

## Config

`SimulationConfig::read` reads once per game start through `xrf-game-config`'s `ConfigSource`, with a `ConfigReader`
per section:

- Start squads (`StartSquad`) from `simulation.ltx`: vanilla's `[start_position_<level>]` sections in graph order,
  each line a squad and its smarts. Trees without them use Anomaly's per-smart sections of squad and count lines.
- Every squad section the start and respawns name (`SquadDescription`, `squad_descr*.ltx` via `system.ltx`): faction,
  fixed and weighted random members with their count (`SquadSize`), spawn point, script target and behaviour. Also each
  squad and member section's class (`get_class`) and what it makes a creature with (`get_creature`,
  `SimulationCreature`: its visual and `character_profile`, `default` when absent). `SimulationCreature::make` is the
  one rule a creature is made by, a start squad's member or one created in play: full health, its visual, and for a
  stalker or trader a trader row of its profile with a specific character picked (`SimulationCharacters`).
  `SimulationStart::create` then runs its `made` callback on the member before the next object takes an id, where the
  game gives supplies as `create_npc`'s `spawn_supplies` does.
- Behaviour target weights (`SquadBehaviour`, `squad_behaviours.ltx`) and simulation object props (`SimulationProps`,
  `simulation_objects_props.ltx`, with the `sim_avail` condlist).
- The three files stand under `misc` (Anomaly) or `managers\simulation` (xrf-engine); each is read from the first place
  the tree holds (`ConfigSource::read_first`), an issue naming both when neither is held or the one held is broken.
- Each smart terrain's `SmartConfig` from custom data or its `cfg` file: kind, squad number, population condlist,
  respawn sections (`SmartRespawn`), respawn radius and idle time, and arrival distance. Inputs come from
  `SmartSpawn::of_spawn`, every `se_smart_terrain` in the spawn.

Section lines follow engine order: `CInifile` sorts keys and keeps each once, so `r_line` walks them alphabetically.
Vanilla Zaton writes 37 start lines with repeated keys, so it starts with 33 squads.

Unreadable entries, such as a missing squad section or member, an unknown class, an invalid condlist or a missing smart
`cfg`, become `ConfigIssue`s (`get_issues`) and are skipped; the game logs them. Non-numeric behaviour weights and
props are skipped individually. Unlike vanilla, the start skips levels without a section instead of stopping, and a
smart's `respawn_radius` is used instead of a constant.

## Condlists

`SimulationInfoPortions::pick` evaluates a condlist as `xr_logic.pick_section_from_condlist` does, returning the first
branch whose conditions all hold.

- Info portions are checked against the actor's info portions, empty in a new game.
- Probabilities (`~50`) share one draw per pick, as X-Ray draws `math.random(100)` once.
- Condition functions are `SimulationFunctions` entries listed as `xr_conditions.<name>`, called with their
  parameters. None are implemented yet, so unregistered ones return false where X-Ray aborts.
- Branch effects are not run.

## Start

`SimulationStart::create` creates a new game's start squads in config order (`sim_board:fill_start_position`,
`create_squad`, `sim_squad_scripted:create_npc`):

1. The squad is created at its smart terrain and assigned to it, switching as a group.
2. Its spawn point is picked: `self` for the smart, or a patrol's first point from `xrf-game-graph`'s `GamePatrols`.
3. Fixed members are created once each, then `npc_in_squad` random members, with repeated names drawn more often. Each
   is created at the spawn point, alive and under A-Life control; stalkers get their specific character on creation.
   Members join the squad, which then stands at its first member.

Ids come from `ObjectRegistry::create` in order: squad, its members, next squad. Draws use `xrf-random` at the game seed
and squad id (`simulation.squad.spawn_point`, `simulation.squad.members`), so a seed always starts the same game.
Unlike vanilla, a missing spawn patrol places the squad at its smart with a log instead of aborting. Inventories
(`spawn_supplies`) are the game's, given through `made`. Not yet implemented: member names, team and squad numbers
(`setup_squad_and_group`), and smart population counts (`enter_smart`).

## Characters

`SimulationCharacters::pick` gives a trader (`ObjectTrader` row) its specific character, as `STATE_Read` calls
`CSE_ALifeTraderAbstract::specific_character` on new objects: first the new game's spawned traders in id order
(`pick_all`), then each stalker member as the start creates it. Spawn-named characters are kept and not counted.

The pick is hook `simulation.choose_character` (`CharacterHooks::choose_character`), a modifier given a `CharacterPick`:
the tree's `Characters`, the profile with drawn rank and reputation, used characters and the engine. Its default,
`CharacterHooks::choose`, follows X-Ray:

- A profile that pins a character gets it.
- Otherwise, in index order, characters of the profile's class (any class when unset) that are not `no_random` are
  candidates; `team_default` ones are fallbacks, and unused ones within ten rank and reputation are matches. A match is
  drawn, else a fallback.
- Without a fallback, the extended engine still draws from matches while vanilla picks nothing. The extended engine
  never sets the single values the comparison reads, so profiles with a rank or reputation get only fallbacks (except a
  profile rank of exactly 1, which matches all through 32-bit overflow).

The trader then takes the character's rank and reputation when its spawn set none, drawn as `CRandom::randI(min, max)`
does, `max` exclusive. Draws use the game seed with domains `simulation.character.pick`, `.rank` and `.reputation` at
the trader id, and `.profile_rank` and `.profile_reputation` at the profile index, as X-Ray draws a profile's once on
load. Missing profiles, empty picks and undeclared characters are issues the start reports. The used set is the
registry's, in id order, so no pick iterates a hash map.

## Checks

Run `cargo test --locked -p xrf-game-simulation` from the repository root.
