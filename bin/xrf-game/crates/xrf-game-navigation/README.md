# xrf-game-navigation

Decides where creatures go and turns that into a velocity and a heading for their bodies. It moves no one:
[xrf-game-movement](../xrf-game-movement/README.md) moves every body in a later pass.

Each tick runs in this order:

1. `PatrolRoutes` and `FormationSlots` write where they send creatures.
2. `Crowd::gather` collects the creatures on their feet, as the tick began.
3. `GiveWayPlanner` sends creatures out of the way of those they block.
4. `PathPlanner` keeps a path to each creature's strongest goal and searches the parts requested.
5. `Steering` turns each creature's move and focus into a velocity and a heading, avoiding the others.

The systems keep no state. Rows per creature live in `NavigationStores`, owned by the game world and saved. They exist
only while the creature is online: `NavigationStores::forget` drops them when it is released or goes offline, and
`NavigationStores::end` when it dies. Creature speeds live in `NavigationConfig`, read once at the game's start.

## Goals

- **Every source keeps its own goal.** A creature may have a `GiveWay`, a `FormationSlot` and a `PatrolRoute` at once,
  and `NavigationStores::find_request` picks the strongest in that order each tick. A weaker one goes on unchanged once
  the stronger lets go.
- **A `MoveRequest`** is the move picked for this tick: `Go` to a goal, or `Hold`, which stands the creature and keeps
  its path. A creature without a request loses its path.
- **A source reads its result by its goal.** `NavigationStores::get_status` answers only while the path leads to the
  goal given, so a source never takes another's arrival or failure for its own.
- **A goal may name its node**, which tells its floor. One without a node is reached at the nearest ground.

## Paths

A path is searched a leg at a time (HPA\*): a route over the level's regions, then the nodes of its next three regions.
The cost follows the distance walked, not the size of the level.

- **Regions** are connected nodes within a block of 32 by 32 cells, one floor each. They are built as a level loads and
  never saved. They show without a search whether any way leads to a goal, and where none does the walk fails at once.
- **Turns:** a leg keeps only the nodes where the way turns, 16 at most. The next leg is requested with two turns left.
  A goal within 10 m and in sight needs no search.
- **The queue:** a tick searches until 4,096 nodes and regions are expanded, a stronger `MoveSource` first, then the
  longest waiting, then the lowest id. The queue is saved with the paths. A waiting creature walks the turns it has, or
  up to 10 m straight toward its goal.
- **A goal that moves** keeps its way while it moved less than a tenth of the distance left, or is still in sight of the
  last turn. Otherwise a new way is searched while the old one is walked.
- **Checks:** every tenth tick a path drops a turn no longer needed, and is searched again when its next point is out of
  sight.
- **Costs:** a node somebody stands on costs ten cells more, and one beside a wall costs two cells more to a body wider
  than a cell.
- **Blocking:** a creature that covers less than 0.3 m in half a second is blocked. It looks for another way each second
  it stays so.
- **Failure:** a walk fails for a creature off the AI map or on a level without one, and where no way leads to the goal.
  It stays failed until the goal changes: a patrol ends, and a follower waits for its slot to move.

## Bodies meeting

Everything here uses the places at the start of the tick, so the order creatures are steered in changes nothing.

- **Avoidance:** a creature tries 24 velocities around the wanted one, and standing. It takes the one that changes least
  from the wanted and the last one, and meets none of its five nearest neighbours within 2 s.
- **Contact:** nobody closes more than half the gap to another in a tick, so two never pass through each other. A move
  that would do so slides along the other body or the wall. A creature drops off a ledge only onto free ground.
- **Making way:** a blocked creature asks those standing or walking on its next 5 m to stand aside for 2 s. Of two
  walkers the lower id goes first. A creature asked takes over the asker's rank, so it can ask others in turn. When it
  has no room, the asker makes way instead.
- **The player** is walked round and never asked.

This is priority inheritance with backtracking ([PIBT](https://arxiv.org/abs/1901.11282)) over continuous steering.

## Patrols

`PatrolCommand::Follow` starts a creature following a spawn patrol, as X-Ray's `set_patrol_path` does. The creature must
be online, alive, not held, and on the patrol's level, and the player is refused. Each refusal is a `PatrolError`.

- The walk starts at the nearest patrol point in a straight line.
- Within 0.1 m of a point, the next one is drawn by link weight from the game seed, the creature and the tick. The walk
  never turns straight back while another link leads on.
- At a dead end, `PatrolRouteType::Continue` walks back and `Stop` ends the walk. A point without links always ends it.
- The creature slows down only for the point its walk ends at.
- `PatrolCommand::Stop` ends the walk where the creature stands.

## Squads

A squad follows a patrol through its first member, the commander. Every other living, online, unheld member with
movement settings takes a formation slot in member order. The default `FormationType::Back` is X-Ray's `xr_patrol`
`back`: six slots on alternating sides behind the commander, each 1.2 m further back. Members past the last slot stand
still.

- Followers are sent to their slots each second, at the commander's speed, or at their own running speed while more than
  2 m farther from the commander than the slot. A slot past a wall or a ledge is held this side of it.
- A follower whose commander's route ends loses its slot and stands. No other member takes over. A commander only held
  on its route keeps its followers.
- Stopping a squad ends the commander's walk and every slot. Stopping a follower releases only its slot.

## Steering

- **Speeds** come from a `creature_locomotion` definition ([xrf-game-definition](../xrf-game-definition/README.md)). A
  creature that names none cannot follow a patrol, and neither walks nor turns. X-Ray gives a stalker no turning speed
  and no acceleration, so the import writes half a turn a second and leaves the default 4 m/s².
- **Velocity** leads along the path in the level's plane. It slows down in time to stand at the goal, or to walk through
  a bend of more than 67.5°.
- **Heading** turns the short way toward the focus, or toward the creature's way without one. A creature may walk one
  way and look another.
- **Arrival** ignores height, since the ground a walker stands on need not touch its goal. A goal another body stands on
  is reached beside it, within both radii and 0.4 m, and walked to once that one leaves.

Navigation uses software maths or basic float operations, so recordings replay the same on every platform.

## The AI map

`NavigationGrid` holds the level's `level.ai`:

- `raycast` walks straight from cell to linked cell, so a creature never leaves the map or passes a wall it marks.
  Movement walks bodies by the same ray, through its `NavFloor`.
- `project_point` gives the ground at a creature's feet. Of stacked floors it takes the highest no more than 1.5 m over
  the feet, else the lowest.
- `find_standing` and `find_landing` take only ground from 1.5 m over the feet to 4 m under them, the heights links lead
  over. A creature farther off is off the map.
- `find_below` lists the floors around a creature that it may jump down to.

The crate depends on the loop, the object registry, the world's stores, the contract, the world graph, the definition
loader and `xray-level`'s AI map, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.

Tests also bound the work done, which is the same on every machine. `PathPlanner::step` and `GiveWayPlanner::step`
return their counts as `PathPlannerStats` and `GiveWayStats`, in no state, save or digest. A test plays a scene at two
sizes and checks that the work grows no faster than the crowd, and for a trip that it does not grow with the map.
