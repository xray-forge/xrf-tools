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
write its file under `src/function/`, implement a trait with its `Subject` and the `SUBJECT_TYPE` of the objects it
takes, and add it to the list. Native code calls the same struct (`SetHealthAction { health: 0.5 }.run(api, id)`), so no
function has a second implementation. Bounds are checked where a call is read from text, not in a native call.

A condition written as text ([xrf-game-expression](../xrf-game-expression/README.md)) calls them through
`GameExpressionFunctions`, which reads the arguments into the function's struct once, with the bounds and references of
a definition's fields. `GameQueryContext` then answers each evaluation. A condition cannot call an action, or a query
whose value it cannot compare (`GameFunctionValue`): a text, which it could not check, or a position.

A definition calls an action too: `set_health(fact.guide, 0.5)`. An object the action needs comes first, one it may have
is given by name (`start_state_machine(guard, object = event.subject)`), and the parameters it declares follow in their
order or by name. [xrf-definition](../../../../crates/xrf-definition/README.md) turns the call into the record
`{ action = set_health, object = fact.guide, health = 0.5 }` as it loads, so a patch may set `do.1.health`, and
`GameActionCall` is read from that. An action may refuse its own parameters by what the game declares
(`GameAction::find_problem`), as `set_fact` refuses a value its fact does not take, and it says what it needs the
definition it names to be (`GameAction::get_requirement`), by which a load warns of `give_item` of no item. An action
that names an object that is not there, or reads a value that is none, does nothing, and the log tells of it once.

A number, a boolean or a definition among the parameters may be read too, as in `give_money(event.killer, fact.price)`.
Such a call keeps what it reads, and its parameters are read again with the values as it runs (`ReadAction`), by the
same bounds as written ones. `set_fact`, `emit_event` and `start_quest` keep their values themselves (`DeclaredValue`),
as what they set tells the type.

## Rules

A rule runs actions when something happens (`src/logic/`). It is a definition:

```ltx
[rule.robbery_repaid]
if = fact.robbed and is_alive(fact.guide)
once = true
do = set_fact(robbed, false), set_health(fact.guide, 1)

[rule.medic_lost]
on = death
if = item_count(event.subject, medkit) > 0
do = set_fact(medic_died)
```

- **When it runs.** Without a trigger, each time its `if` becomes true, and at once if that is true as the game first
  has the rule. While it stays true the rule does not run again. It is evaluated as what it reads changes, and after the
  rule's own actions, so a rule that clears its fact is ready for the next tick. To repeat, name one of these:
  - `changed`, facts whose every change runs it while its `if` holds; the rest of the `if` only guards;
  - `on`, an event;
  - `every`, in seconds of play, first after that time;
  - `every_game`, in seconds of the game's clock, counted from the start of the game. Time that jumps ahead runs it once
    however much it passes.
- **What tells of its changes** is a `WorldRead`: a fact, the state of a state machine (`in_state`), who carries how
  many of an item (`item_count`), who has how much money (`money`), who is inside a volume (`in_volume`) and which
  creatures are alive (`is_alive`). Each function says by `get_read` whether its answer is one of them, never changes
  (`entity`), or changes without telling (`health`). A rule or a transition that waits by an `if` with the last kind is
  refused, as it could miss its moment.
- **Its events** are the game's own, which script handlers hear too, by the same names, and those that definitions
  declare. The game's own come once each (`src/event/`):

  | Event                             | Happens when                                  | Tells beside its `subject`               |
  | --------------------------------- | --------------------------------------------- | ---------------------------------------- |
  | `hit`                             | a creature is hit                             | `attacker`, `amount`, `bone`             |
  | `death`                           | a creature dies                               | `killer`                                 |
  | `weapon_fired`, `weapon_jammed`   | a creature's weapon fires or jams             | `weapon`, and the `rounds` left if fired |
  | `item_added`, `item_removed`      | something comes to carry an item, or loses it | `item`                                   |
  | `volume_entered`, `volume_exited` | a creature crosses a volume's border          | `volume`                                 |
  | `jumped`, `landed`                | a creature jumps; a creature or a body lands  | `speed`, if it lands                     |
  | `hit_refused`                     | a script refuses a hit, which does no harm    | as for `hit`, and the `handler` it was   |

  Who carries an item has it in a bag too, so a bag comes and goes with all in it, and a move between a bag and the pack
  is no event.

  Handlers of items and volumes run just before the rules, and the others right after the movement, the weapons or the
  health of the tick.

