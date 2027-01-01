# xrf-game-script

The simulation's side of scripts: the API a script sees, the hooks it can define, and the script data kept for each
object. No script runtime exists yet: Rust closures in a `ScriptModule` stand in for script functions.

Everything here runs in the tick, and what it changes is saved and replayed. Nothing here may serve a screen.

## Running scripts

- **`ScriptContext`** is all of the game a script can reach: the registry, the facts, the random streams, the script
  data, the bodies, inventories, effects, combat and patrols of creatures, and the definitions of all these. The game
  state lends them for one yield, so the crate never names the state or its stores. Making a creature takes more than
  that, such as characters and supplies, so the state does it as a `CreatureSpawner`.
- **`GameObjectApi`** is built from a context and handed to each script function (`&mut GameObjectApi`). Its methods are
  grouped by domain, `game_object_api_<domain>.rs`. A setter writes at once, so a script reads its own writes. A created
  item exists at once and is filled and brought online when the yield ends (`close`).
- **Runs** (`game_object_api_run.rs`, and `LogicStep` for rules) take the API by value and end its yield:
  `ask_before_hits`, `run_command`, `fire_all` and `update_binders`. A script holds the API by reference, so it cannot
  start one.

## Functions

Scripts and definitions call a native function by name. It is called on one object, its subject, or on none when it is
about the world, as `set_fact` is. `start_state_machine` and `in_state` take one only when the state machine they name
runs for a subject (`Subject = Option<ObjectId>`). A function is a struct of its parameters deriving `Definition`, so
their types, bounds and help are declared once, as a definition's fields are. It implements one trait, which decides
what it may do:

- **`GameCondition`** answers yes or no from a `GameQueryContext`, a read-only part of the game, and never draws.
- **`GameValueQuery`** answers a value from the same, or nothing when the subject has none.
- **`GameAction`** changes the game, or returns a `GameActionError`. Its own variants say what is wrong with the call:
  the action, its object or its parameters. Any other reason is the error of a domain, such as `CreatureError` or
  `FactError`, and a new action adds its reasons to that error. A rule, a script and a console command all run it:
  `GameObjectApi::run_command` takes a `GameActionCommand`, the call as a recording keeps it.

`GameFunctions::list` names them all, and the game's description lists them from it with `API_VERSION`. To add one,
write its file under `src/function/`, implement a trait with its `Subject`, and add it to the list. Native code calls
the same struct (`SetHealthAction { health: 0.5 }.run(api, id)`), so no function has a second implementation. Bounds are
checked where a call is read from text, not in a native call.

A condition written as text ([xrf-game-expression](../xrf-game-expression/README.md)) calls them through
`GameExpressionFunctions`, which reads the arguments into the function's struct once, with the bounds and references of
a definition's fields. `GameQueryContext` then answers each evaluation. A condition cannot call an action, or a query
whose value it cannot compare (`GameFunctionValue`): a text, which it could not check, or a position.

A definition calls an action as a record, `{ action = set_health, entity = guide, health = 0.5 }`, read into a
`GameActionCall`. The word of `action` picks the fields beside it: the parameters the action declares and, unless it is
about the world, the `entity` it is asked of. An action may refuse its own parameters by what the game declares
(`GameAction::find_problem`), as `set_fact` refuses a value its fact does not take, and it says what it needs the
definition it names to be (`GameAction::get_requirement`), by which a load warns of `give_item` of no item. An action
that names an entity that is not there does nothing, and the log tells of it once.

## Rules

A rule runs actions when something happens (`src/logic/`). It is a definition:

```ltx
[rule.robbery_repaid]
if = robbed and is_alive(guide)
once = true
do.1 = { action = set_fact, fact = robbed, value = false }
do.2 = { action = set_health, entity = guide, health = 1 }

[rule.medic_lost]
when.event = death
if = item_count(subject, medkit) > 0
do.1 = { action = set_fact, fact = medic_died }
```

