use crate::layer::devtools_layer::DevtoolsLayer;
use crate::layer::devtools_layout::DevtoolsLayout;
use crate::layer::devtools_readouts::DevtoolsReadouts;
use crate::menu_bar::devtools_menu_bar::DevtoolsMenuBar;
use crate::menu_bar::devtools_menu_bar_view::DevtoolsMenuBarView;
use crate::panel::devtools_panel::DevtoolsPanel;

/// Tools lent to one build of the game's egui host, which shows them in stages: the strips across the top (`show_top`),
/// the readouts in the corners of the area left (`show_readouts`) and the panels between them (`show_panels`).
///
/// The host may run a build several times while egui settles a layout.
pub struct DevtoolsBuild<'a> {
  pub layer: &'a mut DevtoolsLayer,
  /// Frame readout lines, top left.
  pub frame: &'a [String],
  /// Camera readout lines, bottom right.
  pub camera: &'a [String],
  /// Views of the open panels, which the game owns and fills.
  pub panels: Vec<&'a mut dyn DevtoolsPanel>,
  /// Menu bar, which the game owns and fills in tools mode.
  pub menu_bar: Option<&'a mut DevtoolsMenuBar>,
  /// Whether tools mode is on, which shows the menu bar.
  pub is_tools: bool,
}

impl<'a> DevtoolsBuild<'a> {
  /// Height of the open console drawer, as a share of the window's.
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

  /// Shows the strips across the top of `ui`: the menu bar in tools mode, then the open drawer. It keeps their places
  /// for `DevtoolsLayer::get_layout`. Leaving tools mode closes an open menu, as egui drops a popup that is not shown.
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
    // The height is fixed, since a panel sized from its content would shrink by its margin every frame.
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

  /// Shows the frame readout in the top left and the camera readout in the bottom right of `free`, the area the strips
  /// leave, and returns their places. A readout without lines is not shown.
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

  /// Draws `lines` on a dark backing at the `anchor` corner moved by `offset`, and returns the rect; `None` without
  /// lines.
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
