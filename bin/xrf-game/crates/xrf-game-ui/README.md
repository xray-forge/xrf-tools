# xrf-game-ui

The player's own screens, X-Ray's game UI (`CurrentGameUI`) as opposed to the developer tools: the heads-up display, the
main menu, the inventory window and the search window. Each is a plain model the game fills and a view painting it into
an `egui::Ui` it is lent; the crate owns no egui context and knows nothing of who hosts it.

## How it works

- **Hosted, never hosting.** The renderer takes one UI overlay a viewport, and two egui contexts cannot share it (both
  claim egui's font texture), so these screens are painted inside the one host's build (`xrf-game-overlay`). The host
  offers a seam (`OverlayContent`) and the game adapts these views to it: no domain crate depends on another.
- **Models name no egui type.** `UiHud`, `UiHudBar` and `UiCrosshair` are data; `UiHudView` paints them.
- **The HUD** (`UiHudView::show`): X-Ray's wire crosshair at the centre (`CHUDCrosshair`), the readout bottom right
  above the room the host keeps there, and the condition bottom left, lasting effects over bars of health, stamina,
  satiety and radiation (`CUIHudStatesWnd`), each with an optional mark such as bleeding, and the quick slot cells in a
  row bottom centre. Clicks pass through it.
- **The inventory window** (`UiInventoryView::show`): `UiInventory` lists the weight, the quick slots and each item,
  and the view answers the `UiInventoryAction`s clicked (use, drop, set or empty a quick slot, close). The host may run
  a build more than once while egui settles a layout, with input in the first pass alone, so it adds every call's
  answers. `tests/fixtures.rs` clicks a button by its accesskit label after three builds, as a new window moves once.
- **The search window** (`UiSearchView::show`): `UiSearch` lists what the player carries on the left, with its weight,
  and what the searched box or body keeps on the right, as the actor menu's search mode; the view answers the
  `UiSearchAction`s clicked (take, put, take all, close) under the same rule of every call's answers.
- **The main menu** (`UiMainMenuView::show`): `UiMainMenu` holds a centred column of buttons, each with the
  console line a click asks for as its hint, kept for the game (`take_asked`). Over a game, `UiMainMenuView::dim`
  darkens the whole window under everything the host draws; the game hides the menu in tools mode and while a
  level loads.
- **Trap:** a new `egui::Area` paints nothing in its first build while egui sizes it, so a test of one builds twice.
