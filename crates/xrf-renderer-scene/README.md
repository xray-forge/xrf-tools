# xrf-renderer-scene

A level's content on the GPU, and the device it lives on. It draws nothing itself and holds no shader:
[xrf-renderer-features](../xrf-renderer-features/README.md) draws it, for the views of
[xrf-renderer](../xrf-renderer/README.md).

It is a part of the renderer, not a library of its own: an application uses `xrf-renderer`, and what this crate lists
changes with it.

## How it is organised

A module uses only itself and those below it, lowest first. A test in `xrf-testing` holds the order.

| Module     | Holds                                                                                                |
| ---------- | ---------------------------------------------------------------------------------------------------- |
| `context`  | The GPU device: its backend, requirements, native libraries, memory budget and loss                  |
| `frame`    | What a frame is drawn with: targets, readbacks, clocks, pacing and work spread over frames           |
| `lighting` | The arithmetic of light: colour spaces, the sun and its cascades, shadow tiles                       |
| `scene`    | The scene: a level's geometry, lights, grass, particles and weather, and the cache of their textures |

`LevelScene` is the scene's entry point. It takes the types that
[xrf-renderer-contract](../xrf-renderer-contract/README.md#what-a-scene-is-made-of) lists, and every view of the scene
shares it.

## Helper icons

The editor's helpers are drawn from one picture, `assets/helpers/icons.png`, made from `helper-icons/` by
`cargo make generate-helper-icons`.

## Features

| Feature    | Effect                                                                                          |
| ---------- | ----------------------------------------------------------------------------------------------- |
| `fixtures` | The GPU device, readbacks and scenes made in code that the tests of the renderer's crates share |

## Checks

Run `cargo test --locked -p xrf-renderer-scene`. Tests that draw open a device through `src/fixtures/test_context.rs`;
they skip with a message on a machine without one, or fail where `XRF_TEST_REQUIRE_GPU` is set.
