# xrf-game-developer

The game's developer layer: an [egui](https://github.com/emilk/egui) interface drawn over the game in development
builds. It shows the frame's readout in the top left corner and the camera's in the bottom right always (the frame
rate and time, the process's commit and private working set beside the GPU's memory, the drawn size and its
antialiasing, what scales the scene where it renders at another size, the game's tick, what its ticks cost and what
the main thread's work costs), tools mode's bar as a strip across the top, and the console as a drawer under it while it is open, as
X-Ray's, id Tech's and Unreal's consoles open.

The layer uses egui's core alone, with no integration crate. The game feeds it the platform's events and builds it on
the main thread; `DeveloperLayer::build` takes a `DeveloperBuild` (the view, the readouts, the panels lent open, the
bar, the load's view) and returns a `DeveloperFrame`, egui's tessellated meshes and texture changes in the renderer's
own `RenderLayer` types, which the renderer's layer pass draws at the end of the window's pass; what egui's run and the
tessellation took is kept for the game to read (`get_build_times`, three clock reads a build). Each build lays its
parts out from the top once (`DeveloperRoom`, `get_room`): the bar's strip, the drawer, the room left, which the toast
and a click on the view take, the two readouts in its corners, a notice beside the frame readout while the game gives
one, and the panels' room between them, as wide as the room and from under the frame readout and the notice to over
the camera readout, so the panels give way in height and never cover any of them.

- The console key (the key left of 1, scancode 53) opens and closes the console; F10 (scancode 67) asks tools mode
  switched (`take_tools_asked`), which the game sets (`set_tools`). While either is on the layer takes the keyboard and
  mouse from the game, every key, text and mouse event, and the game frees the cursor and accepts text; with the drawer
  shut no field is drawn but a panel's, so typing reaches nothing else. Escape shuts the drawer, else asks tools mode
  off, else is left to the game, which pauses by it. Pause/Break (scancode 72) is always kept and asks the game's pause
  switched (`take_pause_asked`), whatever holds the keyboard.
- Tools mode's bar (`DeveloperBar`, drawn by `DeveloperBarView` with egui's `MenuBar`) is a strip across the top,
  shown only in tools mode: `DeveloperMenu`s of `DeveloperMenuItem`s, each a label, the console line a click asks,
  shown on the right as its hint, and a painted check where it is marked. A click keeps the line for the game to take
  (`take_asked`) and closes the menu, as a click outside it does; leaving tools mode closes a menu open in it. Its
  buttons take no keyboard. The model names no egui type.
- A toast (`DeveloperToast`: the line, whether it failed, when it came, shown 4 s; no egui type) shows the answer of a
  line the game's tools ran (the tools key's own line only where it failed) at the middle of the room's bottom while
  the drawer is shut, a failure in the style's error colour; the next replaces it, opening the drawer lets it go, and a
  build past its time drops it.
