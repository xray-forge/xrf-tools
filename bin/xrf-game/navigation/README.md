# xrf-game-navigation

Creatures moving on a level in three game loop systems (`xrf-game-loop`'s `LoopSystem`), stepped in this order between
player movement and physics. Each layer owns its table and the rules for writing it; the layer above reaches it only
through methods, lent by the game state through the systems' contexts:

- **Goal: `PatrolRoutes`** keeps a `PatrolRoute` per following creature and asks navigation to move it.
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
X-Ray's `set_patrol_path`; the player and squads are refused (`PatrolError`, a one-line reason each). The walk starts at
the patrol's point nearest by straight distance. Within 0.1 m of a point (`MoveRequest::ACCEPTANCE_RADIUS`), the next is
drawn by link weight from the game's seed, the follower and the tick, never straight back while another link leads on.
At a dead end `PatrolRouteType::Continue` takes the point's first link, back if that is the only one, and `Stop` ends
the follow; a point with no links ends it either way. `PatrolCommand::Stop` ends it where the creature stands.

## Locomotion

- `LocomotionConfig::read` reads every creature section of `system.ltx` once (`LocomotionSettings`): a stalker's
  `movement_speeds` section names its walking and running speeds (`free_stand_walk_forward`, `free_stand_run_forward`)
  and it turns half a turn a second, as no key names its rate; a monster's `Velocity_WalkFwdNormal` and
  `Velocity_RunFwdNormal` give linear speed first and turning speed second. A section with no walking speed has no
  settings, and a follow of its creature is refused.
- Each step moves an object at most its target's speed toward the target in the level's plane, never past it, its
  height following by the same share of the way, and turns it toward its travel at its rotation rate. The facing is
  computed by `ObjectPlace::get_facing`, in software, and everything else by basic float operations, so a recorded
  session repeats on every platform.

All three systems' tables are digested; the patrols, the game graph and the settings are read once and shared.

The crate depends on the loop, the object registry, the game graph and the configs, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.
