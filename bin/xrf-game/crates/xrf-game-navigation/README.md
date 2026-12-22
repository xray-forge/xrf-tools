# xrf-game-navigation

Moves creatures across a level. Four systems run in order, between player movement and physics:

| System           | Role                                                                                          |
| ---------------- | --------------------------------------------------------------------------------------------- |
| `PatrolRoutes`   | Goal: walks a creature along a patrol and requests its moves.                                 |
| `FormationSlots` | Goal: keeps squad followers in their slots behind the commander and requests their moves.     |
| `Navigation`     | Turns move requests into targets and reports each request as `Moving`, `Reached` or `Failed`. |
| `Locomotion`     | Moves each object toward its target over the AI map, or fails a move no link leads on for.    |

The systems keep no state. Per-object rows live in `NavigationStores`, owned by the game world. What no step writes
lives in the game's static data: creature speeds in `NavigationConfig`, and the spawn's patrols and game graph, which
the patrol contexts borrow.

Goal systems call `NavigationStores::request_move`, which clears the old status so a new request is never mistaken for
reached, and `abort_move`. Paths are straight lines for now, so a target is the request's goal, reached within its
acceptance radius.

All rows are for online objects only: `NavigationStores::forget` drops the rows of objects released or taken offline,
as X-Ray drops a walk when its object goes offline.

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

- Each second, or at once when it has no request, a follower asks to move to its slot, at the commander's speed, or at
  its own running speed while farther from the commander than its slot's distance plus 2 m.
- A follower whose commander stops, finishes, goes offline or is released loses its slot. No other member takes over
  as commander; the followers just stand.
- Stopping a squad ends the commander's walk and every slot. Stopping a follower releases only its slot.
- The registry moves a squad's record with its first member, so the squad stands where its commander does.

## Locomotion

- **Speeds:** `LocomotionConfig::read` reads every creature section once. A stalker's `movement_speeds` section gives
  its walking and running speeds (`free_stand_walk_forward`, `free_stand_run_forward`), and it turns half a turn a
  second. A monster's `Velocity_WalkFwdNormal` and `Velocity_RunFwdNormal` give linear and turning speed. A section with
  no walking speed has no settings, and following is refused for it.
- **Moving:** each step moves an object toward its target at most at the target's speed, in the level's plane, never
  overshooting, and turns it toward its travel direction. All maths is done in software or with basic float operations,
  so recordings replay the same on every platform.
- **Over the AI map:** each step is a `NavigationGrid::raycast` over the level's `level.ai`, from cell to linked cell,
  so a creature never leaves the map or passes a wall it marks. It stands on the node it ends on and takes its id as
  its level vertex. A link is crossed whatever its height; a corner only where the links lead both ways round it. On a
  level without an AI map, its height follows the target's in proportion to the distance covered, and it takes the
  target's level vertex.
- **Node lookup:** `NavigationGrid::find_node` tries the last node first, then its four neighbours, then a binary search
  over the sorted cells. With stacked floors in one cell, it takes the highest at or below the point, else the lowest
  above it, as X-Ray does.
- **Arrival** is judged in the level's plane, since the ground a walker stands on need not touch its goal.
- **Failure:** a request fails for an object with no place, a dead creature, one standing off the AI map (logged), and
  one whose straight way no link leads on along, which stands at the last cell's edge; either is still reached within
  the acceptance radius. A failed request stays failed until a new one takes its place: a patrol ends, and a follower
  asks again within a second.

The stores are saved; the configs are read once at game start and shared. The crate depends on the loop, the object
registry, the world's stores, the game graph, configs and `xrf-level`'s AI map, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.