- **A definition declares an event** with the fields it tells, and the action `emit_event` tells it:

  ```ltx
  [event.jup_b32.signal]
  fields = { subject = object, scanner = object, finder = ?object }

  [rule.scanner_found]
  on = item_added
  if = item_count(event.subject, jup_b32_scanner_device) > 0
  do = emit_event(jup_b32.signal, subject = event.subject, scanner = event.item)
  ```

  A field is an `object`, a `number`, a `text` or a `boolean`, and a `?` before the type makes it optional. Conditions
  read all but texts, which are for scripts. `subject` is whom or what the event is about, always an object. A field may
  not be named `event`, `fields` or `delay`, which are arguments of `emit_event`.

  It is heard on the next tick, and saved until then, by rules, state machines and script handlers alike. With a `delay`
  in seconds of play it is heard that much later, which makes it a timer, and `cancel_event` takes it back by its name
  and its `subject`, or by its name alone if it has none. What is due in a tick is fixed before anything runs in it, so
  a cancel in that tick comes too late:

  ```ltx
  do = emit_event(camp.ambush, subject = event.subject, delay = 30)
  do = cancel_event(camp.ambush, subject = event.subject)
  ```

  The action refuses an event without a field it needs, and one that nothing waits for. An event whose needed object
  leaves the game before it is heard is dropped, and the log says so. A definition may not emit one of the game's own.
  Three things are warnings: an event nothing emits, one no rule or state machine waits for, and a field that a listener
  names and no action fills. `EventDefinitions` holds both sorts.

- **Events that never end.** Rules that always emit at once what the others of a round run at are refused at load; one
  with a `delay` may repeat. Where an `if` might end the round, nothing can tell before play: then at most
  `EmittedEvent::MAX_WAITING` events wait, delayed ones among them, further actions emit none, and the log names the
  rule that ran last.

- **What an event tells.** The `if` reads its fields, and the actions name its objects and pass its values on, as in
  `if = event.subject == fact.guide` and `do = emit_event(alarm, strength = event.amount)`. A rule that reads a field
  its event does not have is refused.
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
- **`LogicEvent`** is an event as the logic hears it: which one, and what it tells. The console may emit any
  (`action emit_event`), the game's own included, of which handlers then hear nothing.

## State machines

A `state_machine` definition is something of the world that is in one state at a time, such as an alarm or a door.

```ltx
[state_machine.jup_b32]
initial = offered
autostart = true
states.offered.transitions.carrying = { if = item_count(actor, jup_b32_scanner_device) > 0, to = carrying }
states.carrying.transitions.scanning = { if = in_volume(actor, jup_b32_sr_scanner_place_1), to = scanning }
states.scanning.enter = start_state_machine(jup_b32.scanner_1)
states.scanning.transitions.done = { if = in_state(jup_b32.scanner_1, ready), to = done }
states.done.final = true
```

- **What wakes a transition.** Without a trigger, entering its state, then a change of what its `if` reads, as for a
  rule. Else `on` an event or `changed` facts, or `after` or `every`, both timed from entering the state in seconds of
  play, or `after_game` or `every_game`, in seconds of the game's clock. A state machine that waits costs nothing:
  transitions are found by what changed, and times wait, with those of rules, in one queue for each clock
  (`LogicTimers`).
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
- **One definition for several objects.** With `subject = true` a state machine runs for an object, and for any number
  at once, each in a state of its own:

  ```ltx
  [state_machine.guard]
  initial = calm
  subject = true
  states.calm.transitions.alarmed = { on = hit, to = alarmed, do = increment_fact(alarms) }
  states.alarmed.enter = set_fact(last_alarmed, param.subject)
  states.alarmed.transitions.calm = { after = 30, to = calm }

  [rule.guard_armed]
  on = item_added
  if = item_count(event.subject, wpn_ak74) > 0
  do = start_state_machine(guard, object = event.subject)
  ```

  Its conditions and actions name that object as `param.subject`, whatever woke them. An event with a `subject` wakes
  only the state machine of that one. So does a change of what a condition asks of it alone, as by
  `is_alive(param.subject)`; a subject that is no creature, such as a bag, hears each change of an item it counts. Any
  other event or change wakes all. `in_state(fact.last_alarmed, guard, calm)` asks for the state of one. It ends as its
  object leaves the game, which wakes what reads its state; death does not end it.