- A notice (`DeveloperBuild::notice`, text the game gives, as that the window's input plays nothing) stands for as
  long as the game gives it, in the room's top right corner beside the frame readout, wrapped to the width that leaves,
  in the style's warning colour over the panels' windows, clicks passing through; the panels' room starts under the
  lower of it and the frame readout, so the row never covers it (`DeveloperRoom::notice`). It shows over the load's
  view too. A toast is never a notice: it goes in its time.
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
  As a line is typed the game is told (`take_typed`) and answers with suggestions (`DeveloperSuggestion`: the word, a
  hint, and the line taking it makes, so a value past a command's name keeps the words before it), listed in a popup
  over the field, on the drawer's log, so it never covers the readouts or the panels below the drawer; twelve at a
  time, fewer where the window leaves less height over the field. Up and Down pick among them, and walk through the
  last 100 lines entered while none show or a recalled line shows; Tab takes the one picked, or hands the line to the game
  to complete as far as it can (`take_completing`, answered by `complete`), the cursor left at the end.
- Copy and paste, as an integration of egui gives them: Control and C, X and V are egui's copy, cut and paste. A copy
  or cut takes a field's selection, or text selected across the labels in view (egui's own); where a copy is asked
  and nothing copied, it takes every row that shows, all of them, as drawn (`DeveloperLog::format_shown`: a record
  after its level, a line entered after `>`, no target), made only then. `take_copied` hands the game what to put on
  the clipboard after a build; a paste is noted (`take_paste_asked`), the game reads the clipboard only then and hands
  its text to `paste`, which the field with the keyboard takes.
- Panels are windows over the game (`DeveloperPanels`), each a `DeveloperPanel` named by a `DeveloperPanelKind`; the
  game owns each panel's view, fills its model, lends the open ones to each build (`DeveloperBuild::panels`), and takes
  back those a close button shut (`take_closed`). They are laid out again each build in the room the layer leaves
  them, below the bar and the drawer and between the readouts: a row from its right edge in the order they were opened
  (`DeveloperPanelRow`), each held by its top right corner and the next left of it by its real width, so a panel that
  widens pushes those left of it and none covers another; one shut leaves the row, which closes up, and one opened
  again joins it at its left end. No panel sets its width: each is as wide as its content has been since it opened,
  measured from the width its content took rather than the room its scroll was offered, never narrower until shut,
  and starts afresh when opened again; a build in which a window's width changes is laid out again, as egui lays
  it out from where its last width put it. A row wider than the room holds only its widest
  panels to an equal share of what the narrower leave, and those scroll sideways. A panel dragged by its title floats
  where it was dropped until shut. They scroll where taller than the room; they take the mouse only while the drawer
  is open or tools mode is on, as the layer does. Each
  has the drawer's dark translucent fill and monospace text, set for every window so no panel asks for it, and its
  sections under headers that open and shut them (`DeveloperSection`). A panel showing a read of the running game says
  how fresh it is (`DeveloperAnswerAge`). A panel's text field keeps the keyboard a click gave it:
  the console's line takes the keyboard back only while no field outside the drawer holds it, as egui says, and egui
  lets a field's go once it is no longer drawn.
- The graphics panel (`DeveloperGraphicsPanel`) draws a `DeveloperGraphics` the game fills: the recent frame times
  (`DeveloperFrameStrip`, a bar a frame with the median and p99 drawn across), and the latest `RenderFrameReport` read
  into tables (`DeveloperGraphicsTables`, each a `DeveloperTable`: monospace lines, every `DeveloperTableColumn`
  declared text, lined up on the left, or numbers, on the right), in sections a header opens or shuts:
  frame times and phases open, then the game loop's ticks (a `DeveloperTable` the game makes: each span's latest,
  mean and worst milliseconds and the lateness), the main thread (another the game makes: its iteration and the
  layer's build by part, with how many of each came a second), encode groups, the passes' GPU time with a switch that
  times them, sizes, counts, memory (the process's commit and private working set first, a `DeveloperProcessMemory`
  the game sets), the render graph, and the settings, each a text field. What it asks of the settings, a value
  entered or the switch, is kept for the game to take (`take_asked`, a `DeveloperGraphicsAsk`), which sets it as the
  console does. The model names no egui type.
- The weather and time panel (`DeveloperWeatherPanel`) draws a `DeveloperWeather` the game fills: where the day and
  the weather stand, the offered cycles and the effects in combo lists (a cut checkbox, a Stop button), Pause (Resume
  while paused) and Step 1, 10 and 100, the time of day as a field and preset buttons, the next keyframe, the time factor as a drag value sent once the drag ends and
  preset buttons, and the weather's mix as a table; a control that cannot be used now is drawn disabled under its
  reason. What it asks is kept for the game (`take_asked`, a `DeveloperWeatherAsk`), which sets it as the console
  does. A panel's one-line field (`DeveloperField`, shared with the graphics panel's settings) keeps the text typed
  only while it has the keyboard and answers the value Enter entered. A panel's list (`DeveloperCombo`, shared with the
  audio panel's tracks) shows the name picked or its empty word, offered first as a choice of its own or only shown
  (`DeveloperComboEmpty`), its popup in monospace, and answers what was clicked (`DeveloperComboPick`).
- The A-Life panel (`DeveloperAlifePanel`) draws a `DeveloperAlife` the game fills from its read of the loop: how fresh
  it is, then where A-Life stands and the online objects nearest the player open, what its last update did and the
  squads near the player and the Events (what A-Life told, the newest first, from the game's history) shut, the lists
  `DeveloperTable`s. A row of any list clicked is kept for the game to take
  (`take_asked`, a `DeveloperAlifeAsk` naming the list and the row), drawn by `DeveloperTableView::show_clickable`,
  each row backed while hovered.
- The inspector (`DeveloperInspectorPanel`) draws a `DeveloperInspector` the game fills: how fresh its read is, what
  the last pick met, why no object shows or that the one shown is gone, and the object's lines in sections (Object,
  Place, Relations, Schedule, Concerns).
- The audio panel (`DeveloperAudioPanel`) draws a `DeveloperAudio` the game fills: the volumes (`DeveloperVolume`,
  each a drag value from 0 to 1, drawn whether a game runs or not), then from its read of the level's sound how fresh
  it is, why nothing shows or why the audio's side is missing, whether and where the level is heard and its voices (a
  `DeveloperTable`, the loudest first) open, the music with a list of the level's tracks (the one picked by hand, else
  "auto", the schedule's pick; disabled under the reason where none can be picked) and the ambient's channels, the mixer
  with what it refused and its gains, and the acoustics shut. Reasons and long lines wrap, so none sets the panel's
  width. A volume let go of, or a track picked, is kept for the game (`take_asked`, a `DeveloperAudioAsk`), which sets
  it as the console does. A panel's drag value
  (`DeveloperDrag`, shared with the weather panel's time factor) holds what it is dragged or typed to only while held
  and answers the value once let go, by the drag ending or the typing entered.
- While the drawer is open or tools mode is on and no load shows, a left click on the room the bar and the drawer
  leave, where no panel, readout or menu stands, is the view's: one click-sensing widget lies under every window and
  popup, so egui's own hit test gives a click on any of those to them. A click while a menu or a combo list is open
  only closes it. The last such click is kept, in points (`DeveloperViewClick`), for the game to pick by
  (`take_view_click`).
- While the game's level loads, `build` takes a `DeveloperLoading` (a title, progress from 0 to 1, a detail line) and
  draws it over the whole window in the readouts' place, the bar and the drawer still showing over it; the picture
  given by `set_loading_picture` (`DeveloperPicture`, decoded RGBA) shows above the progress bar and is freed once a
  frame is built with no loading view. It stands in until the game has its own interface.
- Mouse positions arrive in the window's coordinates and are turned into egui's points with the window's pixel density
  and scale.
- Texture changes must reach the renderer before the layer that uses them, and none may be skipped.
