# Scripting

What happens in the world of the [game](/game/) is written in definitions: a rule runs actions when something happens,
and a state machine moves from state to state, as a quest does.

::: warning In development

Lua scripts do not exist yet. The functions, events and types below are those that scripts will use, and they can
change. Definitions can use the functions and events today.

:::

## Names and values

A word alone is a name. A value says where it is read from:

| Written                 | Means                                                                     |
| ----------------------- | ------------------------------------------------------------------------- |
| `medkit`, `robbed`      | The name of a definition or a state. What stands there tells which kind.  |
| `fact.robbed`           | What the [fact](/game/definitions/fact) `robbed` holds now.               |
| `event.killer`          | What the [event](/game/scripting/events) tells as `killer`.               |
| `param.price`           | What a [quest](/game/scripting/quests) was started with as `price`.       |
| `param.subject`         | The object that a state machine with `subject = true` runs for.           |
| `object.zat_guide`      | The object with this story id, placed in the world.                       |
| `actor`                 | The player.                                                               |
| `none`, `true`, `false` | No value, yes and no.                                                     |
| `3`, `0.5`              | A number.                                                                 |
| `"near the gate"`       | A text.                                                                   |
| `is_alive(fact.guide)`  | A call of a [function](/game/scripting/functions), with what it is given. |

So `set_fact(robbed)` names the fact to change, and `if = fact.robbed` reads it. `set_fact(victim, event.subject)` does
both. The names of definitions cannot start with `fact.`, `event.`, `param.` or `object.`.

An action can be given a value that is read, as in `give_money(event.killer, fact.price)` or
`give_item(actor, fact.wanted)`. An action whose value is `none` when it runs, or does not fit, does nothing, and the
log tells of it once.

The types of values have the same names everywhere:

| Type               | Holds                                                | Used by               |
| ------------------ | ---------------------------------------------------- | --------------------- |
| `boolean`          | `true` or `false`                                    | Facts, events, quests |
| `integer`          | A whole number                                       | Facts, quests         |
| `number`           | Any number                                           | Events, quests        |
| `text`             | A text                                               | Events, quests        |
| `object`           | An object of the game                                | Facts, events, quests |
| `definition(item)` | The name of a definition of the kind in the brackets | Facts, quests         |

A `?` before the type of an event's field or a quest's parameter, as in `?object`, means that it may be left out.

## Write a rule

The first rule counts whom the player kills. The second gives the player a medkit, once, when there are ten:

```ltx
[fact.kills]
type = integer

[rule.kill_counted]
on = death
if = event.killer == actor and event.subject != actor
do = increment_fact(kills)

[rule.kills_rewarded]
if = fact.kills >= 10
once = true
do = give_item(actor, medkit)
```

- `on` names an [event](/game/scripting/events). The rest of the rule reads what it tells, here `event.subject` and
  `event.killer`. A rule without `on` runs when its condition becomes true.
- `if` is a [condition](/game/conditions). It can call the functions marked **Condition**, and compare the numbers that
  some of those marked **Value** return.
- `do` calls one or more functions marked **Action**.

The definitions [`rule`](/game/definitions/rule), [`state_machine`](/game/definitions/state_machine),
[`fact`](/game/definitions/fact) and [`event`](/game/definitions/event) list everything that each can have.

## Use a timer

An action can emit an event of your own after a delay, in seconds of play. The event waits through a save, and can be
cancelled.

Here an ambush begins 30 seconds after the player enters the volume `camp`, unless the player leaves it before:

```ltx
[fact.ambushed]

[event.camp.ambush]

[rule.camp_entered]
if = in_volume(actor, camp)
do = emit_event(camp.ambush, delay = 30)

[rule.camp_left]
if = not in_volume(actor, camp)
do = cancel_event(camp.ambush)

[rule.ambush]
on = camp.ambush
do = set_fact(ambushed)
```

## Reference

- [Quests](/game/scripting/quests): how to write one.
- [Functions](/game/scripting/functions): what can be asked and changed.
- [Events](/game/scripting/events): what the game tells.
- [Objects](/game/scripting/objects): the types of objects, and what each can do.
