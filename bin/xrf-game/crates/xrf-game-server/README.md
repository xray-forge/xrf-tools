# xrf-game-server

The simulation's side of the game with no window, as X-Ray's in-process `xrServer` is to its client: nothing here is
networked. It holds the server's console family (`GameServerFamily`, its line `GameServerLine`: the running game's loop
and A-Life history (`GameServerGame`), the run's level, whether a game is played and its game graph's levels as play
tells them, the logger's levels and the effects its lines ask of play, `GameServerEffect`) with the commands of play
(start, stop, quit, travel, status, hooks), the rules, saves, the loop's pace, game time, the state's check, the log,
A-Life, inventories, weapons, movement and patrols, which presentation wraps into its own console
(`GameServerCommands::create`) and whose effects it applies once a line ran; the asks and answers of the save commands
(`save/`); the reads of the running game the console, the panels and the bridge ask (`GameRead`, the reads of A-Life,
objects, finds, inventories, weapons, patrols, hooks, the rules and the state's archive, and `GamePanelRead`); and the
A-Life history play keeps from the events it takes (`GameAlifeHistory`). It names the simulation's crates and the
state, never a window, presentation, the tools, the control endpoint's wire or the game's root, as its tier says
([crate tiers](../../README.md#how-it-fits-together)).

## Parts

| Module     | Holds                                                                                                      |
| ---------- | ---------------------------------------------------------------------------------------------------------- |
| `console/` | The server's console family and line, the running game and pace lent to it, its effects and its commands.  |
| `read/`    | Reads of the running game asked between two ticks, their reports, the panels' read and the A-Life history. |
| `save/`    | The save commands' asks and answers, and how a listed save is told to a person.                            |

Every item is `pub(crate)` unless presentation, `xrf-game-tools`, the root or their tests need it; those are `pub` and
re-exported at the crate root (`GameRead`, `GamePanelRead`, `GameAlifeHistory`, the console family, line and effects,
the commands whose lines presentation, the tools and the root build, the save asks and answers presentation applies,
and the reads and reports they name).
A read's console lines are its own (`GameRead::describe`); the weapon report names a fire mode as the HUD shows it
(`GameWeaponReport::format_fire_mode`).

## Checks

Run `cargo test --locked -p xrf-game-server` from the repository root. Its tests run each read over a test game from
`xrf-game-state`'s fixtures; tests of a read or a command through the console stay with the console's commands in
presentation.
