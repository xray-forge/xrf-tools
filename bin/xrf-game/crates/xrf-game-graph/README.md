# xrf-game-graph

The world graph (X-Ray's `CGameGraph`), built once at a new game, and the patrol paths, read with each level. Neither
changes in play, so systems share one copy. Definitions give the patrols of each level, and the levels whose own graphs
make the world's.

## World graph

The world graph is a few thousand vertices across all levels, joined by edges. Offline objects walk it, since only the
actor's level has its navigation mesh loaded.

- `WorldGraphBuilder` takes levels, vertices and one-way edges from any source, and `build` checks them: levels that
  share a name, a vertex on an unknown level or at no finite place, and an edge to an unknown vertex or of no finite
  length are refused.
- `LevelGraph` is the part on one level, as the level's built file holds it (`encode`, `decode`). It names no other
  level. `WorldGraphBuilder::add_level_graph` counts its vertices on after those of the levels before it, and refuses an
  edge past them.
- `LevelId` names a level by its place in the order added, together with a hash of the level's name. A save holds the
  name, so levels may come in another order when it is read.
- `GraphVertexId` names a vertex by its place in the order added. A save holds that number, and the graph's fingerprint
  of each level tells a load whether the level's vertices changed since.
- `GraphVertex` holds its position on its level (`level_point`) and in the combined game space (`game_point`), and its
  terrain kind (four bytes matched against monster terrain masks).
- `GraphEdge` is an edge's target vertex and length.
- `get_fingerprint` hashes the whole graph, by which a recording is held to the world it was made in. What stands on the
  graph, such as placements and patrols, is not in it: a change of theirs shows in the state's digests.
- `get_distance` returns the straight-line distance between two vertices' game points, which the simulation uses to
  weigh targets.
- `find_level_arrival` returns the vertex where a jump to another level arrives, and `find_level_distances` the levels
  in reach of a vertex.

## Patrols

`GamePatrols` holds the patrol paths of one level by name, such as story squad spawn points; another level may use the
same names. A `GamePatrol` holds its points in order, and each point's weighted links to the points reachable from it. A
point has the name that scripts read its instructions from and the flags that pair it with points of another patrol, and
nothing reads them yet.

`GamePatrolBuilder` takes the points and links, and `GamePatrols::add` checks them: a name already taken, a link to or
from a point the patrol lacks, a point at no finite place, and a weight that is negative or not finite are refused.

## Checks

Run `cargo test --locked -p xrf-game-graph` from the repository root.
