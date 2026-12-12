# xrf-game-developer

The game's developer layer: an [egui](https://github.com/emilk/egui) interface drawn over the game in development
builds. It always shows a frame readout in the top left corner (frame rate and time, process commit and private working
set, GPU memory, drawn size, antialiasing, scene scaling, game tick, tick and main thread costs) and a camera readout in
the bottom right. Tools mode adds a menu bar across the top, the console opens as a drawer under it, developer panels
open as windows over the game, and the game's main menu shows centred while the game holds it open.

## How it works

The layer uses egui's core alone, with no integration crate. The game feeds it platform events on the main thread and
calls `DeveloperLayer::build` with a `DeveloperBuild` (view, readouts, open panels, menu bar, main menu, loading view,
and an overlay painted under everything: another crate's screens lent through `DeveloperOverlay`, the player's HUD
and inventory window, which keep their clicks). While the game sets a screen on (`set_screen`) the layer holds input,
and Escape asks it closed after the drawer and tools mode, before the main menu.
The build returns a `DeveloperFrame`: tessellated meshes and texture changes as the renderer's `RenderUiOverlay` types,
drawn by the renderer's UI overlay pass at the end of the window pass. `get_build_times` reports the egui run and
tessellation cost.

Each build lays out its parts once from the top (`DeveloperWorkArea`, `get_work_area`): the menu bar, the drawer, the
two readouts, an optional notice beside the frame readout, and the panel area between the readouts. Panels give way in
height, so they never cover a readout or the notice.

Rules the game relies on:

- Mouse positions arrive in window coordinates and are converted to egui points with the window's pixel density and
  scale.
- Texture changes must reach the renderer before the layer that uses them, and none may be skipped.
- Models (`DeveloperMenuBar`, `DeveloperMainMenu`, `DeveloperToast`, `DeveloperLog`, panel models) name no egui type;
  views draw them.

## Keyboard and mouse

| Key                        | Action                                                                               |
| -------------------------- | ------------------------------------------------------------------------------------ |
| Console key (scancode 53)  | Opens or closes the drawer.                                                          |
| F10 (scancode 67)          | Asks the game to switch tools mode (`take_tools_asked`; the game calls `set_tools`). |
| Escape                     | Shuts the drawer, else leaves tools mode, else asks the menu closed, else passes on. |
| Pause/Break (scancode 72)  | Always asks the game to switch pause (`take_pause_asked`).                           |
| Control+L / Control+O      | Steps the log filter level down / switches to answers only.                          |
| Control+F                  | Moves the keyboard to the log filter field and back; Enter also returns it.          |
| Up / Down, Tab             | Picks a suggestion or recalls the last 100 lines; Tab completes.                     |
| Control+C / Control+X / +V | Copy, cut and paste.                                                                 |

While the drawer is open, tools mode is on or the main menu shows (`set_menu`), the layer takes every keyboard and
mouse event, and the game frees the cursor and accepts text. Escape over the main menu alone asks it closed
(`take_menu_close_asked`). With the drawer shut, only a panel's field can take typing.

A left click on the free work area (no panel, readout or menu) while the drawer is open or tools mode is on, and no load
shows, belongs to the view: it is kept in points (`DeveloperViewClick`) for the game to pick by (`take_view_click`). A
click while a menu or list is open only closes it.

## Parts

- **Menu bar** (`DeveloperMenuBar`, drawn by `DeveloperMenuBarView`): shown in tools mode only. Menus hold items with a
  label, the console line a click asks for (shown as its hint) and an optional check. A click keeps the line for the
  game (`take_asked`) and closes the menu; leaving tools mode closes an open menu.
- **Main menu** (`DeveloperMainMenu`, drawn by `DeveloperMainMenuView`): a centred column of buttons, each with the
  console line a click asks for as its hint, kept for the game (`take_asked`). Over a game it dims the whole window
  under everything the layer draws. Tools mode and a loading view hide it.
