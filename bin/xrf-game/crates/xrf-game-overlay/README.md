# xrf-game-overlay

The single [egui](https://github.com/emilk/egui) interface over the game: the host every screen and tool is painted in.
The renderer takes one UI overlay per viewport, and two egui contexts cannot share it (both claim egui's font texture).
So the developer tools ([xrf-game-devtools](../xrf-game-devtools/README.md)) and the player's screens
([xrf-game-ui](../xrf-game-ui/README.md)) are lent to this host's builds instead of having contexts of their own. The
game connects them, so no domain crate depends on another.

## How it works

The host uses egui's core alone, with no integration crate. On the main thread, the game feeds it platform events
(`OverlayHost::take`) and calls `build` with an `OverlayBuild` (view, holds, loading view, notice, pause) and the
content it lends (`OverlayContent`). The build returns an `OverlayFrame`: meshes and texture changes as the renderer's
`RenderUiOverlay` types, drawn at the end of the window pass. `get_build_times` reports the egui and tessellation cost.

- **Holds** say what takes the keyboard and mouse: the drawer, tools mode, a player screen or the main menu
  (`OverlayHolds`). Whoever opens each one owns it and passes the current holds on every event and build; the host keeps
  none. While anything holds, the host turns keys, text and mouse into egui input instead of passing them to the game.
  Escape asks the front hold to close, in the order drawer, tools, screen, menu (`OverlayHold::ORDER`); its owner closes
  it. Losing focus releases all modifiers.
- **Layout** (`OverlayWorkArea`): each build lays the screen out once, from the top:
  1. the content's strips (`show_top`);
  2. its corner blocks (`show_corners`);
  3. the player's screens, clear of the corners (`show_screens`);
  4. the notice beside the top-left corner and the paused banner at the centre;
  5. the panels between the corners (`show_panels`);
  6. the content's front layer (`show_front`) and the toast.

  The content's back layer (`show_back`) paints under all of it.

- **Multi-pass builds:** a build may take several egui passes (`OverlaySetup::passes`) while content measures itself.
  Input reaches only the first pass, so content adds up the clicks from every call.
- **Images:** screens show images by URI (`egui::Image::new(uri)`), so they name an image and never hold its texture.
  The game leases an `OverlayImage` from `get_images` (`OverlayImages::lease`) and passes the lease's URI to the
  screen. egui uploads the image on its first use and frees it when the lease is dropped. The saves window's thumbnails
  and the loading picture are served this way.
- **Loading view:** covers the window while a level loads, under the strips and the notice. An image set with
  `set_loading_picture` shows above the progress bar and is freed after the first build without a load.
- **Notice and toast:** the notice is a warning-coloured line the game sets, such as "window input is off", shown even
  over a load. The toast (`OverlayToast`) is a line shown for 4 s at the bottom centre, red on failure. Opening the
  drawer dismisses it, since the log shows every answer.
- **Clipboard:** Ctrl+C and Ctrl+X copy or cut a field's selection. A copy with nothing selected is reported as
  `OverlayCopy::Unselected`, and the game decides what to copy (the console copies its shown rows). The game handles
  pastes through `take_paste_asked` and `paste`.
- **View clicks:** a left click on the view outside every window and popup, while the drawer or tools mode is open and
  no load shows, is kept for the game to pick an object (`take_view_click`). A click while a menu is open only closes
  it.
- Mouse positions are converted from window coordinates to egui points with the window's pixel density and scale.
  Texture changes must reach the renderer before the frame that uses them, and none may be skipped.

**Trap:** a new `egui::Area` paints nothing in its first build while egui sizes it, so a test of one must build twice.

## Checks

Run `cargo test --locked -p xrf-game-overlay` from the repository root, or `cargo make check-game` for every game
crate.
