/// Text width in the panels' monospace font, one glyph width per character.
pub(crate) struct DeveloperMonospace;

impl DeveloperMonospace {
  /// Returns the width of `chars` characters in `ui`'s monospace font, in points.
  pub(crate) fn measure(ui: &egui::Ui, chars: usize) -> f32 {
    let font: egui::FontId = egui::TextStyle::Monospace.resolve(ui.style());

    ui.ctx().fonts_mut(|fonts| fonts.glyph_width(&font, ' ')) * chars as f32
  }
}
