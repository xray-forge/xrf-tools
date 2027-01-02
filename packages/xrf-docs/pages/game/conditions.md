# Conditions

A condition is a text in a definition that is true or false at a given moment. A rule runs its actions only while its
condition holds, and a state machine uses conditions to change its state:

```ltx
[fact.robbed]

[fact.artefacts_brought]
type = integer

[rule.reward]
if = fact.robbed and fact.artefacts_brought >= 3
do = give_loadout(actor, reward)
once = true
```

When the player has been robbed and has brought three artefacts, this rule gives the loadout `reward` once.

A value starts with where it is read from, as `fact.robbed` does. A word without that is a name, such as `reward`.
[Names and values](/game/scripting/#names-and-values) lists them all.

## Ask about facts

A fact is a value that the game remembers and saves, such as whether something happened. Each one needs its own
[`fact`](/game/definitions/fact) definition. How to write it in a condition depends on its type:

| Type of the fact                    | In a condition                   | Compared with                               |
| ----------------------------------- | -------------------------------- | ------------------------------------------- |
| `boolean`, if there is no `type`    | `fact.robbed`, `not fact.robbed` | Nothing                                     |
| `integer`                           | `fact.artefacts_brought >= 3`    | A whole number: `==` `!=` `<` `<=` `>` `>=` |
| `definition(item)`, or another kind | `fact.wanted_item == medkit`     | A name or `none`: `==` `!=`                 |
| `object`: an object of the game     | `fact.guide == actor`            | Another object or `none`: `==` `!=`         |

`actor` is the player. An object placed in the world is named by its story id, as in `object.zat_guide`. Any value can
also be compared with another of its type: `fact.artefacts_brought >= fact.artefacts_wanted`.

## Call functions

A function asks about the current state of the game. Its arguments stand in brackets, and most functions take an object
first:

```ltx
if = is_alive(fact.guide) and item_count(actor, medkit) >= 2
```

[Functions](/game/scripting/functions) lists them all. One marked **Condition** is true or false itself, as
`is_alive` is. One marked **Value** that gives a number, such as `item_count`, is compared as an integer fact is.

`chance(0.3)` is true in 3 of 10 cases. All chances of one check use the same random number, so
`chance(0.5) and chance(0.5)` is still true in half of the cases.

## Join them

Use `and`, `or` and `not`. `not` applies first, then `and`, then `or`. Brackets change the order:

```ltx
if = fact.robbed and not (fact.guide == none or fact.artefacts_brought >= 3)
```

## Ask about an event

A rule that waits for an [event](/game/scripting/events) can also read what the event tells. Write `event.`
and the name of the field:

```ltx
[rule.revenge]
on = death
if = event.subject == fact.guide and event.killer == actor
do = set_fact(robbed)
```

A field that is an object or a number is compared, and a boolean one is true or false by itself. A condition cannot read
a text, but an action can pass it on. Some fields may hold nothing.

A rule without `on`, `changed`, `every` or `every_game` runs as its condition becomes true. Some values change
without the game telling rules about it: `health`, and which object is `object.zat_guide`. A rule whose condition reads
one needs one of the four.

## When something is missing

- A comparison with a number is false if there is nothing to compare. Without a guide, `health(fact.guide) < 0.5`
  and `health(fact.guide) != 0.5` are both false, and `not health(fact.guide) < 0.5` is true.
- Two objects that are both missing are not equal. Neither are two names that are both `none`: compare each with `none`.

## Find mistakes

[`xrf-game validate-configs`](/game/command-line/validate-configs) checks all conditions without starting a game:

```txt
definitions\my_changes.ltx:14: failure: [rule.test] if: no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 1)
```

In a [development run](/game/developer-tools), the console command
[`facts test`](/game/console/facts#facts-test) shows whether a condition is true now, and the value of each part:

```text
facts test fact.robbed and fact.artefacts_brought >= 3
```

## Condlists in X-Ray configs

Definitions do not use condlists, but configs in the format of the X-Ray engine do, such as those of smart terrains and
squads. The [XRF book](https://xray-forge.github.io/xrf-book/script_engine/configs_condlists.html) explains how to write
them. The game reads them in its own way:

| In a condlist                | In the game                                                                                              |
| ---------------------------- | -------------------------------------------------------------------------------------------------------- |
| `{+info}`, `{-info}`         | Asks for the `boolean` fact of this name. Without such a fact, the player does not have the info portion |
| `{~50}`                      | The same as `chance(0.5)`                                                                                |
| `{=function}`, `{!function}` | Not supported yet. The function is always false, so `{!function}` holds                                  |
| `%=effect +info%`            | Ignored                                                                                                  |

The game reports the info portions and functions that it does not know. To change something when a condition holds, write
a rule.