- **When it runs.** Without `when`, each time its `if` becomes true, and at once if that is true as the game first has
  the rule. While it stays true the rule does not run again. It is evaluated as what it reads changes, and after the
  rule's own actions, so a rule that clears its fact is ready for the next tick. To repeat, say `when`:
  - `when.changed`, facts whose every change runs it while its `if` holds; the rest of the `if` only guards;
  - `when.event`;
  - `when.every`, in seconds of play, first after that time.
- **What tells of its changes** is a `WorldRead`: a fact, the state of a state machine (`in_state`), who carries how
  many of an item (`item_count`), who is inside a volume (`in_volume`) and which creatures are alive (`is_alive`). Each
  function says by `get_read` whether its answer is one of them, never changes (`entity`), or changes without telling
  (`health`). A rule or a transition that waits by an `if` with the last kind is refused, as it could miss its moment.
- **Its events** are the game's own, which script handlers hear too, by the same names, and those that definitions
  declare. The game's own come once each (`src/event/`):

  | Event                             | Happens when                                  | Also names |
  | --------------------------------- | --------------------------------------------- | ---------- |
  | `hit`                             | a creature is hit                             | `attacker` |
  | `death`                           | a creature dies                               | `killer`   |
  | `weapon_fired`, `weapon_jammed`   | a creature's weapon fires or jams             |            |
  | `item_added`, `item_removed`      | something comes to carry an item, or loses it | `item`     |
  | `volume_entered`, `volume_exited` | a creature crosses a volume's border          | `volume`   |
  | `jumped`, `landed`                | a creature jumps; a creature or a body lands  |            |
  | `hit_refused`                     | a script refuses a hit, which does no harm    | `attacker` |

  Who carries an item has it in a bag too, so a bag comes and goes with all in it, and a move between a bag and the pack
  is no event.

  Handlers of items and volumes run just before the rules, and the others right after the movement, the weapons or the
  health of the tick.

- **A definition declares an event** with the roles of the entities it concerns, and the action `emit_event` tells it:

  ```ltx
  [event.jup_b32.signal]
  roles = subject, scanner

  [rule.scanner_found]
  when.event = item_added
  if = item_count(subject, jup_b32_scanner_device) > 0
  do.1 = { action = emit_event, event = jup_b32.signal, roles.subject = subject, roles.scanner = item }
  ```

  It is heard on the next tick, and saved until then. A definition may not emit one of the game's own. A role may not
  have the name of a fact, nor be named `event` or `roles`, as a console line fills those arguments of `emit_event` by
  name. Three things are warnings: an event nothing emits, one nothing waits for, and a role that a listener names and
  no action fills. The action refuses to emit an event nothing waits for. `EventDefinitions` holds both sorts.

- **Events that never end.** Rules that always emit what the others of a round run at are refused at load. Where an `if`
  might end the round, nothing can tell before play: then at most `LogicEvent::MAX_EMITTED` events wait for the next
  tick, further actions emit none, and the log names the rule that ran last.

- **Whom an event concerns.** Its `if` and its actions name them by role, as in
  `if = subject == guide and killer == actor`: `subject` in each of the game's own, and those of the table. A rule that
  names a role its event does not have is refused, and no fact may have the name of one.
- **`LogicStep`** runs once a tick. It fixes what the tick woke first, then runs the rules one by one in name order,
  each evaluated on what those before it left, and after them the state machines. Two rules that wait for one fact, and
  each clear it, therefore give one reward.
- **A fact a rule sets** wakes rules on the next tick, never in the same one.
- **`RuleStates`** is saved: the rules the game has met, those that have run, and those whose `if` holds. A load runs
  nothing again, nor does a rule that ran before its definition gained `once`. A rule whose definition changed since the
  save, or that of a fact it reads, is evaluated once more: a corrected condition runs it, and one that held and still
  holds does not.
