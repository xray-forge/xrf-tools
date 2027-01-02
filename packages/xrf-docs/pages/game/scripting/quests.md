---
description: How to write a quest in definitions, from what starts it to how it ends.
---

# Quests

A quest waits until something starts it, moves from state to state, and ends once: done, failed or cancelled.

::: info In development

Quests have no objectives, rewards or journal yet. A developer can see them in the console and the panel of state
machines.

:::

## Write a quest

The player is asked for a key, finds it and brings it back:

```ltx
[fact.fetch.asked]

[fact.fetch.brought]

[fact.fetch.giver]
type = entity

[quest.fetch]
starts.asked = { if = fetch.asked, to = search }
starts.found = { if = item_count(actor, old_key) > 0, to = bring }
transitions.giver_died = { on = death, if = subject == fetch.giver, to = failed }

[quest.fetch.states]
search.transitions.found = { if = item_count(actor, old_key) > 0, to = bring }
bring.transitions.brought = { if = fetch.brought, to = done }
bring.transitions.lost = { if = item_count(actor, old_key) == 0, to = search }
done.enter = give_item(actor, medkit)
```

- `starts` are the ways into the quest. This one also starts when the player finds the key before being asked.
- `states` hold what can happen next. Each transition has a name, a condition and the state it leads to.
- `transitions` of the quest itself apply in every state after the start, so the quest cannot fail before it starts.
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

## Follow one quest with another

Ask how a quest ended with `has_ended`:

```ltx
[fact.thanks.accepted]

[quest.thanks]
starts.helped = { if = has_ended(fetch, done), to = offered }

[quest.thanks.states]
offered.transitions.accepted = { if = thanks.accepted, to = done }
offered.transitions.late = { after_game = 86400, to = cancelled }
```

Without an ending, `has_ended(fetch)` holds however the quest ended. `in_state(fetch, search)` asks for a state.

## End a quest from elsewhere

A rule or another quest can end one, whether it has started or not:

```ltx
[fact.fetch.refused]

[rule.fetch.refused]
if = fetch.refused and not has_ended(fetch)
do = enter_state(fetch, cancelled)
```

To add a way to start a quest, add to its `starts`. No action starts a quest or takes one out of its ending.

## Change a quest that players have saved

If you rename or remove a state, say where a save in the old state goes on:

```ltx
![quest.fetch]
former.look_for = search
```

Without this, a quest saved in a state that is gone is cancelled. No actions run in either case.

## Reference

- [`quest`](/game/definitions/quest): every field.
- [Conditions](/game/conditions), [functions](/game/scripting/functions) and [events](/game/scripting/events).
