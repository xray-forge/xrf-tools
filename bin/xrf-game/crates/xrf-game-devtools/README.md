# xrf-game-devtools

The game's developer tools, drawn over the game:

- a frame readout in the top left: frame rate and time, memory, GPU memory, resolution, antialiasing, scene scaling,
  game tick, and tick and main-thread costs;
- a camera readout in the bottom right;
- in tools mode, a menu bar across the top;
- the console, which opens as a drawer under the menu bar;
- developer panels, which open as windows over the game.

## How it works

The tools own no egui context. They are painted inside the game's single egui host
([xrf-game-overlay](../xrf-game-overlay/README.md)), and the game connects the two, so neither crate depends on the
other.

`DevtoolsLayer` keeps the state between builds: the console and its drawer, the panels' windows, and the places of the
strips (`DevtoolsLayout`). Each build lends a `DevtoolsBuild` with the readout lines, the open panels, the menu bar and
whether tools mode is on. The host calls it in stages:

1. `show_top`: the menu bar in tools mode, then the drawer under it at 40% of the window height.
2. `show_readouts`: the readouts in the screen corners.
3. `show_panels`: the panels in the space between.

Models (`DevtoolsMenuBar`, `DevtoolsLog`, the panel models) name no egui type; separate views draw them.

## Keys

`DevtoolsKeys` reads the tools' keys before anything else takes input. The host turns other input into egui input while
the tools hold it, and Escape closes the drawer first.

| Key                       | Action                                                                                    |
| ------------------------- | ----------------------------------------------------------------------------------------- |
| Console key (scancode 53) | Open or close the drawer. Its character is never typed.                                   |
| F10 (scancode 67)         | Request a switch of tools mode.                                                           |
| Enter                     | Run the line as it stands.                                                                |
| Tab / Shift+Tab           | Complete the line as far as its matches agree, then go through the suggestions / go back. |
| Up / Down                 | Go through the suggestions while they show, else through the last 100 lines.              |
| Right, or typing          | Edit on from the suggestion in the line.                                                  |
| Escape                    | Hide the suggestions and restore the typed line; with none showing, close the drawer.     |
| Page Up / Page Down       | Scroll the log by a page. The mouse wheel scrolls it too.                                 |
| Ctrl+Home / Ctrl+End      | Scroll the log to its oldest / newest row.                                                |
| Ctrl+L / Ctrl+O           | Lower the log filter level / show answers only.                                           |
| Ctrl+F                    | Move the keyboard to the log filter field and back; Enter also returns.                   |

The console's line keeps the keyboard while the drawer is open; only Ctrl+F and a click on the filter's or a panel's
field take it away. With the drawer closed, only a panel's field can take typing.

## Parts

- **Menu bar** (`DevtoolsMenuBar`): shown in tools mode only. Each item has a label, the console line it runs (shown as
  its hint) and an optional check mark. A click queues the line for the game (`take_asked`) and closes the menu.
- **Console drawer** (`DevtoolsConsole`): a log over the typed line. It runs nothing itself: the game takes each entered
  line (`take_entered`), runs it through [xrf-game-console](../xrf-game-console/README.md) and pushes back log records,
  echoed lines, answers and failures.
  - `DevtoolsLog` keeps the last 5,000 entries and draws only the visible rows. Entering a line scrolls to the newest.
  - The filter has a minimum level, an answers-only mode and a text matched against message and target, ignoring case.
  - While you type, the game answers with suggestions, twelve shown at once. The picked one is written into the line, so
    Enter runs the line as shown. Down past the newest entered line restores the one being typed.
  - Copying with nothing selected copies every shown row.
- **Panels** (`DevtoolsPanels`): the game owns each panel's view, lends open panels to each build and takes back closed
  ones (`take_closed`).
  - Open panels form a row from the right, in opening order. Each keeps the greatest width its content has needed since
    it opened. When the row does not fit, the widest panels are narrowed and scroll sideways.
  - A panel dragged by its title floats until closed.
  - Sections fold under headers, and a read of the running game shows its age.
  - A control that cannot be used now is drawn disabled, with the reason.

Panels share these controls: `DevtoolsPropertyList` (labels with their values in one column), `DevtoolsField` (a
one-line field entered with Enter), `DevtoolsCombo` (a list with an empty choice), `DevtoolsDrag` (a drag value sent on
release or Enter) and `DevtoolsTable` (monospace columns, optionally with clickable rows). The game takes a panel's
requests with `take_asked` and applies them as console lines.

| Panel                        | Shows                                                                                       |
| ---------------------------- | ------------------------------------------------------------------------------------------- |
| `DevtoolsAboutPanel`         | What the running instance is, as titled rows, and a button that copies them all.            |
| `DevtoolsAlifePanel`         | A-Life state, nearest online objects and squads, the last update and events.                |
| `DevtoolsAudioPanel`         | Audio settings, level sound, voices, music track, ambient channels, mixer and acoustics.    |
| `DevtoolsCachePanel`         | Whether caching is on, the folder and its size, and what each store read, wrote and holds.  |
| `DevtoolsCreaturesPanel`     | `paths` or `falls`: a summary and the creatures nearest the player.                         |
| `DevtoolsGraphicsPanel`      | Frame times, ticks, main thread, GPU passes, sizes, counts, memory, render graph, settings. |
| `DevtoolsInspectorPanel`     | The picked object's details, and a creature's health, effects, attributes and memory.       |
| `DevtoolsItemsPanel`         | Every item by category with its picture, name and brief, a filter, and Give with a count.   |
| `DevtoolsStateMachinesPanel` | Every state machine with its state, and the graph and transitions of the clicked one.       |
| `DevtoolsWeatherPanel`       | Day and weather, cycles, effects, pause and step, time of day and time factor.              |

### Settings rows

The graphics and audio panels draw their settings as rows (`panel/settings/`). A setting's schema selects its control: a
switch, a slider within its bounds, a list of labelled choices, or a value per entry of a list. A setting that may be
unset also offers its none word. A supplied choice whose words the game has not listed yet shows as text.

A setting that differs from the preset the settings start from (`DevtoolsSettingReference`) has a reset beside it, whose
hint names the preset and the value. A double click on a slider's rail resets it too, to unset where the preset leaves
it so.

## Checks

Run `cargo test --locked -p xrf-game-devtools` from the repository root, or `cargo make check-game` for every game
crate.
