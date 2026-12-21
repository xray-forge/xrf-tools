use crate::console::line::devtools_suggestion::DevtoolsSuggestion;

/// Popup of the console line's suggestions, standing over its field: it covers only the log, never the readouts and
/// panels below the drawer.
pub(crate) struct DevtoolsSuggestionPopup<'a> {
  pub suggestions: &'a [DevtoolsSuggestion],
  /// Index of the suggestion standing in the line, kept in view.
  pub picked: Option<usize>,
}

impl DevtoolsSuggestionPopup<'_> {
  /// Maximum suggestions shown at once, scrolled to the picked one, when height allows.
  const SHOWN: usize = 12;

  /// Gap between the popup and the field.
  const GAP: f32 = 4.0;

  /// Inner margin; border width and row gap follow.
  const MARGIN: f32 = 6.0;
  const STROKE: f32 = 1.0;
  const ROW_GAP: f32 = 2.0;

  /// Shows the popup above `field`, returning the suggestion clicked and the popup's response; nothing without
  /// suggestions.
  pub(crate) fn show(self, context: &egui::Context, field: egui::Rect) -> Option<egui::InnerResponse<Option<usize>>> {
    if self.suggestions.is_empty() {
      return None;
    }

    let id: egui::Id = egui::Id::unique("devtools_suggestions");
    // The height egui laid the popup out at last, none for one it has not sized yet.
    let before: Option<f32> = egui::AreaState::load(context, id)
      .and_then(|state| state.size)
      .map(|size| size.y);
    let shown_count: usize = Self::count_fitting(context, field);

    let shown: egui::InnerResponse<Option<usize>> = egui::Area::new(id)
      .order(egui::Order::Foreground)
      .pivot(egui::Align2::LEFT_BOTTOM)
      .fixed_pos(field.left_top() - egui::vec2(0.0, Self::GAP))
      .fade_in(false)
      .show(context, |ui| {
        egui::Frame::new()
          .fill(egui::Color32::from_black_alpha(235))
          .stroke(egui::Stroke::new(Self::STROKE, egui::Color32::from_gray(70)))
          .inner_margin(Self::MARGIN)
          .corner_radius(3.0)
          .show(ui, |ui| self.show_rows(ui, shown_count))
          .inner
      });

    // egui lays an area out from the top its last height put it at and only then takes its new height, so a popup
    // standing by its bottom that changed height is painted off its place, over the field or short of it; one egui has
    // not sized yet paints nothing. Built again, it stands where its height now puts it.
    if before.is_none_or(|before| (before - shown.response.rect.height()).abs() > 0.5) {
      context.request_discard("the console's suggestions changed height");
    }

    Some(shown)
  }

  /// Draws `shown_count` suggestions around the picked one, and how many more there are, returning the one clicked.
  fn show_rows(&self, ui: &mut egui::Ui, shown_count: usize) -> Option<usize> {
    let start: usize = self.picked.map_or(0, |picked| (picked + 1).saturating_sub(shown_count));
    let mut clicked: Option<usize> = None;

    egui::Grid::new("devtools_suggestion_rows")
      .num_columns(2)
      .spacing(egui::vec2(16.0, Self::ROW_GAP))
      .show(ui, |ui| {
        for (index, suggestion) in self.suggestions.iter().enumerate().skip(start).take(shown_count) {
          let name = egui::RichText::new(&suggestion.text).monospace();

          if ui.selectable_label(self.picked == Some(index), name).clicked() {
            clicked = Some(index);
          }

          ui.label(
            egui::RichText::new(&suggestion.hint)
              .monospace()
              .color(egui::Color32::from_gray(140)),
          );
          ui.end_row();
        }
      });

    let hidden: usize = self.suggestions.len().saturating_sub(shown_count);

    if hidden > 0 {
      ui.label(
        egui::RichText::new(format!("{hidden} more; Tab, Up and Down move through them"))
          .monospace()
          .color(egui::Color32::from_gray(110)),
      );
    }

    clicked
  }

  /// Returns how many suggestions fit above `field`: up to `SHOWN`, at least one, counting the "more" line as a row.
  /// This keeps egui from pushing a too-tall popup down past the drawer.
  fn count_fitting(context: &egui::Context, field: egui::Rect) -> usize {
    let row: f32 = context.global_style().spacing.interact_size.y + Self::ROW_GAP;
    let room: f32 = field.top() - Self::GAP - context.content_rect().top() - (Self::MARGIN + Self::STROKE) * 2.0;
    let rows: usize = (room / row).floor().max(0.0) as usize;

    rows.saturating_sub(1).clamp(1, Self::SHOWN)
  }
}
