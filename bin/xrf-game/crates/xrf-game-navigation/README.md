# xrf-game-navigation

Decides where creatures go and what they ask of their bodies to get there. It moves no one: the game picks one move a
creature, steers it, and [xrf-game-movement](../xrf-game-movement/README.md) moves every body in one later pass.

| Part             | Role                                                                                            |
| ---------------- | ----------------------------------------------------------------------------------------------- |
| `PatrolRoutes`   | Goal source: walks a creature along a patrol, its route holding the point it goes to.           |
| `FormationSlots` | Goal source: sends squad followers to their slots behind the commander, the slot holding where. |
| `GiveWayPlanner` | Goal source: sends creatures out of the way of those they block.                                |
| `Crowd`          | Where every body on the level stands as the tick begins: who is near a point, who is beside it. |
| `PathPlanner`    | Keeps each creature's path up to its goal and searches the legs asked for.                      |
| `PathFollower`   | A creature's way to its goal, and whether it is `Moving`, `Reached` or `Failed`.                |
| `Steering`       | Turns the move and focus picked for a creature into a velocity and a heading, round the others. |

No system keeps state of its own. The `Crowd` is gathered anew each tick from where the bodies stand, and never saved.
Per-creature rows live in `NavigationStores`, owned by the game world. What no step writes lives in the game's static
data: creature speeds in `NavigationConfig`, and the spawn's patrols and game graph, which the patrol contexts borrow.

## Goals and paths

- **Every source keeps its own goal.** A `GiveWay`, a `FormationSlot` and a `PatrolRoute` each hold a `MoveGoal`, so a
  creature may have all three. `NavigationStores::find_request` picks the strongest anew each tick, in that order, and
  nothing saves the pick, so no source claims or releases a creature, and a weaker one goes on where it stood once the
  stronger lets go.
- **A `MoveRequest`** is what the pick asks this tick: `Go` to a goal, or `Hold`, which stands the creature and leaves
  its path as it is. A creature asked nothing loses its path.
- **A source reads its result by its goal.** `NavigationStores::get_status` answers only while the path leads to the
  goal asked about, so a source never takes another's arrival or failure for its own. A new follow ends the old path,
  so it never reads a result left at the same point.
- **A goal may name its node**, which tells its floor. One that names none, as a patrol point off the AI map, is reached
  at the nearest ground.

All rows are for online objects only: `NavigationStores::forget` drops the rows of objects released or taken offline,
as X-Ray drops a walk when its object goes offline, and `NavigationStores::end` those of a creature that died.

## Paths

A path is searched a leg at a time (HPA\*): a route over the level's regions, then the nodes of its next three regions.
Its cost follows the distance walked, not the size of the level.

- **Regions** are the nodes of a 32-cell block that walk to each other, one floor each. They are built as a level loads
  and never saved. Regions that lead to each other both ways form a component, so whether any way leads to a goal is
  known without a search; where none does, the walk fails at once.
- **Turns:** a leg is straightened by `NavigationGrid::raycast` and keeps only the nodes where the way turns, 16 at
  most. The next leg is asked for with two turns left. A goal within 10 m and in sight needs no search.
- **The queue:** a tick searches until 4,096 nodes and regions are looked past, a stronger `MoveSource` first, then the
  longest waiting, then the lowest id. A search always completes. Who waits, and since when, is saved with the path; a
  waiting creature walks the turns it has, or up to 10 m straight toward its goal.
- **A goal that moves** keeps its way while it moved less than a tenth of the distance left, or is still in sight of the
  last turn. Otherwise a new way is searched while the old one is walked.
- **Checks:** every tenth tick, a tenth of the creatures each tick, a path drops a turn no longer needed and is searched
  again when its next point is out of sight, as after a creature was moved.
- **`NavigationFilter`** is the one place that says what a node costs a creature and whether it may enter. A node
  somebody stands on costs ten cells more, so a way leads round them where there is one, and a node beside a wall costs
  two cells more to a body wider than a cell. A straight way is taken only where it costs no more than the turns.
- **Getting on:** a creature that covers less than 0.3 m in half a second is blocked. It looks for another way each
  second it stays so.

## Bodies meeting

All of it goes by where everyone stood as the tick began, so the order creatures are steered in changes nothing.

- **Avoidance:** a creature tries 24 velocities round the one it wants, and standing, and takes the one that strays
  least, keeps to what it picked before and meets none of its five nearest within 2 s.
- **Contact:** whatever it picks, nobody closes more than half the gap to another in a tick, so two never pass through
  each other. A step that would is turned along the other body, or along a wall. A creature drops off a ledge only onto
  free ground.
- **Making way:** a blocked creature asks whoever stands or walks on its next 5 m to stand off its way for 2 s. Of two
  walkers the lower id goes first. One asked holds the asker's rank, so it can ask in turn. Where one asked has no room,
  the asker makes way itself, and looks for another place where it does not get on toward its first. Those standing
  about are asked as well as those walking.
