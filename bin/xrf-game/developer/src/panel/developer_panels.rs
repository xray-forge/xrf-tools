use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// The developer layer's panel windows: each open panel the game lends a build is a window in the layer's one egui
/// context, the first placed at the window's right edge and each next one left of those open before it, and kept below
/// the console's drawer, so none hides another; egui keeps where it was moved for the run. A panel taller than the room
/// below the drawer scrolls. It remembers which a window's close button shut since the game last took them.
#[derive(Debug, Default)]
pub struct DeveloperPanels {
  closed: Vec<DeveloperPanelKind>,
}

impl DeveloperPanels {
  /// How far in from the window's edges and from each other panels are first placed.
  const MARGIN: f32 = 8.0;

  /// The panels a close button shut since the last take, for the game to let go of.
  pub fn take_closed(&mut self) -> Vec<DeveloperPanelKind> {
    std::mem::take(&mut self.closed)
  }

  /// The id of `kind`'s window, which egui keeps its place and size under.
  pub(crate) fn get_window_id(kind: DeveloperPanelKind) -> egui::Id {
    egui::Id::unique(("developer_panel", kind.get_name()))
  }

  /// Where a panel first opened is placed, its top right corner: at the right edge of `free`, or left of the leftmost
  /// of the windows `placed`, the margin between, so it covers none; held inside `free` once the row runs out of room
  /// on the left, where it then overlaps the leftmost.
  fn find_first_place(free: egui::Rect, placed: &[egui::Rect]) -> egui::Pos2 {
    let right: f32 = placed.iter().map(egui::Rect::left).fold(free.right(), f32::min);

    egui::pos2(right - Self::MARGIN, free.top() + Self::MARGIN)
  }

  /// Draws each of `panels` as a window in `context`, in their kinds' order, kept within `free`: the window's area
  /// below the drawer.
  pub(crate) fn show(&mut self, context: &egui::Context, free: egui::Rect, panels: &mut [&mut dyn DeveloperPanel]) {
    panels.sort_by_key(|panel| panel.get_kind());

    // The open panels' windows as egui last laid them out, by their real size: a panel opened after them is placed
    // left of them. A window egui keeps a place for ignores its first place, so one moved stays where it was moved.
    let mut placed: Vec<egui::Rect> = panels
      .iter()
      .filter_map(|panel| context.memory(|memory| memory.area_rect(Self::get_window_id(panel.get_kind()))))
      .collect();

    for panel in panels.iter_mut() {
      let kind: DeveloperPanelKind = panel.get_kind();
      let mut is_open: bool = true;
      let is_new: bool = context
        .memory(|memory| memory.area_rect(Self::get_window_id(kind)))
        .is_none();
      let first: egui::Pos2 = Self::find_first_place(free, &placed);
      // A window that is not resizable lays its content out in the height it was first given: held to the room below
      // the drawer, the scroll inside gets that room, and shrinks, the window with it, to content shorter than it.
      let room: f32 = free.height() - Self::MARGIN * 2.0;

      let shown = egui::Window::new(egui::RichText::new(kind.get_title()).monospace())
        .id(Self::get_window_id(kind))
        .open(&mut is_open)
        .default_pos(first)
        .pivot(egui::Align2::RIGHT_TOP)
        .constrain_to(free)
        .min_height(room)
        .max_height(room)
        .resizable(false)
        .collapsible(false)
        .fade_in(false)
        .fade_out(false)
        .frame(
          egui::Frame::window(&context.global_style())
            .fill(egui::Color32::from_black_alpha(220))
            .shadow(egui::Shadow::NONE),
        )
        .show(context, |ui| {
          // Every panel's text is monospace, its fields' too, so tables line up and no panel has to ask for it.
          ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);
          // A bar of its own beside the content, so it never covers a table's last column.
          ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();

          egui::ScrollArea::vertical()
            .id_salt(("developer_panel_scroll", kind.get_name()))
            .show(ui, |ui| panel.show(ui));
        });

      // Two panels first opened in one build lie side by side too.
      if is_new && let Some(shown) = shown {
        placed.push(shown.response.rect);
      }

      if !is_open {
        self.closed.push(kind);
      }
    }
  }
}