- **`LogicTrace`** keeps for tools, outside saves and digests, the latest runs of rules and state machines: what woke
  each, each term of its condition, and whether each action was done. For each rule and transition it also counts how
  often it was triggered, evaluated and fired (`LogicStats`), and keeps why the latest event did not fire it.
- **`LogicEvent`** is an event as the logic hears it: which one, and whom it concerns. The console may emit any
  (`action emit_event`), the game's own included, and handlers never hear it.

## State machines

A `state_machine` definition is something of the world that is in one state at a time, such as a quest or a door.

```ltx
[state_machine.jup_b32]
initial = offered
autostart = true
states.offered.transitions.carrying = { if = item_count(actor, jup_b32_scanner_device) > 0, to = carrying }
states.carrying.transitions.scanning = { if = in_volume(actor, jup_b32_sr_scanner_place_1), to = scanning }
states.scanning.enter.1 = { action = start_state_machine, state_machine = jup_b32.scanner_1 }
states.scanning.transitions.done = { if = in_state(jup_b32.scanner_1, ready), to = done }
states.done.final = true
```

- **What wakes a transition.** Without `when`, entering its state, then a change of what its `if` reads, as for a rule.
  Else `when.changed` or `when.event`, or `when.after` or `when.every`, both timed from entering the state. A state
  machine that waits costs nothing: transitions are found by what changed, and times wait, with those of rules, in one
  queue (`LogicTimers`).
- **Which is taken.** The first woken that holds, in the order written, those of the state before the shared
  `transitions`, which leave every state but final ones and the one each leads to. A higher `priority` goes before all
  others. The transition's `do` runs first, then the new state's `enter`. Each has a name, by which tools show it and a
  mod changes it.
- **Several events in a tick.** A state machine first takes what a condition or time woke, one transition at most. It
  then hears the tick's events one at a time, in the order told, each in the state the one before led to, as if each had
  a tick of its own: a creature hit and killed in one tick goes to `wounded` and on to `dead`. A `priority` therefore
  chooses among the transitions of one event, never between events. What the new state waits for by condition or time is
  looked at on the next tick, so none loops within one, and what reads a state never sees one passed within a tick. A
  state machine that a rule starts hears the events that the rule emits beside it.
- **What reads a state** (`in_state`) wakes on the next tick, as for a fact.
- **One definition for several entities.** With `subject = true` a state machine runs for an entity, and for any number
  at once, each in a state of its own:

  ```ltx
  [state_machine.guard]
  initial = calm
  subject = true
  states.calm.transitions.alarmed = { when.event = hit, to = alarmed, do.1 = { action = add_fact, fact = alarms } }
  states.alarmed.enter.1 = { action = set_fact, fact = last_alarmed, value = subject }
  states.alarmed.transitions.calm = { when.after = 30, to = calm }

  [rule.guard_armed]
  when.event = item_added
  if = item_count(subject, wpn_ak74) > 0
  do.1 = { action = start_state_machine, state_machine = guard, entity = subject }
  ```

  Its conditions and actions name that entity as `subject`, whatever woke them. An event with a `subject` wakes only the
  state machine of that one. So does a change of what a condition asks of `subject` alone, as by `is_alive(subject)`; a
  subject that is no creature, such as a bag, hears each change of an item it counts. Any other event or change wakes
  all. `in_state(last_alarmed, guard, calm)` asks for the state of one. It ends as its entity leaves the game, which
  wakes what reads its state; death does not end it.

- **Starting.** With the game (`autostart`), or by the action `start_state_machine`, on the next tick. One that runs is
  left alone, a finished one starts again.
- **`WorldStateMachines`** is saved: the state of each by name and subject, and the tick it was entered. A load that no
  longer finds the state, or whose state machine gained or lost its subject, drops the row and says so. One whose
  definition changed has its transitions evaluated once more, so a time that was shortened and has passed is due at
  once.
