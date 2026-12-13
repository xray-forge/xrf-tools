# xrf-game-ui

The player's own screens, as opposed to the developer tools: the HUD, the main menu, the inventory window and the search
window. Each screen is a plain model the game fills and a view that paints it into an `egui::Ui` it is lent. The crate
owns no egui context and does not know who hosts it.

## How it works

- **Hosted, never hosting.** The renderer takes one UI overlay per viewport, and two egui contexts cannot share it, so
  these screens are painted inside the one host's build ([xrf-game-overlay](../xrf-game-overlay/README.md)). The game
  adapts these views to the host's `OverlayContent`, so neither crate depends on the other.
- **Models name no egui type.** `UiHud`, `UiHudBar` and `UiCrosshair` are data; `UiHudView` paints them.
- **Answers from every pass.** The host may run a build more than once while egui settles a layout, with input only in
  the first pass, so each view adds up the actions from every call.

## Screens

| Screen           | View                    | Contents                                                                                                                                       |
| ---------------- | ----------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------- |
| HUD              | `UiHudView::show`       | Crosshair at the centre, weapon readout bottom right, condition bars and effects bottom left, quick slots bottom centre. Clicks pass through.  |
| Inventory window | `UiInventoryView::show` | Weight, quick slots and items, each with its picture, name, section and details. Answers use, drop, set or clear a quick slot, and close.      |
| Search window    | `UiSearchView::show`    | Your items and weight on the left, the box's or body's on the right. Answers take, put, take all, close.                                       |
| Main menu        | `UiMainMenuView::show`  | A centred column of buttons, each hinting the console line it runs or opening the saves window (`take_asked`).                                 |
| Saves window     | `UiSavesView::show`     | The saves, newest first, each with its thumbnail, Load and Delete (confirmed in its row), then a name field with Save and Back (`take_asked`). |

Over a running game, `UiMainMenuView::dim` darkens the whole window under the menu. The game hides the menu in tools
mode and while a level loads.

An item's picture is `UiItemPicture`: its size in inventory cells and the URI of an image the host leased. The view
sizes it by cells alone (`UiItemPictureView`), so a sharper image draws at the same size, only finer.

**Trap:** a new `egui::Area` paints nothing in its first build while egui sizes it, so a test of one must build twice.
`tests/fixtures.rs` clicks a button by its accessibility label after three builds, since a new window moves once.

## Checks

Run `cargo test --locked -p xrf-game-ui` from the repository root.
