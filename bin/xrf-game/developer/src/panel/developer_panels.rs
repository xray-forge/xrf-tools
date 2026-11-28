use std::collections::BTreeSet;

use crate::panel::developer_frame_panel::DeveloperFramePanel;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// The developer layer's panels: each one's view, which of them the game holds open, and which a window's close button
/// shut since the game last took them. Each open panel is a window in the layer's one egui context, placed first down
/// the window's right edge and kept below the console's drawer, so neither hides the other; egui keeps where it was
/// moved and how large for the run.
#[derive(Debug, Default)]
pub struct DeveloperPanels {
  frame: DeveloperFramePanel,
  open: BTreeSet<DeveloperPanelKind>,
  closed: Vec<DeveloperPanelKind>,
}

impl DeveloperPanels {
  /// How far in from the window's edges and from each other panels are first placed.
  const MARGIN: f32 = 8.0;

  /// How far down each panel after the first is first placed from the one before.
  const CASCADE: f32 = 32.0;

  pub fn get_frame_mut(&mut self) -> &mut DeveloperFramePanel {
    &mut self.frame
  }

  /// Shows the panels in `open` from the next build, and only those.
  pub fn set_open(&mut self, open: BTreeSet<DeveloperPanelKind>) {
    self.open = open;
  }

  pub fn is_open(&self, kind: DeveloperPanelKind) -> bool {
    self.open.contains(&kind)
  }

  /// The panels a close button shut since the last take, for the game to let go of.
  pub fn take_closed(&mut self) -> Vec<DeveloperPanelKind> {
    std::mem::take(&mut self.closed)
  }

  /// Draws each open panel as a window in `context`, kept within `free`: the window's area below the drawer.
  pub(crate) fn show(&mut self, context: &egui::Context, free: egui::Rect) {
    for (index, kind) in DeveloperPanelKind::ALL.into_iter().enumerate() {
      if !self.open.contains(&kind) {
        continue;
      }

      let mut is_open: bool = true;
      let first: egui::Pos2 = egui::pos2(
        free.right() - Self::MARGIN,
        free.top() + Self::MARGIN + Self::CASCADE * index as f32,
      );
      let panel: &mut dyn DeveloperPanel = self.get_panel_mut(kind);

      egui::Window::new(egui::RichText::new(kind.get_title()).monospace())
        .id(egui::Id::unique(("developer_panel", kind.get_name())))
        .open(&mut is_open)
        .default_pos(first)
        .pivot(egui::Align2::RIGHT_TOP)
        .constrain_to(free)
        .resizable(false)
        .collapsible(false)
        .fade_in(false)
        .fade_out(false)
        .frame(
          egui::Frame::window(&context.global_style())
            .fill(egui::Color32::from_black_alpha(220))
            .shadow(egui::Shadow::NONE),
        )
        .show(context, |ui| panel.show(ui));

      if !is_open {
        self.open.remove(&kind);
        self.closed.push(kind);
      }
    }
  }

  fn get_panel_mut(&mut self, kind: DeveloperPanelKind) -> &mut dyn DeveloperPanel {
    match kind {
      DeveloperPanelKind::Frame => &mut self.frame,
    }
  }
}
