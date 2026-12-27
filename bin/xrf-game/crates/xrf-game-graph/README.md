# xrf-game-graph

The game graph (X-Ray's `CGameGraph`) and the spawn's patrol paths. Both are read once from the spawn file and never
change during a game, so systems share one copy.

## Game graph

The game graph is a few thousand vertices across all levels, joined by edges. Offline objects walk it, since only the
actor's level has its detailed level graph loaded. `GameGraph::of_spawn` reads it from the spawn's graph chunk.

- Vertices are named by `xrf-spawn`'s `GameVertexId` (X-Ray's `_GRAPH_ID`), a vertex's index.
- `GameVertex` holds its position on its level (`level_point`) and in the combined game space (`game_point`), the level
  node under it, its terrain kind (four bytes matched against monster terrain masks), and its edges.
- `GameEdge` is an edge's target vertex and length.
- `get_distance` returns the straight-line distance between two vertices' game points, which the simulation uses to
  weigh targets.
- `find_level_arrival` returns the vertex where a jump to another level arrives, and `find_level_distances` the levels in
  reach of a vertex.

Cross tables, which map level nodes to vertices, are not kept, since offline objects do not need them.

## Patrols

`GamePatrols::of_spawn` reads the spawn's patrol paths by name, such as story squad spawn points. A `GamePatrol` holds
its points in order (position, level node, game vertex), and each point's weighted links to the points reachable from
it.

## Checks

Run `cargo test --locked -p xrf-game-graph` from the repository root.
