# Functions

Functions of the game that definitions call by name, and that scripts will call too. Each runs in the game's tick, so
what it changes is saved.

- A **Condition** is true or false.
- A **Value** returns what it is asked for. It returns nothing for an object that is gone, or that is not of its type.
- An **Action** changes the game. If it cannot, the log says why.

The object that a function is called on is its first argument, and an object of a
[kind of that type](/game/scripting/objects) fits too: `health(actor)`.

<!-- @reference -->
