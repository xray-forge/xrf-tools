---
description: How to write a quest in definitions, from what starts it to how it ends.
---

# Quests

A quest waits until something starts it, moves from state to state, and ends once: done, failed or cancelled.

::: info In development

Quests have no journal or map markers yet. A developer can see them in the console and the panel of state machines.

:::

## Write a quest

The player is asked for a key, finds it and brings it back:

```ltx
[fact.fetch.asked]

[fact.fetch.brought]

[fact.fetch.giver]
type = object

[quest.fetch]
rewards.money = 500
starts.asked = { if = fact.fetch.asked, to = search }
starts.found = { if = item_count(actor, old_key) > 0, to = bring }
transitions.giver_died = { on = death, if = event.subject == fact.fetch.giver, to = failed }

[quest.fetch.states]
search.transitions.found = { if = item_count(actor, old_key) > 0, to = bring }
bring.transitions.brought = { if = fact.fetch.brought, to = done }
bring.transitions.lost = { if = item_count(actor, old_key) == 0, to = search }
done.enter = give_item(actor, medkit)
```

- `starts` are the ways into the quest. This one also starts when the player finds the key before being asked.
- `states` hold what can happen next. Each transition has a name, a condition and the state it leads to.
- `transitions` of the quest itself apply in every state after the start, so the quest cannot fail before it starts.
- `rewards` are what the player gets when the quest is done.
- `enter` runs actions each time the state is entered.
- Of two transitions that could be taken at once, the first written is. Here `brought` comes before `lost`, as the
  player has no key left after handing it over. Set `fetch.brought` no later than the key is taken.

## States that every quest has

| State       | Meaning                              |
| ----------- | ------------------------------------ |
| `waiting`   | Nothing has started the quest yet.   |
| `done`      | The player completed it.             |
| `failed`    | The player failed it.                |
| `cancelled` | It ended without success or failure. |

Write `done`, `failed` or `cancelled` only to give it actions. Nothing leaves these states, and a quest that has ended
never starts again.

## Give a state several objectives

Use `objectives` when the player may do several things in any order. `next` is the state to enter once all are done:

```ltx
[fact.place.accepted]

[fact.place.first_used]

[fact.place.second_used]

[fact.place.reported]

[quest.place]
starts.accepted = { if = fact.place.accepted, to = place }

[quest.place.states]
place.objectives.scanner_1 = { target = object.zat_place_1, done = { if = fact.place.first_used } }
place.objectives.scanner_2 = { target = object.zat_place_2, done = { if = fact.place.second_used } }
place.next = report
report.target = object.zat_scientist
report.transitions.reported = { if = fact.place.reported, to = done }
```

- `done` takes the same fields as a transition's trigger: `if`, `on`, `changed`, `after`, `after_game`, `every` and
  `every_game`.
- An `if` that already holds when the state is entered completes the objective at once. An event must happen in the
  state, and the time of `after` must pass in it.
- A completed objective stays done until the quest leaves the state. Entering the state again opens every objective.
- A transition of the state can still leave it early, for example when the player is robbed.

`target` names the object to lead the player to: an object placed in the world, as `object.zat_scientist`, or a fact
that holds one, as `fact.fetch.giver`. A state without objectives can have one `target` of its own.

## Reward the player

Write `rewards` on the quest. The player gets them when the quest enters `done`:

```ltx
[fact.repair.brought]

[fact.repair.kept]

[fact.repair.sold]

[quest.repair]
starts.at_once = { to = bring }
rewards = { money = 3000, items.medkits = { item = medkit, count = 2 } }

[quest.repair.states]
bring.transitions.brought = { if = fact.repair.brought, to = done }
bring.transitions.kept = { if = fact.repair.kept, to = failed }
bring.transitions.sold = { if = fact.repair.sold, to = done, rewards.money = 6000 }
```

- Each line of `items` has a name, so a mod can change or add one: `rewards.items.medkits.count = 3`.
- To give several quests the same rewards, write a [loadout](/game/definitions/loadout) and name it:
  `rewards.loadout = medic_thanks`. Its money and items come beside `money` and `items`. An item of it with a `chance`
  may not be given.
- A transition to `done`, `failed` or `cancelled` can have `rewards` of its own. They replace all of the quest's: here
  the player who sells what was asked for gets 6000 and no medkits. `rewards.money = 0` pays nothing. Without any line
  of its own, a transition to `done` pays what the quest does.
- Without rewards of their own, `failed` and `cancelled` pay nothing.
- Rewards are paid before the actions of `do` and `enter`, and once, as a quest ends once. An action that enters `done`
  pays them too.

For anything else to give, such as a fact or an effect, write an action in `enter`.

## Pay and charge the player

In the middle of a quest, give money with `give_money`, charge it with `take_money`, and compare it with `money`:

```ltx
[fact.guide]
type = object

[fact.guide.paid]

[quest.guide]
starts.accepted = { if = fact.guide.paid and money(actor) >= 500, to = walk }

[quest.guide.states]
walk.enter = take_money(actor, 500)
walk.transitions.arrived = { after = 60, to = done }
walk.transitions.died = { on = death, if = event.subject == fact.guide, to = failed, do = give_money(actor, 500) }
```

`take_money` takes the whole amount or nothing. If the player has less, nothing is taken and the actions after it still
run. The log says so the first time, and `logic trace` shows each. Check `money` in the condition first, as above.

Creatures can have money too, if their entity has an inventory. Everyone starts with none. To give the player some at
the start, write `money` in the [loadout](/game/definitions/loadout) of the player's entity or of the new game:

```ltx
[loadout.start]
money = 2500
```

## Follow one quest with another

Ask how a quest ended with `has_ended`:

```ltx
[fact.thanks.accepted]

[quest.thanks]
starts.helped = { if = has_ended(fetch, done), to = offered }

[quest.thanks.states]
offered.transitions.accepted = { if = fact.thanks.accepted, to = done }
offered.transitions.late = { after_game = 86400, to = cancelled }
```

Without an ending, `has_ended(fetch)` holds however the quest ended. `in_state(fetch, search)` asks for a state.

## End a quest from elsewhere

A rule or another quest can end one, whether it has started or not:

```ltx
[fact.fetch.refused]

[rule.fetch.refused]
if = fact.fetch.refused and not has_ended(fetch)
do = enter_state(fetch, cancelled)
```

To add a way to start a quest, add to its `starts`. No action starts a quest or takes one out of its ending.

## Change a quest that players have saved

If you rename or remove a state, say where a save in the old state goes on:

```ltx
![quest.fetch]
former.look_for = search
```

Without this, a quest saved in a state that is gone is cancelled. In either case no actions run and no rewards are paid.

An objective that you add opens in a save that is in its state. One that you remove is forgotten, and if the others are
done, the quest goes on. A state renamed with `former` keeps its completed objectives, by their names.

## Reference

- [`quest`](/game/definitions/quest): every field.
- [Conditions](/game/conditions), [functions](/game/scripting/functions) and [events](/game/scripting/events).
