use crate::layer::devtools_layer::DevtoolsLayer;
use crate::layer::devtools_layout::DevtoolsLayout;
use crate::layer::devtools_readouts::DevtoolsReadouts;
use crate::menu_bar::devtools_menu_bar::DevtoolsMenuBar;
use crate::menu_bar::devtools_menu_bar_view::DevtoolsMenuBarView;
use crate::panel::devtools_panel::DevtoolsPanel;

/// The tools lent to one build of the game's egui host, shown stage by stage as the host lays its work area out:
/// the strips across the top (`show_top`), the readouts in the work area's corners (`show_readouts`) and the panels in
/// the room between (`show_panels`). The host may run a build more than once while egui settles a layout.
pub struct DevtoolsBuild<'a> {
  pub layer: &'a mut DevtoolsLayer,
  /// Frame readout lines, top left.
  pub frame: &'a [String],
  /// Camera readout lines, bottom right.
  pub camera: &'a [String],
  /// Open panel views lent for the build; the game owns and fills each.
  pub panels: Vec<&'a mut dyn DevtoolsPanel>,
  /// Menu bar lent for the build; the game owns and fills it in tools mode.
  pub menu_bar: Option<&'a mut DevtoolsMenuBar>,
  /// Whether tools mode is on, as the game holds it, which shows the menu bar.
  pub is_tools: bool,
}

impl<'a> DevtoolsBuild<'a> {
  /// Window height share of the open console drawer.
  const CONSOLE_SHARE: f32 = 0.4;

  /// Creates a bare build of `layer`: no readouts, panels or menu bar, tools mode off.
  pub fn of(layer: &'a mut DevtoolsLayer) -> Self {
    Self {
      layer,
      frame: &[],
      camera: &[],
      panels: Vec::new(),
      menu_bar: None,
      is_tools: false,
    }
  }

  /// Shows the strips across the top of `ui`: the menu bar in tools mode, then the drawer under it when open, keeping
  /// where they stand (`DevtoolsLayer::get_layout`). Leaving tools mode closes a menu open in the bar, as egui lets go
  /// of a popup not shown.
  pub fn show_top(&mut self, ui: &mut egui::Ui) {
    let height: f32 = ui.ctx().content_rect().height();
    let fill: egui::Color32 = egui::Color32::from_black_alpha(220);
    let menu_bar: Option<&mut DevtoolsMenuBar> = self.menu_bar.as_deref_mut();
    let menu_bar: Option<egui::Rect> = self.is_tools.then(|| {
      egui::Panel::top("devtools_menu_bar")
        .frame(egui::Frame::new().fill(fill).inner_margin(4.0))
        .show(ui, |ui| {
          if let Some(menu_bar) = menu_bar {
            DevtoolsMenuBarView::show(ui, menu_bar);
          }
        })
        .response
        .rect
    });
    // A drawer under the menu bar, full width, as X-Ray's, id Tech's and Unreal's consoles open, shown whole at once at
    // a fixed height: a panel sized from its content would shrink by its margin every frame. Closing it is the console
    // key's or Escape's.
    let mut suggestions: Option<egui::Rect> = None;
    let is_open: bool = self.layer.is_open();
    let console = self.layer.get_console_mut();
    let drawer: Option<egui::Rect> = is_open.then(|| {
      egui::Panel::top("devtools_console")
        .exact_size(height * Self::CONSOLE_SHARE)
        .frame(egui::Frame::new().fill(fill).inner_margin(8.0))
        .show(ui, |ui| suggestions = console.show(ui))
        .response
        .rect
    });

    self.layer.set_layout(DevtoolsLayout {
      menu_bar,
      drawer,
      suggestions,
    });
  }

  /// Shows the frame readout top left and the camera readout bottom right of `free`, the work area the strips leave,
  /// returning where they stand; nothing for a readout without lines.
  pub fn show_readouts(&mut self, ui: &mut egui::Ui, free: egui::Rect) -> DevtoolsReadouts {
    DevtoolsReadouts {
      frame: Self::show_block(
        ui,
        "devtools_frame",
        egui::Align2::LEFT_TOP,
        egui::vec2(8.0, free.top() + 8.0),
        self.frame,
      ),
      camera: Self::show_block(
        ui,
        "devtools_camera",
        egui::Align2::RIGHT_BOTTOM,
        egui::vec2(-8.0, -8.0),
        self.camera,
      ),
    }
  }

  /// Shows the lent panels as windows within `room`.
  pub fn show_panels(&mut self, ui: &egui::Ui, room: egui::Rect) {
    self.layer.get_panels_mut().show(ui.ctx(), room, &mut self.panels);
  }

  /// Draws `lines` on a dark backing anchored to a window corner by `anchor` with `offset`, returning the rect; nothing
  /// without lines.
  fn show_block(
    ui: &mut egui::Ui,
    name: &str,
    anchor: egui::Align2,
    offset: egui::Vec2,
    lines: &[String],
  ) -> Option<egui::Rect> {
    if lines.is_empty() {
      return None;
    }

    let shown: egui::InnerResponse<()> = egui::Area::new(egui::Id::unique(name))
      .anchor(anchor, offset)
      .fade_in(false)
      .show(ui.ctx(), |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(160))
          .inner_margin(6.0)
          .corner_radius(3.0)
          .show(ui, |ui| {
            for line in lines {
              ui.add(
                egui::Label::new(
                  egui::RichText::new(line)
                    .monospace()
                    .color(egui::Color32::from_gray(220)),
                )
                .extend(),
              );
            }
          });
      });

    Some(shown.response.rect)
  }
}
