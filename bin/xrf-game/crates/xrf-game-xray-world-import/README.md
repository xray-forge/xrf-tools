# xrf-game-xray-world-import

Reads the ground of a level from X-Ray's AI map into the game's own model. The model takes its shape from what the game
needs, never from the file, so a reader of another format can stand in for this crate without a change to the game.

`XrayWorldImport::read_ai_map` takes the bytes of a level's AI map and returns a `WalkableHeightfield`, which
`xrf-navigation-mesh` builds the level's navigation mesh from. Only the ground's height and the links between nodes are
kept, not cover and light. A map with a link to a node that is not beside its own is refused.

## Checks

Run `cargo test --locked -p xrf-game-xray-world-import` from the repository root.
