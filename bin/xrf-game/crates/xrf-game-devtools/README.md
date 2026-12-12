# xrf-game-devtools

The game's developer tools, drawn over the game in development builds: a frame readout in the top left corner
(frame rate and time, process commit and private working set, GPU memory, drawn size, antialiasing, scene scaling, game
tick, tick and main thread costs) and a camera readout in the bottom right, and in tools mode a menu bar across the
top. The console opens as a drawer under it, and developer panels open as windows over the game.

## How it works

The tools own no egui context. They are painted inside the game's one egui host (`xrf-game-overlay`), which the game
joins them to: no domain crate depends on another. `DevtoolsLayer` keeps the tools' own state: the console, whether
its drawer is open (`set_open`), the panels' windows, and where the last build showed the strips (`get_layout`,
`DevtoolsLayout`). Each build lends a `DevtoolsBuild` with the readouts' lines, the open panels, the menu bar and
whether tools mode is on. The host calls it stage by stage as it lays its work area out:

- `show_top`: the menu bar in tools mode, then the drawer under it at 40% of the window's height.
- `show_readouts`: the readouts in the work area's corners (`DevtoolsReadouts`), which the host keeps clear.
- `show_panels`: the panels in the room between.

Models (`DevtoolsMenuBar`, `DevtoolsLog`, panel models) name no egui type; views draw them.

## Keyboard and mouse

`DevtoolsKeys` names the tools' keys, read before anything else takes input: `find_press` gives the `DevtoolsKey` a
press asks for, and `is_own` keeps its repeats and releases from the game too. The host turns the rest into egui
input while anything holds it, and its Escape shuts the drawer first.

| Key                       | Action                                                                      |
| ------------------------- | --------------------------------------------------------------------------- |
| Console key (scancode 53) | Opens or closes the drawer; its character (`CONSOLE_TEXT`) is never typed.  |
| F10 (scancode 67)         | Asks the game to switch tools mode.                                         |
| Pause/Break (scancode 72) | Asks the game to switch pause, whatever holds input.                        |
| Control+L / Control+O     | Steps the log filter level down / switches to answers only.                 |
| Control+F                 | Moves the keyboard to the log filter field and back; Enter also returns it. |
| Up / Down, Tab            | Picks a suggestion or recalls the last 100 lines; Tab completes.            |

With the drawer shut, only a panel's field can take typing.

## Parts

- **Menu bar** (`DevtoolsMenuBar`, drawn by `DevtoolsMenuBarView`): shown in tools mode only. Menus hold items with a
  label, the console line a click asks for (shown as its hint) and an optional check. A click keeps the line for the
  game (`take_asked`) and closes the menu; leaving tools mode closes an open menu.
- **Console drawer** (`DevtoolsConsole`): runs nothing itself. An entered line goes to the game (`take_entered`), which
  runs it through `xrf-game-console` and pushes back entries (`DevtoolsEntry`: log record, echoed line, answer or
  failure). `DevtoolsLog` keeps the last 5,000 in a ring and `DevtoolsLogView` draws only rows in view. The filter
  (`DevtoolsFilter`) holds a minimum level, answers-only mode and a case-insensitive text matched against message and
  target. While typing, the game is told (`take_typed`) and answers with suggestions (`DevtoolsSuggestion`), listed up
  to twelve over the field; Tab without a pick asks the game to complete (`take_completing`, answered by `complete`).
  A copy with nothing selected copies every shown row as drawn (`DevtoolsLog::format_shown`).
- **Panels** (`DevtoolsPanels`, each a `DevtoolsPanel` of a `DevtoolsPanelKind`): the game owns each view, lends open
  panels to each build (`DevtoolsBuild::panels`) and takes back those closed (`take_closed`). Open panels form a row
  from the right in opening order (`DevtoolsPanelRow`); each is as wide as its content has been since it opened, and a
  row wider than the work area squeezes its widest panels, which then scroll sideways. A panel dragged by its title
  floats until shut. Panels take the mouse only while the host holds it, which takes up to `DevtoolsPanels::PASSES`
  egui passes a build as an opening panel measures itself. Sections open and shut under headers (`DevtoolsSection`);
  a read of the running game shows its age (`DevtoolsAnswerAge`).

Shared panel controls: `DevtoolsField` (one-line text field that answers on Enter), `DevtoolsCombo` (list with an
empty choice, `DevtoolsComboEmpty`, answering `DevtoolsComboPick`), `DevtoolsDrag` (drag value answered on release
or Enter) and `DevtoolsTable` (monospace columns, text left and numbers right; `DevtoolsTableView::show_clickable`
makes rows clickable). Panels report what was asked through `take_asked`, and the game applies it as the console does.

Each panel draws a model the game fills:

- `DevtoolsGraphicsPanel` (`DevtoolsGraphics`): frame times, phases, ticks, main thread, GPU passes, sizes, counts,
  memory, render graph and settings. A setting the renderer describes (`RenderSettingField`) is a switch, a slider
  within its bounds or a list of its choices; the rest are text fields.
- `DevtoolsWeatherPanel` (`DevtoolsWeather`): day and weather, cycles, effects, pause and step, time of day, time
  factor and weather mix.
- `DevtoolsAlifePanel` (`DevtoolsAlife`): A-Life state, nearest online objects, last update, nearby squads and
  events; rows are clickable.
- `DevtoolsInspectorPanel` (`DevtoolsInspector`): the picked object's Object, Place, Relations, Schedule and Concerns
  sections, and a creature's Health.
- `DevtoolsAudioPanel` (`DevtoolsAudio`): volumes, level sound state, voices, music track choice, ambient channels,
  mixer and acoustics.

A control that cannot be used now is drawn disabled under its reason.

## Checks

Run `cargo test --locked -p xrf-game-devtools` from the repository root, or `cargo make check-game` for every game
crate.
