# xrf-game-facts

Facts of the world: named, typed values that conditions read and actions write, such as whether a stalker was robbed or
how many artefacts were brought. X-Ray keeps them as info portions, flags the actor holds by a free string.

A fact is declared in a definition file, so a misspelled name in another definition fails the load:

```ini
[fact.zat_b14_stalker_robbery]

[fact.artefacts_brought]
type = integer

[fact.wanted_item]
type = definition(item)
default = af_medusa
```

## Parts

- **`FactDefinition`** (`[fact.<name>]`) gives a fact its type and the value it starts with. The types are:
  - `boolean`, the default type: `true` or `false`, and `false` at first;
  - `integer`: a whole number, and 0 at first;
  - `definition(item)`: the name of a definition of the kind in the brackets, any kind, or `none`;
  - `object`: an object of the game, or `none`. An id belongs to one game, so no text gives one but `none`.
- **`FactDefinitions`** is the table of a game's facts by name and by `FactId`. It also keeps the names of
  the game's definitions, so a `definition` fact's value and a function's argument are checked wherever text gives them.
- **`WorldFacts`** keeps the values one game has set, even one that equals the default. When a definition's default
  changes, an old save takes the new one only for facts it never set. Saves name facts, and digests cover them.
  `set` takes a value as text, `set_object` an object, and `add` adds to an integer, which stops at the ends of its
  range. It also keeps which facts changed until `take_changed` takes them, which the world's rules wake by.
- **`FactValues`** reads the current values: the one set, or the default.

[xrf-game-expression](../xrf-game-expression/README.md) reads and evaluates conditions over facts. `FactDefinitions`
gives it their names and types, and `FactValues` their values.

A save made with other definitions may keep a value its fact no longer takes. `WorldFacts::reconcile` drops those at a
load and names them.

A fact that holds an object becomes `none` once the object has left the game, which wakes what waits for the fact
(`WorldFacts::forget`). The world's logic does so at the end of the step that hears of it, so a rule on `item_removed`
still finds the item in the fact. Death alone changes nothing: a body is still an object.

## Checks

Run `cargo test --locked -p xrf-game-facts` from the repository root.
