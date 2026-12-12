# xrf-game-console

The game console: commands and variables run by typed lines, as in X-Ray's console. The overlay's console drawer and
the bridge's `game_console` tool use the same registry, so an agent does exactly what a player types.

## Registry

`ConsoleRegistry<F>` holds commands over contexts of family `F`.

- `ConsoleFamily::Context<'a>` is the program state borrowed for `'a`, so the program lends its state for one line at a
  time and the registry keeps none. A context that owns its variables is its own family: `type Context<'a> = Self`.
- `ConsoleCommand::new` takes a name, usage, help text and a `ConsoleRun` closure. Closures must name the context type
  in full, such as `|state: &mut GameConsoleState<'_>, _|`, because they work for every borrow.
- `register` is the hook point where systems, and later scripts, add commands. Registering an existing name, including
  `help` and `list`, overrides it and logs once.
- `execute(context, line)` runs a `ConsoleLine`: a command by name, a variable name to show it, or a name and value to
  set it. `help` lists commands and `list [part]` lists variables. Unknown names fail with suggested variables.
- `help <name>` shows a command's usage and argument values, a variable's value and description
  (`ConsoleContext::describe_variable`), or a group's size. Unknown names get the three nearest names by edit distance.
- `complete(context, line)` returns a `ConsoleCompletion` as Tab does: the line extended to the choices' common prefix,
  and `ConsoleChoice`s up to their next dot with hints. For example, `view.s` offers `view.shadows.` (16 variables),
  `view.sun_shafts.` and `view.sun_tint` (= 0.0).
- After the name, words complete from the command's `ConsoleArgument` values at that position, added with
  `with_argument` from the list the command parses. `help` completes names. Help, completion and parsing therefore
  share one list.

## Context and answers

- `ConsoleContext` provides the variables (`ConsoleVariable`: name and text value) and sets them. The game's variables
  are its settings by dotted path.
- `ConsoleAnswer` holds the shown lines and whether the line failed, which the bridge reports as an error.
- Commands answer with a `ConsoleReply`: `Now`, or `Later` with a `Pending<ConsoleAnswer>` (`ConsoleReply::later`) that
  the caller polls with `try_answer(now)` and never waits on. A reply that can never come answers
  `ConsoleReply::LOST`; one past its deadline answers the deadline's reason. Commands returning a `ConsoleAnswer` count
  as `Now`.
- `Pending<T>` is the game's general "asked another thread, answered later": a receiver, a mapping of its single reply,
  a lost reason, and an optional deadline (`until`), polled with `try_take(now)`. It lives here, the lowest crate the
  game and console share. Loop reads, bridge captures and inspector picks use it too.

## In the game

The crate depends only on the `log` facade. The game builds the registry and lends it, per line, a context with the
settings store, the running loop and the reply targets. Each system registers its commands through one registrar in
`game/src/console/commands/` (`GamePlayCommands`, `GameSettingsCommands`, `GameMovementCommands`, `GameAlifeCommands`,
`GameWeatherCommands`). Commands change systems only by sending a `GameCommand` through the loop, so changes are
recorded, and read them only through loop reads between ticks (`GameRead`, `game/src/read/`).

## Checks

Run `cargo test --locked -p xrf-game-console` from the repository root.
