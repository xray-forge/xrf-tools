# xrf-game-navigation

Decides where creatures go and what they ask of their bodies to get there. It moves no one: the game picks one move a
creature, steers it, and [xrf-game-movement](../xrf-game-movement/README.md) moves every body in one later pass.

| Part             | Role                                                                                            |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| `PatrolRoutes`   | Goal source: walks a creature along a patrol, its route holding the point it goes to.           |
| `FormationSlots` | Goal source: sends squad followers to their slots behind the commander, the slot holding where. |
| `Steering`       | Turns the move and focus picked for a creature into a velocity and a heading.                   |
| `PathFollower`   | A creature's way to its goal, and whether it is `Moving`, `Reached` or `Failed`.                |

None keeps state of its own. Per-creature rows live in `NavigationStores`, owned by the game world. What no step writes
lives in the game's static data: creature speeds in `NavigationConfig`, and the spawn's patrols and game graph, which
the patrol contexts borrow.

## Goals and paths

- **Every source keeps its own goal.** A `PatrolRoute` and a `FormationSlot` each hold a `MoveGoal`, so a creature may
  have both. Which one moves it is picked anew each tick by the game and never saved, so no source claims or releases a
  creature, and a weaker one goes on where it stood once the stronger lets go.
- **A `MoveRequest`** is what the pick asks this tick: `Go` to a goal, or `Hold`, which stands the creature and leaves
  its path as it is. A creature asked nothing loses its path.
- **A source reads its result by its goal.** `NavigationStores::get_status` answers only while the path leads to the
  goal asked about, so a source never takes another's arrival or failure for its own. A new follow ends the old path,
  so it never reads a result left at the same point.
- Paths are straight lines for now.

All rows are for online objects only: `NavigationStores::forget` drops the rows of objects released or taken offline,
as X-Ray drops a walk when its object goes offline, and `NavigationStores::end` those of a creature that died.

## Patrols

`PatrolCommand::Follow` starts a creature following a spawn patrol, as X-Ray's `set_patrol_path`. The creature must be
online, alive, not held, and on the patrol's level; the player is refused. Each refusal is a one-line `PatrolError`.

- The walk starts at the patrol point nearest in a straight line.
- Within 0.1 m of a point, the next one is drawn by link weight, keyed by the game seed, the creature and the tick. It
  never turns straight back while another link leads on.
- At a dead end, `PatrolRouteType::Continue` takes the point's first link (back, if that is the only one) and `Stop`
  ends the walk. A point with no links always ends it.
- `PatrolCommand::Stop` ends the walk where the creature stands.

## Squads

Following a squad walks its first member, the commander, as a lone creature. Every other living, online, unheld member
with movement settings takes a formation slot, in member order. The default formation, `FormationType::Back`, follows
X-Ray's `xr_patrol` `back`: six slots alternating left and right behind the commander, each 1.2 m further back. Members
past the last slot stand still.

- At once and then each second, a follower is sent to its slot, at the commander's speed, or at its own running speed
  while farther from the commander than its slot's distance plus 2 m.
- A follower whose commander's route ends (stopped, finished, dead, offline or released) loses its slot. No other
  member takes over as commander; the followers just stand. A commander only held on its route keeps its followers.
- Stopping a squad ends the commander's walk and every slot. Stopping a follower releases only its slot.
- The registry moves a squad's record with its first member, so the squad stands where its commander does.

## Steering

- **Speeds:** `LocomotionConfig::read` reads every creature section once. A stalker's `movement_speeds` section gives
  its walking and running speeds (`free_stand_walk_forward`, `free_stand_run_forward`), and it turns half a turn a
  second. A monster's `Velocity_WalkFwdNormal` and `Velocity_RunFwdNormal` give linear and turning speed. A section with
  no walking speed has no settings: following is refused for it, and it does not turn.
- **Velocity** leads toward the goal in the level's plane at the goal's speed, or slower when a full step would pass it.
- **Heading** turns the short way at the section's rate toward the focus, a point the creature is to face, or toward its
  way without one. Facing is apart from travel: a creature may walk one way and look another.
- All maths is done in software or with basic float operations, so recordings replay the same on every platform.
- **Arrival** is judged in the level's plane, since the ground a walker stands on need not touch its goal.
- **Failure:** a walk fails for a creature off the AI map or on a level without one, and for one whose straight way no
  link leads on along, which stands at the last cell's edge; either is still reached within the acceptance radius. A
  failed walk stays failed until the goal is another: a patrol ends, and a follower waits for its slot to move.

## The AI map

- **Walking it:** `NavigationGrid::raycast` goes straight over the level's `level.ai` from cell to linked cell, so a
  creature never leaves the map or passes a wall it marks. A link is crossed whatever its height; a corner only where
  the links lead both ways round it. Movement walks bodies by the same ray, which the game lends it as its `NavFloor`.
- **Node lookup:** `NavigationGrid::find_node` tries the last node first, then its four neighbours, then a binary search
  over the sorted cells. With stacked floors in one cell, it takes the highest at or below the point, else the lowest
  above it, as X-Ray does.

The stores are saved; the configs are read once at game start and shared. The crate depends on the loop, the object
registry, the world's stores, the contract, the game graph, configs and `xrf-level`'s AI map, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.
