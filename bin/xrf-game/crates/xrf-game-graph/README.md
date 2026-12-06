# xrf-game-graph

The game graph (`CGameGraph`): a few thousand vertices over every level, joined by edges, which offline objects walk
while only the actor's level has its level graph loaded. `GameGraph::of_spawn` reads it once from the spawn's graph
chunk (`xrf-spawn`'s `SpawnGraphsChunk`). It never changes during a game, so systems share one copy.

- `GameVertexId` is X-Ray's 16-bit `_GRAPH_ID`, a vertex's index.
- `GameVertex` holds its position on its level (`level_point`) and in the combined game space (`game_point`), the level
  node under it, its terrain kind (four bytes matched against monster terrain masks), and its edges.
- `GameEdge` is an edge's target vertex and length.
- `get_distance` returns the straight-line distance between two vertices' game points, which the simulation uses to
  weigh targets (`utils.graph_distance`).

Cross tables, which map level nodes to vertices, are not kept because nothing offline needs them.

`GamePatrols::of_spawn` reads the spawn's patrol paths by name (`CPatrolPathStorage`), such as story squad spawn
points. A `GamePatrol` (`CPatrolPath`) holds its `GamePatrolPoint`s (position, level node, game vertex) in order and
each point's weighted `GamePatrolLink`s to the points walked to from it.

## Checks

Run `cargo test --locked -p xrf-game-graph` from the repository root.
