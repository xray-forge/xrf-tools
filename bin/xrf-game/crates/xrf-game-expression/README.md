# xrf-game-expression

Conditions over the facts and functions of a game, written as text, and values picked by them:

```text
fact.zat_b30_sultan_loose and not (fact.zat_b5_meat or fact.artefacts_brought >= 3)
is_alive(event.subject) and item_count(actor, medkit) >= 2
event.subject == fact.guide and event.killer == actor
```

The crate knows no facts and no functions. The caller supplies them when a condition is read (`ExpressionScope`), and
their values when it is evaluated (`ExpressionContext`). [xrf-game-facts](../xrf-game-facts/README.md) implements the
facts, and [xrf-game-script](../xrf-game-script/README.md) the functions.

## Language

- A bare word is a name. A value that is read says from where (`ExpressionSource`): `fact.robbed` from a fact,
  `event.killer` from what the condition is evaluated for, `param.price` from what a quest was started with,
  `param.subject` from what a state machine runs for, and `object.zat_guide` from the objects placed in the world.
  `actor` is the player. A bare name where a value stands is refused with the way to write it, and so is a value where a
  name stands.
- A boolean value holds while it is true, and two that are read compare by `==` and `!=`.
- Any other value is compared, with a value of its type that is read, or with one that is written:
  - an integer by `==`, `!=`, `<`, `<=`, `>` or `>=` with a whole number;
  - a fact that names a definition by `==` or `!=` with a definition's name or `none`;
  - a fact that names an object by `==` or `!=` with another object or `none`, never an id, which belongs to one game.
- `not` binds tighter than `and`, and `and` tighter than `or`. Brackets group.
- `true` and `false` are conditions too.
- The scope lists the fields with their types (`ExpressionField`), and the crate knows none but `subject`. A text is
  refused: a misspelt one would never hold, and nothing could tell.
- Two objects, or two names of definitions, are compared by `==` or `!=`, and are not equal when both are missing. Where
  the scope has the game's objects (`ExpressionScope::objects`), as for a command, an object may also be a raw id.
- No fact can be named by a number, `and`, `or`, `not`, `true`, `false` or `actor`, nor start with one of the four first
  words: `Condition::is_fact_name` tells, and `xrf-game-facts` refuses such a definition.
- A function is called with its arguments in brackets, split by commas, and its answer is tested as a fact of the same
  type is. A number with a fraction is compared as an integer is: `health(actor) < 0.5`.
- A function about an object takes it first, as in `is_alive(fact.guide)`. Where a function takes one optionally, the
  first argument is the object when there is one more than its parameters (`ExpressionObjectArgument`). The other
  arguments are names and numbers, never values that are read: a call tells by them what to watch.
- `chance(0.3)` holds in 3 of 10 draws.

**Every `chance` of one evaluation compares the same number.** Cases of `chance(0.33)`, `chance(0.66)` and no condition
are therefore picked evenly, and `chance(0.5) and chance(0.5)` holds half of the time. The number depends only on the
seed and the address given, so asking again at the same address answers the same.

**A comparison with a number does not hold without a value**, whatever its operator: with no guide,
`health(fact.guide) < 0.5` and `health(fact.guide) != 0.5` are both false, and `not health(fact.guide) < 0.5` is true.

In a definition file a condition stands unquoted as a field's value, a field of a record or an item of a list, as only
commas outside brackets split a list.

## Use

- **`Condition::read`** reads a text and refuses it with every problem found: a fact nothing declares, with the nearest
  name, a comparison its type does not take, an argument its function does not take, or a syntax mistake. Each
  `ExpressionError` has its column.
- **`ExpressionFunctions`** finds functions and binds one to its arguments. The result is an `ExpressionCall`, which
  holds any type and is given back to `ExpressionValues::call`, so arguments are read once and `Condition` stays one
  type for every game.
- **`Condition::holds`** evaluates it, stopping at the first term that decides.
- **`Condition::report`** evaluates every term and returns each one's text, value and answer, for tools that show why a
  condition holds or does not. A value stays a value (`ConditionTermValue`) until it is written, so a report kept and
  never read costs little. A term under a `not` says so, and counts as failing when it holds.
- **`Select`** is a list of cases, each a value with a condition or without one. `pick` returns the value of the first
  case that holds.

## Checks

Run `cargo test --locked -p xrf-game-expression` from the repository root.
