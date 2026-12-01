# xrf-game-console

The game's console: the commands and variables a line typed runs, as X-Ray's console runs them. The developer layer's
drawer and the bridge's `game_console` tool enter lines through the same registry, so an agent does what a player
types.

- `ConsoleRegistry<F>` holds the commands (`ConsoleCommand::new`: a name, how it is written, what it does, and the
  closure that runs it, `ConsoleRun`) over the contexts of a family `F` (`ConsoleFamily`: `Context<'a>` is the
  program's state borrowed for `'a`, so the program lends its console what it owns for one line at a time and the
  registry keeps none; a context that owns its variables is its own family, `type Context<'a> = Self`). A command is
  higher-ranked over the borrow, so its closure names the context's type in full (`|state: &mut GameConsoleState<'_>,
  _|`); one that leaves it unnamed does not infer. `register` is its hook point: a system, and later a script, adds a
  command there, the closure carrying what it needs, and one registered under a name already taken, `help` and `list`
  included, overrides it, which it logs once. `execute(context, line)` runs a line
  (`ConsoleLine`: a name, then what follows it): a command by its name; a variable's name alone shows it, with a value
  sets it; `help` lists the commands and `list [part]` the variables. An unknown name fails, suggesting variables
  whose name holds it. `help <name>` says how a command is written with the values each of its words takes, a
  variable's value with what the context knows of it (`ConsoleContext::describe_variable`), or a group's count, and
  refuses a name that is none, offering the three nearest by edit distance. `complete(context, line)` gives what a line
  may become (`ConsoleCompletion`): the name typed completed as far as every name it may still be shares, a space after
  one that is whole, as Tab completes it, and the choices left (`ConsoleChoice`, with the line taking it makes), each to
  its next dot with a hint, as a suggestion list shows them: `view.s` offers `view.shadows.` (16 variables),
  `view.sun_shafts.` and `view.sun_tint` (= 0.0). Past the name a word completes by the same rule from the values of
  the command's argument in that place (`ConsoleArgument`, a name and its `ConsoleValue`s, added to a command by
  `with_argument` from the list it parses the word by), and `help`'s word from the names again, so help, completion
  and the command take one list.
- `ConsoleContext` is what the context gives the registry: its variables (`ConsoleVariable`, a name and a value as
  text) and how one is set. The game's variables are its settings, by their dotted paths.
- `ConsoleAnswer` is what a line answers: the lines shown, and whether it failed, which the bridge reports as an error.
  A command answers with a `ConsoleReply`: `Now`, or `Later` with a `Pending<ConsoleAnswer>` (`ConsoleReply::later`),
  a channel the asked thing replies on and a function describing the reply as lines, which whoever ran the line polls
  (`ConsoleReply::try_answer(now)`) and never waits on; a reply that can never come answers `ConsoleReply::LOST`, and
  one past a deadline its runner set answers that deadline's reason. A command written to answer a `ConsoleAnswer` is
  taken as `Now`. `help`, `list` and the variables answer at once; `help` and completion show a command that answers
  later as any other.
- `Pending<T>` is every "asked another thread, answered later" of the game: a receiver, a mapping of its one reply to
  the asker's answer, a reason it answers once nothing can reply, and an optional deadline with its own reason
  (`until`), polled by `try_take(now)`. It lives here, the lowest crate the game and the console share, so neither
  depends on the other for it; the game's reads of the loop, the bridge's captures and the inspector's pick use it too.

It depends on nothing of the game but the `log` facade: the game builds its registry and lends it its context, the
settings store play owns, the running game's loop and where a line's asks go, for each line. The game's own commands
are put in by one registrar a system (`game/src/console/commands/`: `GamePlayCommands`, `GameSettingsCommands`,
`GameMovementCommands`, `GameAlifeCommands`, `GameWeatherCommands`), each `register(&mut registry)` called as the game's console is made. They
change a system only by sending its `GameCommand` through the game loop, so the change is recorded, and read one only
by a read the loop runs between ticks (the game's `GameRead`, `game/src/read/`), so the console knows no system.

## Checks

Run `cargo test --locked -p xrf-game-console` from the repository root.
