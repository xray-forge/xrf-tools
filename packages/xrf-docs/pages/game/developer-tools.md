# Developer tools

Tools for people who make mods or work on the game: panels, debug views, a free camera and commands that change the
world. They work only in a development run, which you start with `--development`:

```powershell
xrf-game start --root C:\Games\xrf\gamedata --development
```

Without it, the game refuses these commands. The reference marks them "Development runs only". An archive with `-dev` in
its name needs the option too.

## Tools mode

Press F10 to show the menu bar and free the mouse, and F10 again to return to the game. The menu bar opens panels, takes
screenshots, pauses and steps the game, and switches debug views.

In tools mode, click an object in the view to open it in the inspector.

| Panel            | Shows                                                                   |
| ---------------- | ----------------------------------------------------------------------- |
| `about`          | The build, the computer and the changed settings, to copy into a report |
| `alife`          | The nearest objects and squads, and recent events of the A-Life         |
| `audio`          | Volumes, playing sounds and music                                       |
| `cache`          | What the game keeps between runs                                        |
| `falls`          | Creatures that were knocked down or killed                              |
| `graphics`       | Frame times, memory and the settings of the picture                     |
| `inspector`      | One object with everything the game knows of it                         |
| `items`          | Every item of the game, with a button that gives it to you              |
| `paths`          | Creatures on their way somewhere, and what blocks them                  |
| `state_machines` | State machines of the world, such as quests, and the state of each      |
| `weather`        | Weather, time of day and how fast time passes                           |

Panels also open from the console, as in [`panel weather`](/game/console/general#panel).

## Move around freely

- Press N, or enter [`noclip`](/game/console/general#noclip), to fly through walls. Space rises, Left Ctrl sinks and
  Left Shift speeds up. Press N again to walk.
- [`camera free`](/game/console/camera#camera-free) flies a camera and leaves the player where they stand. The mouse
  wheel changes its speed, and Escape ends the flight. It works while the game is paused.
- [`travel`](/game/console/general#travel) moves the player to another level, as in `travel jupiter`.

## Find and change things

| Command                                                                                    | Effect                                             |
| ------------------------------------------------------------------------------------------ | -------------------------------------------------- |
| [`find`](/game/console/general#find)` stalker`                                             | Lists objects by part of their name, with their id |
| [`inspect`](/game/console/general#inspect)` <id>`                                          | Opens an object in the inspector                   |
| [`action give_item`](/game/console/action#action-give_item)` <object> medkit`              | Gives a creature an item; `actor` is you           |
| [`action apply_effect`](/game/console/action#action-apply_effect)` <object> <effect>`      | Puts an effect on a creature, as an item does      |
| [`action set_attribute`](/game/console/action#action-set_attribute)` <object> satiety 0.2` | Sets how fed a creature is, or another attribute   |
| [`time`](/game/console/time#time)` 21:00`                                                  | Moves the game forward to a time of day            |
| [`weather set`](/game/console/weather#weather-set)` <cycle>`                               | Changes the weather                                |
| [`logic rules`](/game/console/logic#logic-rules)                                           | Lists the rules of the world and whether they ran  |

## See what the game sees

- [`draw`](/game/console/general#draw) shows squads, smart terrains, volumes, paths and other hidden data in the view.
  Alone, it lists them with their colors.
- [`view debug`](/game/console/general#view-debug) replaces the picture with one of its parts, such as normals or light.
- [`pause`](/game/console/general#pause) and [`step`](/game/console/general#step) hold the game and move it on by single
  ticks. The game makes 100 ticks a second.