- **Toast** (`DeveloperToast`): the answer of a line the game's tools ran, shown 4 s at the bottom middle while the
  drawer is shut, in the error colour on failure. The next toast replaces it; opening the drawer dismisses it.
- **Notice** (`DeveloperBuild::notice`): text the game gives, such as window input being off, shown in the warning
  colour beside the frame readout for as long as the game gives it, including over the loading view. Clicks pass
  through it.
- **Console drawer** (`DeveloperConsole`): runs nothing itself. An entered line goes to the game (`take_entered`), which
  runs it through `xrf-game-console` and pushes back entries (`DeveloperEntry`: log record, echoed line, answer or
  failure). `DeveloperLog` keeps the last 5,000 in a ring and `DeveloperLogView` draws only rows in view. The filter
  (`DeveloperFilter`) holds a minimum level, answers-only mode and a case-insensitive text matched against message and
  target. While typing, the game is told (`take_typed`) and answers with suggestions (`DeveloperSuggestion`), listed up
  to twelve over the field; Tab without a pick asks the game to complete (`take_completing`, answered by `complete`).
- **Clipboard**: a copy with nothing selected copies every shown row as drawn (`DeveloperLog::format_shown`).
  `take_copied` hands the game the text after a build; a paste is noted (`take_paste_asked`) and the game passes the
  clipboard text to `paste`.
- **Panels** (`DeveloperPanels`, each a `DeveloperPanel` of a `DeveloperPanelKind`): the game owns each view, lends open
  panels to each build (`DeveloperBuild::panels`) and takes back those closed (`take_closed`). Open panels form a row
  from the right in opening order (`DeveloperPanelRow`); each is as wide as its content has been since it opened, and a
  row wider than the work area squeezes its widest panels, which then scroll sideways. A panel dragged by its title
  floats until shut. Panels take the mouse only while the drawer is open or tools mode is on. Sections open and shut
  under headers (`DeveloperSection`); a read of the running game shows its age (`DeveloperAnswerAge`).
- **Loading view** (`DeveloperLoading`: title, progress from 0 to 1, detail line): drawn over the whole window while a
  level loads, with the menu bar and drawer above it. An image from `set_loading_picture` (`DeveloperImage`, RGBA) shows
  above the progress bar and is freed after the first build without a loading view.

Shared panel controls: `DeveloperField` (one-line text field that answers on Enter), `DeveloperCombo` (list with an
empty choice, `DeveloperComboEmpty`, answering `DeveloperComboPick`), `DeveloperDrag` (drag value answered on release
or Enter) and `DeveloperTable` (monospace columns, text left and numbers right; `DeveloperTableView::show_clickable`
makes rows clickable). Panels report what was asked through `take_asked`, and the game applies it as the console does.

Each panel draws a model the game fills:

- `DeveloperGraphicsPanel` (`DeveloperGraphics`): frame times, phases, ticks, main thread, GPU passes, sizes, counts,
  memory, render graph and settings. A setting the renderer describes (`RenderSettingField`) is a switch, a slider
  within its bounds or a list of its choices; the rest are text fields.
- `DeveloperWeatherPanel` (`DeveloperWeather`): day and weather, cycles, effects, pause and step, time of day, time
  factor and weather mix.
- `DeveloperAlifePanel` (`DeveloperAlife`): A-Life state, nearest online objects, last update, nearby squads and
  events; rows are clickable.
- `DeveloperInspectorPanel` (`DeveloperInspector`): the picked object's Object, Place, Relations, Schedule and Concerns
  sections, and a creature's Health.
- `DeveloperAudioPanel` (`DeveloperAudio`): volumes, level sound state, voices, music track choice, ambient channels,
  mixer and acoustics.

A control that cannot be used now is drawn disabled under its reason.

## Checks

Run `cargo test --locked -p xrf-game-developer` from the repository root, or `cargo make check-game` for every game
crate.
