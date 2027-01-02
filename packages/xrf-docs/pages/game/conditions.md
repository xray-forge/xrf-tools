# Conditions

A condition is a text in a definition that is true or false at a given moment. A rule runs its actions only while its
condition holds, and a state machine uses conditions to change its state:

```ltx
[fact.robbed]

[fact.artefacts_brought]
type = integer

[rule.reward]
if = robbed and artefacts_brought >= 3
do = give_loadout(actor, reward)
once = true
```

When the player has been robbed and has brought three artefacts, this rule gives the loadout `reward` once.

## Ask about facts

A fact is a value that the game remembers and saves, such as whether something happened. Each one needs its own
[`fact`](/game/definitions/fact) definition. How to write it in a condition depends on its type:

| Type of the fact                   | In a condition           | Compared with                               |
| ---------------------------------- | ------------------------ | ------------------------------------------- |
| `boolean`, if there is no `type`   | `robbed`, `not robbed`   | Nothing                                     |
| `integer`                          | `artefacts_brought >= 3` | A whole number: `==` `!=` `<` `<=` `>` `>=` |
| `definition`: an item, for example | `wanted_item == medkit`  | A name or `none`: `==` `!=`                 |
| `entity`: an object of the game    | `guide == actor`         | Another entity or `none`: `==` `!=`         |

`actor` is the player.

## Call functions

A function asks about the current state of the game. Its arguments stand in brackets, and most functions take an entity
first:

```ltx
if = is_alive(guide) and item_count(actor, medkit) >= 2
```

[Script functions](/game/script-functions) lists them all. One marked **Condition** is true or false itself, as
`is_alive` is. One marked **Value** that gives a number, such as `item_count`, is compared as an integer fact is.

`chance(0.3)` is true in 3 of 10 cases. All chances of one check use the same random number, so
`chance(0.5) and chance(0.5)` is still true in half of the cases.

## Join them

Use `and`, `or` and `not`. `not` applies first, then `and`, then `or`. Brackets change the order:

```ltx
if = robbed and not (guide == none or artefacts_brought >= 3)
```

## Ask about an event

A rule that waits for an [event](/game/script-functions#events) can also read what the event tells. Its fields have
names, such as `subject` and `killer`:

```ltx
[rule.revenge]
on = death
if = subject == guide and killer == actor
do = set_fact(robbed)
```

A field that is an entity or a number is compared, a boolean one is true or false by itself, and a text is only for
scripts. A field marked with `?` may hold nothing. If a fact has the same name as a field, the name means the field in
this rule, and loading warns of it.

A rule without `on`, `changed`, `every` or `every_game` runs as its condition becomes true. Some values, such as
`health`, change without the game telling rules about it. A condition that has only these needs one of the four.

## When something is missing

- A comparison with a number is false if there is nothing to compare. Without a guide, `health(guide) < 0.5` and
  `health(guide) != 0.5` are both false, and `not health(guide) < 0.5` is true.
- Two entities that are both missing are not equal.

## Find mistakes

[`xrf-game validate-configs`](/game/command-line/validate-configs) checks all conditions without starting a game:

```txt
definitions\my_changes.ltx:14: failure: [rule.test] if: no definition declares a fact 'robed'; did you mean 'robbed'? (character 1)
```

In a [development run](/game/developer-tools), the console command
[`facts test`](/game/console/facts#facts-test) shows whether a condition is true now, and the value of each part:

```text
facts test robbed and artefacts_brought >= 3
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
