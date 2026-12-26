# xrf-game-console

The game console: commands and variables run from typed lines, as in X-Ray. The console drawer and the bridge's
`game_console` tool use the same registry, so an agent does exactly what a player types.

## Registry

`ConsoleRegistry<F>` holds commands that run over a context of family `F`.

- **Context.** `ConsoleFamily::Context<'a>` is program state borrowed for one line, so the registry keeps none. A
  context that owns its variables can be its own family: `type Context<'a> = Self`.
- **Declared commands.** `ConsoleCommand::of::<C>()` builds a command from a unit struct that implements
  `CommandDeclaration` and `ConsoleDeclaration<F>` from [xrf-game-command](../xrf-game-command/README.md). The
  signature gives the name, usage, help, listed values and availability. The registry parses a line's words into typed
  arguments before `run`, and a refused line answers with the command model's message.
- **Listing.** `list_commands` returns the registered commands. `find_availability(line)` returns the availability of
  the command a line runs. `list_infos` returns a `ConsoleCommandInfo` for every command, including the built-in `help`:
  its signature, and its answer schema when it was registered with `ConsoleCommand::answering::<C>()`. The game
  describes its console from this list.
- **Development gate.** `ConsoleContext::is_development` says whether the run is a development run. Outside one, a
  `Development` command is refused before any word is parsed: `'give' is a development command; this run started
without --development`. A typed line, a key binding, a menu and a call by values are refused alike. There, `help`
  marks each development command `(development)` after its usage, and `help <command>` adds the refusal sentence.
- **Groups.** A declaration's `GROUP` names the command `<group> <verb>`, such as `time factor`. Commands that share a
  first word form a group. A lone command named by the group word, such as `time [hh:mm]`, runs when the second word is
  not a verb. A group without one answers its bare name with its verbs.
- **Verb suggestions.** When the group's own command refuses the words at once and the first word is close to a verb,
  the refusal suggests the verb: `'3' is past what time takes; did you mean 'time factor'?`. Close means one edit for
  verbs of up to 4 letters and two edits for longer ones; swapping two neighbouring letters counts as one edit.
- **Registering.** `register` adds a command. Registering an existing name, including `help`, overrides it and logs
  once. `extend` adds every command of another registry the same way, and the added command wins an override.
- **Wrapping.** A family whose context wraps an inner family's context implements `ConsoleWraps<Inner>` (`get_inner`).
  `ConsoleRegistry::wrap` then runs the inner registry's commands in the inner context, which also supplies the
  development gate and supplied lists. `help` and completion read the outer context, which must answer as the inner one
  does.
- **Running.** `execute(context, line)` runs a command or a group verb by name, shows a variable by name, or sets a
  variable from a name and value. An unknown name fails with suggestions. `execute_values(context, name, values)` runs
  a command, or a verb by its full name, with `CommandValues` instead of a line.
- **Help.** `help` lists commands and lists each group once, with its verbs indented under it. `help <name>` shows one
  of these:
  - a command's or verb's usage and argument values;
  - a group's lines, with the context's description of a group of variables of the same name (`view` beside `view.`);
  - a variable's value and description;
  - the context's description of a group of variables.

  An unknown name lists the three nearest names by edit distance.

- **Completion.** `complete(context, line)` works like Tab: it extends the line to the choices' common prefix and lists
  the choices up to their next dot, with hints. A group's name is offered once, then its verbs. For example, `view.s`
  offers `view.shadows.` (16 variables), `view.sun_shafts.` and `view.sun_tint` (= 0.0).
- **Arguments.** After the command name, words complete from each `ConsoleArgument`'s values. Switch and choice values
  come from the signature. `with_argument` adds hints, such as `draw`'s kinds with their titles.
- **Supplied lists.** An argument declared as supplied, such as `travel`'s `levels` or `bind`'s `actions`, takes the
  values the context lists under that name through `ConsoleContext::list_supplied`. Completion offers them with hints,
  `help <command>` lists them (`level: zaton, jupiter`), and a refusal names them. When the context lists none, for
  example before a game is played, help names the list (`level: one of the levels, none listed now`) and the word passes
  through for the command to check.
- **Case.** A typed word for a switch, a choice or a supplied list matches in any ASCII case and is stored as declared,
  so `draw SQUADS` works. Values from `execute_values` must match exactly.

## Answers

- `ConsoleContext` lists and sets variables (`ConsoleVariable`: a name and a text value). The game's variables are its
  settings by dotted path.
- `ConsoleAnswer` holds the lines shown and whether the line failed, which the bridge reports as an error. A
  `CommandAnswering` command also sets a typed answer with `answer::<C>`. The console never shows it, and the bridge
  passes it to the agent as structured content.
- A command returns a `ConsoleReply`: `Now`, or `Later` with a `Pending<ConsoleAnswer>` that the caller polls with
  `try_answer(now)` and never blocks on. A reply that can never arrive fails with `ConsoleReply::LOST`, and one past its
  deadline with the deadline's reason. A returned `ConsoleAnswer` converts to `Now`.
- `Pending<T>` serves any answer requested from another thread: a receiver, a mapping of its single reply, a reason for
  a lost reply, and an optional deadline, polled with `try_take(now)`.

## In the game

The command model, `xrf-game-command`, is the only game crate this one depends on. The game builds the registry and
lends it, per line, a context with the settings store, the running loop and the reply targets. Each area registers its
commands through one registrar in `src/console/commands/` of `xrf-game-presentation`.

Commands change the game only by sending a `GameCommand` through the loop, so every change is recorded, and read it only
through loop reads between ticks. A control names the creature the command reads. When it names none, the command reads
the player from the latest frame.

## Checks

Run `cargo test --locked -p xrf-game-console` from the repository root.
