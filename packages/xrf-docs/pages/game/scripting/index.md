# Scripting

What happens in the world of the [game](/game/) is written in definitions: a rule runs actions when something happens,
and a state machine moves from state to state, as a quest does.

::: warning In development

Lua scripts do not exist yet. The functions, events and types below are those that scripts will use, and they can
change. Definitions can use the functions and events today.

:::

## Write a rule

The first rule counts whom the player kills. The second gives the player a medkit, once, when there are ten:

```ltx
[fact.kills]
type = integer

[rule.kill_counted]
on = death
if = killer == actor and subject != actor
do = increment_fact(kills)

[rule.kills_rewarded]
if = kills >= 10
once = true
do = give_item(actor, medkit)
```

- `on` names an [event](/game/scripting/events). Its fields, here `subject` and `killer`, can be used in the rest of the
  rule. A rule without it runs when its condition becomes true.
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
