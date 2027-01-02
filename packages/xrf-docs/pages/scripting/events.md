# Events

Events that the game itself tells. A rule or a transition of a state machine waits for one by its name, as in
`on = death`, and reads its fields by their names.

A field always holds something, unless it says "or nothing". An object in a field may be gone from the game by the time
it is read, as an item that was used up.

To add an event of your own, write a definition of the kind [`event`](/game/definitions/event).

<!-- @reference -->
