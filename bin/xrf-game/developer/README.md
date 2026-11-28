# xrf-game-developer

The game's developer layer: an [egui](https://github.com/emilk/egui) interface drawn over the game in development
builds. It shows a readout in the window's bottom right corner always (the frame rate and time, the drawn size and its
antialiasing, what scales the scene where it renders at another size, and the game's tick), and the console as a
drawer from the top while it is open, as X-Ray's, id Tech's and Unreal's consoles open.

The layer uses egui's core alone, with no integration crate. The game feeds it the platform's events and builds it on
the main thread; `DeveloperLayer::build` returns a `DeveloperFrame`, egui's tessellated meshes and texture changes in
the renderer's own `RenderLayer` types, which the renderer's layer pass draws at the end of the window's pass.

- The console key (the key left of 1, scancode 53) opens and closes the console. Open, the layer takes the keyboard
  and mouse from the game, and the game frees the cursor and accepts text.
- The drawer runs nothing itself: a line entered is handed to the game (`DeveloperConsole::take_entered`), which runs
  it through `xrf-game-console` and pushes back entries (`DeveloperEntry`, of a `DeveloperEntryKind`: a log record
  with its level and target, the line echoed, its answer, or its failure). Its `DeveloperLog` keeps the last 5,000 in
  a ring, a row a line of text, which ones show worked out as each entry comes and again only when the filter
  changes; it names no egui type. `DeveloperLogView` draws it, laying out only the rows in view, and holds whether the
  filter's field has the keyboard. The filter (`DeveloperFilter`: a minimum level, the answers alone or every kind,
  text matched against message and target, case aside) has one row above the rows, info and up and every kind by
  default; Control and L steps the level down (info, debug, error, warn), Control and O switches to the answers alone
  and back, Control and F gives the filter's text field the keyboard and back (Enter also gives it back), each also
  by a click. Rows take the style's own colours: errors and failures its error colour, warnings its warning colour,
  debug weak, a line entered strong.
  As a line is typed the game is told (`take_typed`) and answers with suggestions (`DeveloperSuggestion`: the text and
  a hint), listed in a popup under the field, twelve at a time. Up and Down pick among them, and walk through the last
  100 lines entered while none show or a recalled line shows; Tab takes the one picked, or hands the line to the game
  to complete as far as it can (`take_completing`, answered by `complete`), the cursor left at the end.
- Copy and paste, as an integration of egui gives them: Control and C, X and V are egui's copy, cut and paste. A copy
  or cut takes a field's selection, or text selected across the labels in view (egui's own); where a copy is asked
  and nothing copied, it takes every row that shows, all of them, as drawn (`DeveloperLog::format_shown`: a record
  after its level, a line entered after `>`, no target), made only then. `take_copied` hands the game what to put on
  the clipboard after a build; a paste is noted (`take_paste_asked`), the game reads the clipboard only then and hands
  its text to `paste`, which the field with the keyboard takes.
- While the game's level loads, `build` takes a `DeveloperLoading` (a title, progress from 0 to 1, a detail line) and
  draws it over the whole window in the readouts' place, the drawer still opening over it; the picture given by
  `set_loading_picture` (`DeveloperPicture`, decoded RGBA) shows above the bar and is freed once a frame is built with
  no loading view. It stands in until the game has its own interface.
- Mouse positions arrive in the window's coordinates and are turned into egui's points with the window's pixel density
  and scale.
- Texture changes must reach the renderer before the layer that uses them, and none may be skipped.
