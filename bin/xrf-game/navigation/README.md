# xrf-game-navigation

Creatures moving on a level in four game loop systems (`xrf-game-loop`'s `LoopSystem`), stepped in this order between
player movement and physics. Each layer owns its table and the rules for writing it; the layer above reaches it only
through methods, lent by the game state through the systems' contexts:

- **Goal: `PatrolRoutes`** keeps a `PatrolRoute` per following creature and asks navigation to move it.
- **Goal: `FormationSlots`** keeps a `FormationSlot` per squad follower and asks navigation to move it to its slot
  behind its commander.
- **Navigation: `Navigation`** owns the `MoveRequest`s and their `MoveStatus` (`Moving`, `Reached`, `Failed`). Goal
  sources call `request_move`, which clears the status so a new request is never read as reached, `abort_move`,
  `get_request` and `get_status`. Each step sets every object's `MoveTarget`: today the path is a straight line, so the
  target is the request's goal, reached within its acceptance radius.
- **Locomotion: `Locomotion`** owns the targets, set through `set_target`, `clear_target` and `retain_targets`, and
  moves each object toward its target, writing its place (`ObjectRegistry::move_to`).

Every table holds online objects alone: `apply_deferred` drops the rows of objects released or taken offline, as X-Ray
drops a walk when its object goes offline.

## Patrols

`PatrolCommand::Follow` starts an online, living, unheld creature on its patrol's level following a spawn patrol, as
X-Ray's `set_patrol_path`; the player is refused (`PatrolError`, a one-line reason each). The walk starts at
the patrol's point nearest by straight distance. Within 0.1 m of a point (`MoveRequest::ACCEPTANCE_RADIUS`), the next is
drawn by link weight from the game's seed, the follower and the tick, never straight back while another link leads on.
At a dead end `PatrolRouteType::Continue` takes the point's first link, back if that is the only one, and `Stop` ends
the follow; a point with no links ends it either way. `PatrolCommand::Stop` ends it where the creature stands.

## Squads

A follow of a squad walks its first member, the commander, as a lone creature, or is refused for it naming it. Every
other living, online, unheld member whose section has settings takes a `FormationSlot` in member order, in the default
`FormationType::Back` (X-Ray's `xr_patrol` `back`: six slots alternating sides of straight behind, 1.2 m further back
each); the rest stand, and members past the last slot too. A member that walked a route of its own drops it, and a lone
follow of a follower releases its slot. A stop of a squad ends its commander's walk and every slot behind it; a stop of
a follower releases its slot alone.

- Each second, or at once without a request, a follower asks for its slot (`FormationOffset::get_position`, turned by
  the commander's heading with `libm`) at the commander's requested speed, or at its own running speed while farther
  from the commander than the slot's distance plus 2 m (`FormationOffset::is_far_behind`).
- A follower whose commander has no move request (stopped, done walking, offline or released) loses its slot and its
  request at the next formation step; a follower released or taken offline loses its slot through `apply_deferred`.
  No other member becomes commander when one goes: the followers stand.
- The registry moves a squad's record with its first member (`ObjectRegistry::move_to`), so the squad stands where its
  commander does; A-Life's switch weighs a squad by its nearest member and does not read it.

## Locomotion

- `LocomotionConfig::read` reads every creature section of `system.ltx` once (`LocomotionSettings`): a stalker's
  `movement_speeds` section names its walking and running speeds (`free_stand_walk_forward`, `free_stand_run_forward`)
  and it turns half a turn a second, as no key names its rate; a monster's `Velocity_WalkFwdNormal` and
  `Velocity_RunFwdNormal` give linear speed first and turning speed second. A section with no walking speed has no
  settings, and a follow of its creature is refused.
- Each step moves an object at most its target's speed toward the target in the level's plane, never past it, and
  turns it toward its travel at its rotation rate. The facing is computed by `ObjectPlace::get_facing`, in software,
  and everything else by basic float operations, so a recorded session repeats on every platform.
- Where the level's `NavigationGrid` (X-Ray's AI map, `level.ai`) has a node under the new position, the object stands
  on that node's plane and takes its id as its level vertex. Off the grid, over a cell with no node, or on a level
  without a map, its height follows the target's by the same share of the way and it takes the target's level vertex.
- `NavigationGrid::find_node` keeps the hint (the vertex the object stood on) while the point stays in its cell, then
  tries the hint's four neighbours, then binary-searches the cells, which the map keeps sorted. Of floors stacked in
  one cell it takes the highest at or under the point, else the lowest over it, as X-Ray's `CLevelGraph::vertex_id`.
- Navigation judges a goal reached in the level's plane, as the ground a walker stands on need not touch its goal.
- A request of an object with no place, or of a dead creature, fails, so a corpse stays where it fell and its patrol
  ends.

Every system's tables are digested; the patrols, the game graph and the settings are read once and shared.

The crate depends on the loop, the object registry, the game graph, the configs and `xrf-level`'s AI map, never on
another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.
