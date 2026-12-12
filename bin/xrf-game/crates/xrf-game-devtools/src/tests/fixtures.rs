use crate::layer::devtools_build::DevtoolsBuild;
use crate::layer::devtools_readouts::DevtoolsReadouts;
use crate::panel::devtools_panels::DevtoolsPanels;

/// The view's size in points, at one pixel a point.
pub(crate) const VIEW: egui::Vec2 = egui::vec2(1280.0, 720.0);

/// A bare egui host for the tools alone, laying a build out as the game's host does: the strips, the readouts in the
/// work area they leave, and the panels in the room between the readouts.
pub(crate) struct DevtoolsHost {
  pub(crate) context: egui::Context,
  /// The view's size in points.
  size: egui::Vec2,
  /// Device pixels per point.
  scale: f32,
}

impl DevtoolsHost {
  /// Creates a host over `VIEW` at one pixel a point, taking as many passes as the panels ask.
  pub(crate) fn new() -> Self {
    Self::of(VIEW, 1.0)
  }

  /// Creates a host over `size` points at `scale` device pixels a point.
  pub(crate) fn of(size: egui::Vec2, scale: f32) -> Self {
    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);
    context.options_mut(|options| options.max_passes = DevtoolsPanels::PASSES);

    Self { context, size, scale }
  }

  /// Builds `build` with `events`, returning the vertices it painted and where the readouts stood.
  pub(crate) fn build(&self, build: &mut DevtoolsBuild<'_>, events: Vec<egui::Event>) -> DevtoolsHostBuilt {
    let mut input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)),
      events,
      focused: true,
      ..egui::RawInput::default()
    };

    input
      .viewports
      .entry(egui::ViewportId::ROOT)
      .or_default()
      .native_pixels_per_point = Some(self.scale);

    let mut readouts: DevtoolsReadouts = DevtoolsReadouts::default();
    let mut output: egui::FullOutput = self.context.run_ui(input, |ui| {
      build.show_top(ui);

      let free: egui::Rect = ui.available_rect_before_wrap();

      readouts = build.show_readouts(ui, free);

      let top: f32 = readouts.frame.map_or(free.top(), |frame| frame.bottom());
      let bottom: f32 = readouts.camera.map_or(free.bottom(), |camera| camera.top()).max(top);

      build.show_panels(ui, egui::Rect::from_x_y_ranges(free.x_range(), top..=bottom));
    });

    // No renderer takes the font texture here.
    output.textures_delta.clear();

    DevtoolsHostBuilt {
      vertices: self
        .context
        .tessellate(output.shapes, output.pixels_per_point)
        .into_iter()
        .filter_map(|clipped| match clipped.primitive {
          egui::epaint::Primitive::Mesh(mesh) => Some(mesh.vertices),
          _ => None,
        })
        .flatten()
        .collect(),
      readouts,
    }
  }

  /// Builds `build` twice with no input, as a new area paints nothing in its first build, returning the second.
  pub(crate) fn draw(&self, build: &mut DevtoolsBuild<'_>) -> DevtoolsHostBuilt {
    self.build(build, Vec::new());
    self.build(build, Vec::new())
  }

  /// Clicks `at` within one build, as the bridge does, then builds again.
  pub(crate) fn click(&self, build: &mut DevtoolsBuild<'_>, at: egui::Pos2) {
    let button = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.build(build, vec![egui::Event::PointerMoved(at), button(true), button(false)]);
    self.build(build, Vec::new());
  }
}

/// What one build of `DevtoolsHost` painted, and where the readouts stood.
pub(crate) struct DevtoolsHostBuilt {
  pub(crate) vertices: Vec<egui::epaint::Vertex>,
  pub(crate) readouts: DevtoolsReadouts,
}