- **Refused at load:** a state that is not there, a transition out of a final state, one that would be evaluated only
  once with nothing to fall back on, states that pass to each other without waiting, an entity its event does not have,
  and a subject left out where one is needed, or given where none is. A state nothing leads to, one nothing leaves that
  is not final, a transition another is always taken before, be it a shared one or a shorter `after`, and a state
  machine nothing starts are warnings.

## Handlers

A script handles an event by a function with a name of its own (`src/handler/`). A `ScriptModule` holds what the scripts
of one mod define, and `ScriptHooks::resolve` joins the modules once at the game's start, in load order:

```rust
use std::sync::Arc;

use xrf_game_script::{HandlerAnswer, ScriptModule};

let mut module = ScriptModule::new("harder_nights");

module.add_before_hit_handler("helmet_deflects", Arc::new(|game, hit| {
  hit.power *= 0.5;

  Ok(HandlerAnswer::Continue)
}));
module.add_handler("count_deaths", "death", Arc::new(|game, creature, event| Ok(())));
```

- **Any number of handlers** may share an event. They run in load order, and in the order added within a module.
- **After an event** (`EventHandler`) a handler is told what happened, and may change the game.
- **Before a hit** (`BeforeHitHandler`) a handler may change the hit or refuse it. Each sees the hit as the one before
  it left it, and the first refusal ends the questions: the creature takes nothing, and `hit_refused` names the handler.
  Such a handler only reads the game (`GameReadApi`), since a later one may still refuse. No other event has this stage.
- **A handler that fails** changes nothing of the hit it was asked about, and the others still run. The log is told of
  its first failure.
- **A name is taken once.** A second handler of a name, or a second binder class of one, ends the start of the game with
  an error. To change a handler defined before, override it: `override_handler` is given the function it replaces, which
  it may call, and runs in its place.
- **`HandlerTrace`** counts the calls, refusals and failures of each, outside saves and digests. The console's
  `handlers` lists them in call order, with the modules that made each.

The systems' own hooks stay in their crates, and `ResolvedHooks` in [xrf-game-state](../xrf-game-state/README.md) joins
both.

### Handlers of one object

`add_object_handler` and `add_object_before_hit_handler` add a handler that no object has at first. A script subscribes
an object to it by name during play, as a quest does that waits for the death of one stalker:

```rust
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_game_script::{GameObjectApi, ScriptModule};

let mut module = ScriptModule::new("bounty");

module.add_object_handler("target_died", "death", Arc::new(|game, target, event| Ok(())));

fn take_bounty(game: &mut GameObjectApi<'_>, target: ObjectId) -> XrfResult<()> {
  game.subscribe(target, "target_died")
}
```

- **They are called before the global ones**, in load order among themselves, whatever order an object was subscribed
  in.
- **A save keeps the subscription by name** (`HandlerSubscriptions`), until `unsubscribe` or the end of the object. A
  load drops one whose handler no script defines any more, with a note.
- **A subscription that could never be heard is an error**: of an object that does not exist, or to a handler that is
  unknown or global.

## Saved data

- **`ScriptStores`** holds, per object, its binder, its named values and the handlers subscribed to it. Every row is
  saved. Rows survive the object going offline, as a server object keeps its script data, and end with the object.
- **`ScriptBinder`** is the class a script bound to an object (`object_binder`) and the bytes its `save` wrote at the
  last save. A replay digest reads those bytes and never calls `save`.
- **`NamedStore`** holds values mods keep on an object by name (`ScriptValue`): bool, number, string, object id, vector,
  or a table ordered by key, so saves always read them in one order.
- **`HandlerSubscriptions`** holds the names of the handlers an object is subscribed to, not their functions.

## Checks

Run `cargo test --locked -p xrf-game-script -p xrf-game-state` from the repository root. The state's
`src/tests/game_scripts.rs` runs handlers and binders in a whole game.