- **The player** is walked round and never asked. It has a body and an id in the `Crowd` as everyone has, so it could
  ask or be asked by the same rule.

This is priority inheritance with backtracking ([PIBT](https://arxiv.org/abs/1901.11282)) over continuous steering. No
doorway is known to it, since bodies lock in corridors and corners too.

## Patrols

`PatrolCommand::Follow` starts a creature following a spawn patrol, as X-Ray's `set_patrol_path`. The creature must be
online, alive, not held, and on the patrol's level; the player is refused. Each refusal is a one-line `PatrolError`.

- The walk starts at the patrol point nearest in a straight line.
- Within 0.1 m of a point, the next one is drawn by link weight, keyed by the game seed, the creature and the tick. It
  never turns straight back while another link leads on.
- At a dead end, `PatrolRouteType::Continue` takes the point's first link (back, if that is the only one) and `Stop`
  ends the walk. A point with no links always ends it.
- A point is walked through at speed; only the one a walk ends at is braked for.
- `PatrolCommand::Stop` ends the walk where the creature stands.

## Squads

Following a squad walks its first member, the commander, as a lone creature. Every other living, online, unheld member
with movement settings takes a formation slot, in member order. The default formation, `FormationType::Back`, follows
X-Ray's `xr_patrol` `back`: six slots alternating left and right behind the commander, each 1.2 m further back. Members
past the last slot stand still.

- At once and then each second, a follower is sent to its slot, at the commander's speed, or at its own running speed
  while farther from the commander than its slot's distance plus 2 m. A slot past a wall or ledge is held this side
  of it.
- A follower whose commander's route ends (stopped, finished, dead, offline or released) loses its slot. No other
  member takes over as commander; the followers just stand. A commander only held on its route keeps its followers.
- Stopping a squad ends the commander's walk and every slot. Stopping a follower releases only its slot.
- The registry moves a squad's record with its first member, so the squad stands where its commander does.

## Steering

- **Speeds:** `LocomotionConfig::read` reads every creature section once. A stalker's `movement_speeds` section gives
  its walking and running speeds (`free_stand_walk_forward`, `free_stand_run_forward`), and it turns half a turn a
  second. A monster's `Velocity_WalkFwdNormal` and `Velocity_RunFwdNormal` give linear and turning speed. A section with
  no walking speed has no settings: following is refused for it, and it neither walks nor turns.
- **Acceleration** is a monster's `Accel_Calm`, or 4 m/s² without one, as for every stalker. The body's radius is the
  narrower half width of `ph_box0_size`.
- **Velocity** leads along the path in the level's plane, speeding up to the goal's speed and slowing in time to stand
  at the goal, or to walk through a bend of more than 67.5 degrees.
- **Heading** turns the short way at the section's rate toward the focus, a point the creature is to face, or toward its
  way without one. Facing is apart from travel: a creature may walk one way and look another.
- **Others** are the 12 nearest within 6 m, whose velocities the final one is picked against (Bodies meeting).
- All maths is done in software or with basic float operations, so recordings replay the same on every platform.
- **Arrival** is judged in the level's plane, since the ground a walker stands on need not touch its goal. A goal
  another creature or the player stands on is reached beside it, within both radii and 0.4 m, and walked to once that
  one leaves.
- **Failure:** a walk fails for a creature off the AI map or on a level without one, and where no way leads to the goal.
  It stays failed until the goal is another: a patrol ends, and a follower waits for its slot to move.

## The AI map

- **Walking it:** `NavigationGrid::raycast` goes straight over the level's `level.ai` from cell to linked cell, so a
  creature never leaves the map or passes a wall it marks. A link is crossed whatever its height; a corner only where
  the links lead both ways round it. Movement walks bodies by the same ray, which the game lends it as its `NavFloor`.
- **Node lookup:** `NavigationGrid::project_point` gives the ground at a creature's feet. It tries the last node first,
  then its four neighbours, then a binary search over the sorted cells. With stacked floors in one cell, it takes the
  highest no more than 1.5 m over the feet, else the lowest. Feet a few centimetres under a deck's map so stand on the
  deck, not in the hold below. Floors a body stands between are farther apart than that.
- **Standing and landing:** `find_standing` gives the node a creature stands on, and `find_landing` the one it walks on
  from after a fall, up to a cell beside its feet. Both take only floors from 1.5 m over the feet to 4 m under them, the
  heights links lead over. A creature farther off is off the map, and its walk fails. `find_below` lists the floors
  round a creature that it may jump down to.

The stores are saved; the configs are read once at game start and shared. The crate depends on the loop, the object
registry, the world's stores, the contract, the game graph, configs and `xrf-level`'s AI map, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.
