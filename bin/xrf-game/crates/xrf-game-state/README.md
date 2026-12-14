# xrf-game-state

The game's simulation, composed: the state every system steps, the commands that change it, the tick's phases, the
recording and replay of a session, the save codec, and a game opened from a tree's spawn. It builds and runs with no
window, renderer, world, level source, audio, overlay or UI, so a test or another binary can step a game, record it and
replay it without presentation.

## Parts

- **`GameState`** is the loop state: the world (objects, stores, random streams), the game's progress, the static data
  read once, the level played, the tick's channels, and the script hooks. `GameCommand` is everything that changes it,
  and `GameFrame` what a tick publishes for presentation to draw.
- **The phases** (`phase/`, named by `GameSystem`) run each tick in order: intake, think, act, resolve, simulate, the
  scripts' update, publish. Systems hand each other what a tick did only through the tick's channels.
- **Creatures** (`creature/`) are the intents and the attack controller; **hits** (`hit/`) adapt the creature crates to
  the bullets' targets and the health visuals; **scripts** (`script/`) are the resolved hooks, callbacks and the object
  API a script sees.
- **Time** (`time/`) is the game's clock, run by the ticks and set by `GameTimeCommand`.
- **Recording** (`record/`): `GameRecorder` writes a session's commands, digests and loads; `GameReplay` reads one back
  and `GameReplayCheck` compares each `GameStateDigest`, ending in a `GameReplayVerdict`.
- **Saves** (`save/`): `GameSaveContext` is the origin a session's saves name, `GameSaveSnapshot` the copy taken
  between ticks, `GameSaveLoad` the load that proves its digest (`GameSaveProof`), and the round trip that saves and
  loads a replay's state in place.
- **A game from a tree**: `GameHost` holds the tree, its configs and materials; `GameStart` reads a spawn's start;
  `GameSession` opens the state, its loop session and recording; `GameLevelLoader` builds a level's physics and map.

## Inputs

The binary hands in what needs presentation's crates to read: the start camera, the skeleton and shell sources a game's
hit boxes and shells read from (`xrf-game-body`'s `SkeletonSource`, `xrf-game-collision`'s `ShellSource`), the build
identity its saves name, and the thread pool it reads on. The crate reads no build identity of its own.

## Dependencies

The crate never names a window, input, renderer, world, level source, session cache, audio, overlay, UI, settings,
console or developer tools crate: not `wgpu`, `naga`, `sdl3`, `egui`, `cpal`, `xrf-audio`, `xrf-renderer*`,
`xrf-world`, `xrf-level-source`, `xrf-session`, `xrf-game-platform`, `xrf-game-overlay`, `xrf-game-ui`,
`xrf-game-settings`, `xrf-game-console`, `xrf-game-devtools` or `xrf-game-endpoint`. Its thread pool comes through
`xrf-job`.

## Fixtures

The `fixtures` feature builds `fixtures`: test games on a field of stalkers (flying, walking, on a patrol, in a squad,
over a travel graph), an armed game for combat, configs from text, the loop started over a game, the save context of a
test session with an explicit test build, and the helpers the game's tests share. Dependent crates' tests turn it on;
nothing in a normal build does. The recorder and save codec of a test session are the crate's own tests' alone
(`fixtures/fixture_recording.rs`), so the feature makes neither public.

## Checks

Run `cargo test --locked -p xrf-game-state` from the repository root. Its tests pin the state's digest: a fixed
flight's digest (`src/tests/game_state_digest.rs`), the recording tripwires (`src/tests/game_recording.rs`), the parts a
save names (`src/tests/game_state_archive.rs`), and saves loaded back in place (`src/tests/game_saved.rs`,
`src/tests/game_save_round_trip.rs`).
