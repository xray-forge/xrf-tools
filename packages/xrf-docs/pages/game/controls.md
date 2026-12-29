# Controls

These are the default keys. If the game data has a `configs\default_controls.ltx`, its keys apply instead.

## Movement

| Key        | Action                                  |
| ---------- | --------------------------------------- |
| W, A, S, D | Move                                    |
| Space      | Jump                                    |
| Left Ctrl  | Crouch, or crouch lower with Left Shift |
| Left Shift | Walk while held                         |
| X          | Turn sprinting on or off                |
| Q, E       | Lean left or right while held           |

To climb a ladder, walk into it while looking at it. Look down to climb down.

[`input.lookout_toggle`](/game/settings/input) makes a press of Q or E keep the lean until the next press.

## Items and weapons

| Key                | Action                                                    |
| ------------------ | --------------------------------------------------------- |
| F                  | Take the item you look at, or search a box or a dead body |
| G                  | Drop the item in your hands                               |
| I                  | Open or close the inventory                               |
| F1 to F4           | Use the item of a quick slot                              |
| 1 to 6             | Take the item of a slot in your hands, or put it away     |
| Left mouse button  | Fire                                                      |
| Right mouse button | Aim while held                                            |
| R                  | Reload                                                    |
| Y                  | Reload with the next type of ammo                         |
| 0, 9               | Next or previous fire mode                                |

The game goes on while the inventory is open. Set the quick slots there.

## Game

| Key     | Action                                                |
| ------- | ----------------------------------------------------- |
| Escape  | Close what is open, or open the menu                  |
| F5      | Save as the next of three quick saves                 |
| F9      | Load the newest save of any kind                      |
| F12     | Take a [screenshot](/game/files#where-files-are-kept) |
| Pause   | Pause or resume                                       |
| `` ` `` | Open or close the [console](/game/console/)           |

The [developer tools](/game/developer-tools) add two keys: N for flying and F10 for the tools.

## Change a key

Open the console and enter [`bind`](/game/console/general#bind) with an action and a key:

```text
bind use T
bind wpn_fire mouse1
```

The change applies at once and is saved when you quit. `bind use` shows the keys of an action, and `bind use none`
restores its original key. The actions are listed under [`input.bindings`](/game/settings/input).

`mouse1` to `mouse5` are the left, right, middle, back and forward mouse buttons.
