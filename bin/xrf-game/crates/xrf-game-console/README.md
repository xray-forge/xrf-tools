# xrf-game-console

The game console: commands and variables run from typed lines, as in X-Ray. The console drawer and the bridge's
`game_console` tool use the same registry, so an agent does exactly what a player types.

## Registry

`ConsoleRegistry<F>` holds commands that run over a context of family `F`.

- **Context.** `ConsoleFamily::Context<'a>` is program state borrowed for one line, so the registry keeps none. A
  context that owns its variables can be its own family: `type Context<'a> = Self`.
- **Declared commands.** `ConsoleCommand::of::<C>()` makes a command of a unit struct implementing
  [xrf-game-command](../xrf-game-command/README.md)'s `CommandDeclaration` and `ConsoleDeclaration<F>`: its
  name, usage, help, listed values and availability come from its signature, a line's words are read into its typed
  arguments before its `run`, and a refused line answers the model's words. Every command is declared:
  `list_commands` lists each with its availability and the remote call agents reach it by where it is exposed (`exposure`),
  `find_availability(line)` says which runs hold the command a line runs, and `list_infos` gives every command a line
  runs, the built-in `help` among them, as declared (`ConsoleCommandInfo`: its signature and its answer's schema, where
  it was registered with `ConsoleCommand::answering::<C>()`), which the game describes its console from.
- **The development gate.** `ConsoleContext::is_development` says whether the run is a development one. A
  `Development` command is refused in any other before a word is read (`'give' is a development command; this run
  started without --development`): `of` and `answering` wrap both handlers, so a line, a key, a menu and a call by
  values are held alike. `help` there lists every command, each development one marked `(development)` after its usage,
  as Source lists a cheat with `sv_cheats` off, and `help <command>` adds the refusal's sentence; a development run's
  help shows no mark.
- **Groups.** A declaration's `GROUP` names it `<group> <verb>` (`time factor`): the commands sharing a first word are
  a group, and a lone command named by that word is the group's own (`time [hh:mm]`), run where the second word is no
  verb; where it refuses such words at once and the first is within an edit or two of a verb (one for verbs of four
  letters or fewer; two neighbouring letters swapped are one), the refusal suggests it (`'3' is past what time takes;
did you mean 'time factor'?`), as cargo and git do; a word far from every verb is refused alone. A group with none
  answers its name alone with its verbs.
- **Registering.** `register` adds a command. Registering an existing name, including `help`, overrides it and logs
  once. `extend` adds another registry's commands as `register` adds each, the added one kept on an override.
- **Wrapping.** A family whose context wraps an inner family's implements `ConsoleWraps<Inner>` (`get_inner`), and
  `ConsoleRegistry::wrap` runs the inner registry's commands in it: each runs in the inner context, its gate and
  supplied lists read from there. `help` and completion read the outer context, which answers as the inner one does.
- **Running.** `execute(context, line)` runs a group's verb or a command by name, shows a variable by name, or sets a
  variable from a name and value. An unknown name fails with suggestions. `execute_values(context, name, values)` runs
  a command, a verb by its whole name, with `CommandValues`, no line between.
- **Help.** `help`, declared as `ConsoleHelpCommand` (`Release`) and run by the registry, lists commands, a group once
  with its verbs indented under it. `help <name>` shows a command's or a verb's usage and argument values, a group's
  lines, a variable's value and description, or what the context says of a group of variables. An unknown name lists
  the three nearest by edit distance, and `help <group>` of a group sharing its name with a group of variables (`view`
  beside `view.`) adds what the context says of them.
- **Completion.** `complete(context, line)` works like Tab: it extends the line to the choices' common prefix and lists
  the choices up to their next dot, with hints; a group's name is offered once, then its verbs. For example, `view.s`
  offers `view.shadows.` (16 variables), `view.sun_shafts.` and `view.sun_tint` (= 0.0).
- **Arguments.** After the command name, words complete from each `ConsoleArgument`'s values: a switch's and a
  choice's from the signature, hints added with `with_argument` (`draw`'s kinds with their titles).
- **Supplied lists.** An argument the model declares supplied (`travel`'s `levels`, `bind`'s `actions`) takes the
  values the context lists by that name, with hints, through its one hook, `ConsoleContext::list_supplied`: completion
  offers them, `help <command>` lists them (`level: zaton, jupiter`), and a line's word is held to them in any case and
  refused naming them; values from `execute_values` are held exactly. Listing none now (no game played), help names
  the list (`level: one of the levels, none listed now`) and the word is taken as given, for its command to check.
- **Case.** A line's word for a switch, a choice or a supplied list is read in any ASCII case and held as declared
  (`draw SQUADS`), as consoles read it; JSON values are exact.

## Answers

- `ConsoleContext` lists and sets variables (`ConsoleVariable`: a name and a text value). The game's variables are its
  settings by dotted path.
- `ConsoleAnswer` holds the lines shown, whether the line failed, which the bridge reports as an error, and a
  command's typed answer (`answer::<C>`, a `CommandAnswering` command's), which the console never shows and the bridge
  gives an agent as structured content.
- A command answers with a `ConsoleReply`: `Now`, or `Later` with a `Pending<ConsoleAnswer>` that the caller polls with
  `try_answer(now)` and never blocks on. A reply that can never arrive answers `ConsoleReply::LOST`; one past its
  deadline answers with the deadline's reason. A command that returns a `ConsoleAnswer` counts as `Now`.
- `Pending<T>` is the game's general "asked another thread, answer later": a receiver, a mapping of its single reply, a
  reason for a lost reply, and an optional deadline, polled with `try_take(now)`. Loop reads, bridge captures and
  inspector picks use it too.

## In the game

The crate depends only on the `log` facade and the command model, `xrf-game-command`. The game builds the registry and
lends it, per line, a context with the settings store, the running loop and the reply targets. Each area registers its
commands through one registrar in `src/console/commands/` of `xrf-game-presentation`.

Commands change the game only by sending a `GameCommand` through the loop, so every change is recorded, and read it only
through loop reads between ticks. A control names the creature the command reads, the player's from the latest frame
when it names none.

## Checks

Run `cargo test --locked -p xrf-game-console` from the repository root.