- **Starting.** With the game (`autostart`), or by the action `start_state_machine`, on the next tick. One that runs is
  left alone, a finished one starts again.
- **`WorldStateMachines`** is saved: the state of each by name and subject, and the tick and the game time it was
  entered. A load that no longer finds the state, or whose state machine gained or lost its subject, drops the row and
  says so. One whose definition changed has its transitions evaluated once more, so a time that was shortened and has
  passed is due at once.
- **Refused at load:** a state that is not there, a transition out of a final state, one that would be evaluated only
  once with nothing to fall back on, states that pass to each other without waiting, an object its event does not have,
  and a subject left out where one is needed, or given where none is. A state nothing leads to, one nothing leaves that
  is not final, a transition another is always taken before, be it a shared one or a shorter `after`, and a state
  machine nothing starts are warnings.

## Quests

A `quest` definition is a state machine that starts when something happens and ends once:

```ltx
[quest.fetch]
starts.asked = { if = fact.fetch.asked, to = search }
starts.found = { if = item_count(actor, old_key) > 0, to = bring }
transitions.giver_died = { on = death, if = event.subject == fact.fetch.giver, to = failed }

[quest.fetch.states]
search.transitions.found = { if = item_count(actor, old_key) > 0, to = bring }
bring.transitions.brought = { if = fact.fetch.brought, to = done }
done.enter = give_item(actor, medkit)
```

- **It runs as a state machine** (`QuestStates::create_state_machine`), so its transitions, timers, saves and tools are
  the ones above, and the two share one space of names: `in_state(fetch, search)` asks about either.
- **`waiting`** is its state until one of its `starts` is taken. Shared `transitions` do not leave it, so a quest cannot
  fail before it starts.
- **`done`, `failed` and `cancelled`** are its endings (`QuestEnding`), there without being written. `has_ended(fetch)`
  and `has_ended(fetch, done)` ask for them. Nothing leaves an ending.
- **From outside**, `enter_state(fetch, cancelled)` moves a quest that has not ended, as a mod may. Starting one is
  refused at load but for one with parameters, as is entering `waiting`: a mod adds to `starts` instead.
  `action enter_state fetch waiting` in the console sets an ended quest back, for tests.
- **A state that a save is in and the quest no longer has** goes on in the one that `former.search = find` names.
  Otherwise the quest is cancelled, and the log says so. Neither runs an action, and it does not start again.
- **Objectives** of a state are done in any order, and `next` is the state they lead to together:

  ```ltx
  place.objectives.scanner_1 = { target = object.zat_place_1, done = { if = fact.place.first_used } }
  place.objectives.scanner_2 = { target = object.zat_place_2, done = { if = fact.place.second_used } }
  place.next = report
  report.target = object.zat_guide
  ```

  Each `done` takes what a transition waits for, and becomes one that marks the objective in the quest's saved row
  (`QuestObjectives`). A mark stays until the state is entered anew, when an `if` that still holds is done at once and
  an event must happen again. The last objective leads to `next` in the same tick. Of those that one event or change
  wakes, written transitions go first, so what leaves the state early wins. An objective that a mod adds opens in a
  save, and one it removes is forgotten. A state renamed by `former` keeps the marks of the names it still has.

- **`target`**, of an objective or of a state without any, is the object to lead the player to (`QuestTarget`): a fact
  that holds one, as `fact.guide`, or one placed in the world, as `object.zat_guide`. A name that no object has is no
  issue at a start, as a script may give it in play; `validate-configs` warns of it, and `logic state_machine` shows
  whether the game has the object now.
- **`rewards`** of the quest (`QuestReward`) go to the player as it enters `done`, before the `do` of the transition and
  the `enter` of the state. A transition to an ending may have its own, which replace them whole. Anywhere else they are
  refused. A `loadout` among them is a set that several quests share. `logic trace` shows each payment.
- **`deadline`** (`DeadlineDefinition`) is a shared transition to an ending, counted from when the quest left `waiting`,
  which its row keeps. It comes after every other, so what else the same tick takes wins.
