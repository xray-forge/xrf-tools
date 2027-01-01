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
- **A goal is a position.** It is reached at the ground of the navigation mesh nearest to it, within 11 m aside.

## Paths

A path is searched a leg at a time over the level's navigation mesh
([xrf-navigation-mesh](../../../../crates/xrf-navigation-mesh/README.md)), so its cost follows the distance walked, not
the size of the level. Where no way leads to a goal, the walk fails without a search.

- **Turns:** a leg is the corners its way turns at, 16 at most. The next leg is requested with two turns left. A goal
  that a free straight walk gets to needs no search.
- **Ledges:** a turn may lead off a ledge no way back leads up. The creature walks to the edge and is put on the ground
  below.
- **The queue:** a tick searches until 4,096 portals and clusters are expanded, a stronger `MoveSource` first, then the
  longest waiting, then the lowest id. The queue is saved with the paths. A waiting creature walks the turns it has, or
  up to 10 m straight toward its goal.
- **A goal that moves** keeps its way while it moved less than a tenth of the distance left, or is still in sight of the
  last turn. Otherwise a new way is searched while the old one is walked.
- **Checks:** every tenth tick a path drops a turn no longer needed, and is searched again when its next point is out of
  sight.
- **Costs:** a creature goes 7 m round rather than push past somebody who stands and leaves no room beside them, and 1.4
  m round an opening narrower than itself.
- **Blocking:** a creature that covers less than 0.3 m in half a second is blocked. It looks for another way each second
  it stays so.
- **Failure:** a walk fails for a creature off the mesh or on a level without one, and where no way leads to the goal.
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

`PatrolRoutes::follow` starts a creature following a patrol, as X-Ray's `set_patrol_path` does; the action
`walk_patrol` calls it. The creature must be online, alive and not held, the patrol one of the played level's, and the
player is refused. Each refusal is a `PatrolError`.

- The walk starts at the nearest patrol point in a straight line.
- Within 0.1 m of a point, the next one is drawn by link weight from the game seed, the creature and the tick. The walk
  never turns straight back while another link leads on.
- At a dead end, `PatrolRouteType::Continue` walks back and `Stop` ends the walk. A point without links always ends it.
- The creature slows down only for the point its walk ends at.
- `PatrolRoutes::stop`, of the action `stop_patrol`, ends the walk where the creature stands, and leaves one that
  walks none as it is.

## Squads

A squad follows a patrol through its first member, the commander. Every other living, online, unheld member with
movement settings takes a formation slot in member order. The default `FormationType::Back` is X-Ray's `xr_patrol`
`back`: six slots on alternating sides behind the commander, each 1.2 m further back. Members past the last slot stand
still.

- Followers are sent to their slots each second, at the commander's speed, or at their own running speed while more than
  2 m farther from the commander than the slot. A slot past a wall or a ledge is held this side of it.
- A follower whose commander's route ends loses its slot and stands. A commander that dies hands its walk on to
  the next member, and the others form up behind that one. A commander only held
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

A creature's polygon of the mesh is looked up each tick from where it stands. Rows and saves hold positions alone, so
they stay good for whatever mesh is built from the same level.

The crate depends on the loop, the object registry, the world's stores, the contract, the world graph, the definition
loader and the navigation mesh, never on another system.

## Checks

Run `cargo test --locked -p xrf-game-navigation` from the repository root.

Tests also bound the work done, which is the same on every machine. `PathPlanner::step` and `GiveWayPlanner::step`
return their counts as `PathPlannerStats` and `GiveWayStats`, in no state, save or digest. A test plays a scene at two
sizes and checks that the work grows no faster than the crowd, and for a trip that it does not grow with the level.
