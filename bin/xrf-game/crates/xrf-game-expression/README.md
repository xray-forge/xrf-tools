# xrf-game-expression

Conditions over the facts of the world, written as text, and values picked by them:

```text
zat_b30_sultan_loose and not (zat_b5_meat or artefacts_brought >= 3)
```

The crate knows no facts. The caller supplies their names and types (`ExpressionNames`) when a condition is read, and
their values (`ExpressionValues`) when it is evaluated. [xrf-game-facts](../xrf-game-facts/README.md) implements both.

## Language

- A boolean fact is written by its name alone, and holds while it is true.
- Any other fact is compared with a value:
  - an integer by `==`, `!=`, `<`, `<=`, `>` or `>=` with a whole number;
  - a fact that names a definition by `==` or `!=` with a definition's name or `none`;
  - a fact that names an object by `==` or `!=` with `none` alone, as an object's id belongs to one game.
- `not` binds tighter than `and`, and `and` tighter than `or`. Brackets group.
- `true` and `false` are conditions too.
- No fact can be named by a number, `and`, `or`, `not`, `true` or `false`: `Condition::is_fact_name` tells, and
  `xrf-game-facts` refuses such a definition.
- `chance(0.3)` holds in 3 of 10 draws.

**Every `chance` of one evaluation compares the same number.** Cases of `chance(0.33)`, `chance(0.66)` and no condition
are therefore picked evenly, and `chance(0.5) and chance(0.5)` holds half of the time. The number depends only on the
seed and the address given, so asking again at the same address answers the same.

In a definition file a condition is the whole value of a field, unquoted. It cannot be an item of a list, whose commas
split it.

## Use

- **`Condition::read`** reads a text and refuses it with every problem found: a fact nothing declares, with the nearest
  name, a comparison its type does not take, or a syntax mistake. Each `ExpressionError` has its column.
- **`Condition::holds`** evaluates it, stopping at the first term that decides.
- **`Condition::report`** evaluates every term and returns each one's text, value and answer, for tools that show why a
  condition holds or does not.
- **`Select`** is a list of cases, each a value with a condition or without one. `pick` returns the value of the first
  case that holds.

## Checks

Run `cargo test --locked -p xrf-game-expression` from the repository root.
