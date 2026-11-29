/// How wide text is in the panels' monospace font, where every character takes one glyph's width.
pub(crate) struct DeveloperMonospace;

impl DeveloperMonospace {
  /// The width `chars` characters take in `ui`'s monospace font, in points.
  pub(crate) fn measure(ui: &egui::Ui, chars: usize) -> f32 {
    let font: egui::FontId = egui::TextStyle::Monospace.resolve(ui.style());

    ui.ctx().fonts_mut(|fonts| fonts.glyph_width(&font, ' ')) * chars as f32
  }
}