- **Parameters** make a quest one that runs many times at once:

  ```ltx
  [quest.bring_item]
  parameters = { giver = object, item = definition(entity), price = integer, helper = ?object }
  starts.asked = { if = quest_count(bring_item) < 5, to = bring }
  rewards.money = param.price

  [rule.medic_asks]
  on = medic.asked
  do = start_quest(bring_item, giver = event.subject, item = medkit, price = 900)
  ```

  - The load reads the definition once without values (`QuestTemplate`), and each start reads it again with its own, so
    a value is checked by the bounds and references of the field it stands in. What fits nowhere refuses the start.
    `StartedQuests` keeps what was read, by the quest's number, and reads it again after a load. It is neither saved nor
    digested. A row keeps the number and the values.
  - All of one definition have the same transitions in the same order, so they share its `TransitionId`s and its entries
    in the index of what wakes them. What a value alone makes one wait for, such as the count of the item it names, is
    in an index of `StartedQuests`.
  - `start_quest` evaluates `starts` at once. The first that holds is taken on the next tick, without being evaluated
    again, so a `chance` in it is drawn once. Starts of one quest that are refused in one tick draw the same number.
    None may wait.
  - A start is refused, with nothing changed, for values that do not fit, an entity that is not what the quest uses it
    as (`EntityRoles`), no start that holds, and 1,024 that run.
  - One that ends leaves the save. So does one whose object leaves the game, which is cancelled first, unless the
    parameter may be none.
  - `in_state`, `has_ended`, `enter_state` and `start_state_machine` are refused for such a quest at load, as it has no
    one state. `quest_count` counts those that run.

- **Warnings** tell of a quest that never starts, never ends, or stays in a state.

## Handlers

A script handles an event, the game's own or a declared one, by a function (`src/handler/`). A `ScriptModule` holds what
the scripts of one mod define, and `ScriptHooks::resolve` joins the modules once at the game's start, in load order:

```rust
use std::sync::Arc;

use xrf_game_script::{HandlerAnswer, ScriptModule};

let mut module = ScriptModule::new("harder_nights");

module.add_before_hit_handler(Arc::new(|game, hit| {
  hit.power *= 0.5;

  Ok(HandlerAnswer::Continue)
}));
module.add_handler("death", Arc::new(|game, event| Ok(())));
```

- **Any number of handlers** may share an event. They run in load order, and in the order added within a module.
- **After an event** (`EventHandler`) a handler is told what happened, and may change the game. It may emit a declared
  event with `emit_event`, which is heard on the next tick or after a delay, as one of an action is, and take it back
  with `cancel_event`.
- **Before a hit** (`BeforeHitHandler`) a handler may change the hit or refuse it. Each sees the hit as the one before
  it left it, and the first refusal ends the questions: the creature takes nothing, and `hit_refused` names the handler.
  Such a handler only reads the game (`GameReadApi`), since a later one may still refuse. No other event has this stage.
- **A handler that fails** changes nothing of the hit it was asked about, and the others still run. The log is told of
  its first failure.
- **A handler needs no name** while it is the only one of its module for its event. Tools then call it by both, as in
  `death in harder_nights`. Where a module has several for one event, each is added with a name (`add_named_handler`),
  and a start with one left unnamed fails.
- **A name is taken once.** A second handler of a name, or a second binder class of one, ends the start of the game with
  an error. To change a handler defined before, override it by its name, or by
  `HandlerTarget::of_event("harder_nights", "death")` if it has none. `override_handler` is given the function it
  replaces, which it may call, and runs in its place.
- **`HandlerTrace`** counts the calls, refusals and failures of each, outside saves and digests. The console's
  `handlers` lists them in call order, with the modules that made each.

The systems' own hooks stay in their crates, and `ResolvedHooks` in [xrf-game-state](../xrf-game-state/README.md) joins
both.

### Handlers of one object

`add_object_handler` and `add_object_before_hit_handler` add a handler that no object has at first, always with a name.
A script subscribes an object to it by name during play, as a quest does that waits for the death of one stalker:

```rust
use std::sync::Arc;

use xrf_error::XrfResult;
use xrf_game_objects::ObjectId;
use xrf_game_script::{GameObjectApi, ScriptModule};

let mut module = ScriptModule::new("bounty");

module.add_object_handler("target_died", "death", Arc::new(|game, event| Ok(())));

fn take_bounty(game: &mut GameObjectApi<'_>, target: ObjectId) -> XrfResult<()> {
  game.subscribe(target, "target_died")
}
```

- **Whose events they hear** are those with the object as `subject`, or as `volume` when something enters or exits it.
  An event without a subject has no such handlers.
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
