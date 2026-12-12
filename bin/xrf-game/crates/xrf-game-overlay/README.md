# xrf-game-overlay

The one [egui](https://github.com/emilk/egui) interface over the game: the host every screen and tool is painted in.
The renderer takes one UI overlay a viewport, and two egui contexts cannot share it (both claim egui's font texture), so
the developer tools (`xrf-game-devtools`) and the player's screens (`xrf-game-ui`) are lent to this host's builds
rather than built in contexts of their own. The game joins them: no domain crate depends on another.

## How it works

The host uses egui's core alone, with no integration crate. The game feeds it platform events on the main thread
(`OverlayHost::take`) and calls `build` with an `OverlayBuild` (view, holds, loading view, notice, pause) and the
content it lends (`OverlayContent`). The build returns an `OverlayFrame`: tessellated meshes and texture changes as
the renderer's `RenderUiOverlay` types, drawn by the renderer's UI overlay pass at the end of the window pass.
`get_build_times` reports the egui run and tessellation cost.

- **Holds are read, never kept.** What holds the keyboard and mouse (`OverlayHolds`: the drawer, tools mode, a
  player's screen, the main menu) is owned by whoever opens each and given on every event and build. While any holds,
  the host keeps keys, text and mouse from the game and turns them into egui input; else it passes them on. Escape asks
  the hold in front closed (`OverlayTaken::CloseAsked`), in `OverlayHold::ORDER`: drawer, tools, screen, menu. The
  owner closes it. Modifiers are tracked whatever holds, and focus loss lets them all go.
- **The work area** (`OverlayWorkArea`, `get_work_area`): each build lays out once from the top. The content's strips
  come first (`show_top`), then its corner blocks in what they leave (`show_corners`), the player's screens clear of
  the corners (`show_screens`), the notice beside the top left corner, the paused banner at the screen's centre, the
  panels' room between the corners and the notice (`show_panels`), the content's front (`show_front`) and the toast.
  The content's back (`show_back`) paints under all of it.
- **Multi-pass builds.** A build may take several egui passes (`OverlaySetup::passes`) as content measures itself, and
  input reaches the first alone, even one egui discards: content adds each call's clicks.
- **The loading view** (`OverlayLoading`): covers the window while a level loads, under the strips and the notice;
  nothing else shows. An image from `set_loading_picture` (`OverlayImage`, RGBA) shows above the progress bar and is
  freed after the first build without a load.
- **The notice**: text the game gives, such as window input being off, in the warning colour beside the top left
  corner, over a load too. **The toast** (`OverlayToast`): a line shown 4 s at the bottom middle, in the error colour
  on failure; the drawer opening lets it go, as its log shows every answer.
- **Clipboard**: Control with C or X copies or cuts a field's selection; a copy with nothing selected is
  `OverlayCopy::Unselected`, which the game answers (the console copies its shown rows). `take_copied` hands it over
  after a build; a paste is noted (`take_paste_asked`) and the game passes the clipboard text to `paste`.
- **View clicks** (`OverlayViewClick`): a left click on the free work area outside every window, block and popup,
  while a picking hold (the drawer or tools mode) is on and no load shows, is kept in points for the game to pick by
  (`take_view_click`). A click while a menu or list is open only closes it.
- Mouse positions arrive in window coordinates and are converted to egui points with the window's pixel density and
  scale. Texture changes must reach the renderer before the frame that uses them, and none may be skipped.
- **Trap:** a new `egui::Area` paints nothing in its first build while egui sizes it, so a test of one builds twice.

## Checks

Run `cargo test --locked -p xrf-game-overlay` from the repository root, or `cargo make check-game` for every game
crate.
