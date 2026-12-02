use std::collections::BTreeMap;

use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_dock::DeveloperPanelDock;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_panel_place::DeveloperPanelPlace;
use crate::panel::developer_panel_row::DeveloperPanelRow;
use crate::panel::developer_panel_width::DeveloperPanelWidth;

/// Panel windows in the layer's egui context, laid out each build in a row from the right edge of the given panel area
/// in opening order. Each is anchored by its top right corner with the next to its left by real width, so widening
/// pushes others left and none overlap; widths never shrink until closed. When the row overflows, panels wider than an
/// equal share are capped and scroll sideways. Dragging a title floats a panel until closed, reopened panels join the
/// row's left end, tall panels scroll, and close-button closes are recorded.
#[derive(Debug, Default)]
pub struct DeveloperPanels {
  closed: Vec<DeveloperPanelKind>,
  row: DeveloperPanelRow,
  /// Width of each open panel window since opening.
  widths: BTreeMap<DeveloperPanelKind, DeveloperPanelWidth>,
  /// Open count per panel, which gives each opening a fresh window id, since egui never shrinks a window's remembered
  /// size.
  openings: BTreeMap<DeveloperPanelKind, u32>,
}

impl DeveloperPanels {
  /// Margin from panel area edges and between panels.
  const MARGIN: f32 = 8.0;

  /// Distance a docked window may move before it counts as dragged.
  const DRAGGED: f32 = 1.0;

  /// Maximum egui passes per build: width changes request another pass, and an opening panel measures itself, caps
  /// neighbours and corrects their overshoot across passes.
  pub(crate) const PASSES: std::num::NonZeroUsize = std::num::NonZeroUsize::new(4).unwrap();

  /// Takes the panels closed by close buttons since the last take.
  pub fn take_closed(&mut self) -> Vec<DeveloperPanelKind> {
    std::mem::take(&mut self.closed)
  }

  /// Returns `kind`'s window id since its last opening.
  pub(crate) fn get_window_id(&self, kind: DeveloperPanelKind) -> egui::Id {
    let opening: u32 = self.openings.get(&kind).copied().unwrap_or_default();

    egui::Id::unique(("developer_panel", kind.get_name(), opening))
  }

  /// Draws `panels` as windows in `context` within `free`: docked ones in a row from the right edge in opening order,
  /// then floating ones where dragged.
  pub(crate) fn show(&mut self, context: &egui::Context, free: egui::Rect, panels: &mut [&mut dyn DeveloperPanel]) {
    // Panels first lent in one build join the row in their kinds' order.
    panels.sort_by_key(|panel| panel.get_kind());

    let open: Vec<DeveloperPanelKind> = panels.iter().map(|panel| panel.get_kind()).collect();

    for kind in &open {
      if !self.row.get_docked().contains(kind) && !self.row.is_floating(*kind) {
        *self.openings.entry(*kind).or_default() += 1;
      }
    }

    self.row.follow(&open);
    self.widths.retain(|kind, _| open.contains(kind));

    let docked: Vec<DeveloperPanelKind> = self.row.get_docked().to_vec();
    // Taken before the row is drawn: a panel its drag takes out of the row in this build was drawn there already, and
    // drawn again a window applies the pointer's motion of the build to its place a second time, leaving it a whole
    // motion ahead of the pointer from then on.
    let floating: Vec<DeveloperPanelKind> = open
      .iter()
      .copied()
      .filter(|kind| self.row.is_floating(*kind))
      .collect();
    let room: f32 = free.width() - Self::MARGIN * (docked.len() as f32 + 1.0);
    let widest: Vec<f32> = docked
      .iter()
      .map(|kind| self.widths.get(kind).map_or(0.0, |width| width.widest))
      .collect();
    let cap: Option<f32> = DeveloperPanelRow::find_cap(&widest, room);
    let mut right: f32 = free.right() - Self::MARGIN;

    for kind in docked {
      if let Some(panel) = panels.iter_mut().find(|panel| panel.get_kind() == kind) {
        let place: DeveloperPanelPlace = DeveloperPanelPlace {
          free,
          docked: Some(DeveloperPanelDock {
            corner: egui::pos2(right, free.top() + Self::MARGIN),
            cap,
          }),
        };

        if let Some(rect) = self.show_window(context, &mut **panel, &place) {
          right -= rect.width() + Self::MARGIN;
        }
      }
    }

    for panel in panels.iter_mut() {
      if floating.contains(&panel.get_kind()) {
        self.show_window(context, &mut **panel, &DeveloperPanelPlace { free, docked: None });
      }
    }
  }

  /// Draws `panel`'s window at `place` and returns its laid-out rect; records its width, floats it when dragged, and
  /// records close-button closes.
  fn show_window(
    &mut self,
    context: &egui::Context,
    panel: &mut dyn DeveloperPanel,
    place: &DeveloperPanelPlace,
  ) -> Option<egui::Rect> {
    let kind: DeveloperPanelKind = panel.get_kind();
    let id: egui::Id = self.get_window_id(kind);
    let mut is_open: bool = true;
    // A window that is not resizable lays its content out in the height it was first given: held to the room, the
    // scroll inside gets that room, and shrinks, the window with it, to content shorter than it.
    let height: f32 = place.free.height() - Self::MARGIN * 2.0;
    let last: DeveloperPanelWidth = self.widths.get(&kind).copied().unwrap_or_default();
    // A window held narrower than its content still comes out wider by its scroll bar and spacing, as the last build
    // measured, so it is held that much narrower.
    let held: Option<f32> = place
      .docked
      .as_ref()
      .and_then(|dock| dock.cap)
      .map(|cap| (cap - last.excess).max(0.0));
    let is_held: bool = held.is_some_and(|held| last.widest > held);
    // The width egui laid the window out at last, none for a window it has not sized yet.
    let before: Option<f32> = egui::AreaState::load(context, id)
      .and_then(|state| state.size)
      .map(|size| size.x);
    let mut window = egui::Window::new(egui::RichText::new(kind.get_title()).monospace())
      .id(id)
      .open(&mut is_open)
      .pivot(egui::Align2::RIGHT_TOP)
      .min_width(held.map_or(last.widest, |held| last.widest.min(held)))
      .min_height(height)
      .max_height(height)
      .resizable(false)
      .collapsible(false)
      .fade_in(false)
      .fade_out(false)
      .frame(
        egui::Frame::window(&context.global_style())
          .fill(egui::Color32::from_black_alpha(220))
          .shadow(egui::Shadow::NONE),
      );

    window = match &place.docked {
      // Put where the row stands it in egui's own record, which a drag by the title moves from; a forced position
      // would undo the drag, and holding it inside the room would read as one.
      Some(dock) => {
        if let Some(mut state) = egui::AreaState::load(context, id) {
          state.pivot_pos = Some(dock.corner);
          context.memory_mut(|memory| {
            memory
              .areas_mut()
              .set_state(egui::LayerId::new(egui::Order::Middle, id), state);
          });
        }

        window.default_pos(dock.corner).constrain(false)
      }
      // todo: egui's title drag adds each build's pointer motion to a place it then rounds to whole pixels, so a long
      // drag over many builds leaves the title up to half a pixel a build off the pointer.
      None => window.constrain_to(place.free),
    };

    if let Some(held) = held {
      window = window.max_width(held);
    }

    let shown = window.show(context, |ui| {
      // Every panel's text is monospace, its fields' too, so tables line up and no panel has to ask for it.
      ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);
      // A bar of its own beside the content, so it never covers a table's last column.
      ui.spacing_mut().scroll = egui::style::ScrollStyle::solid();

      // Sideways only while held narrower than its content: a window scrolling sideways would not grow with it.
      let scroll: egui::ScrollArea = if is_held {
        egui::ScrollArea::both()
      } else {
        egui::ScrollArea::vertical()
      };

      scroll
        .id_salt(("developer_panel_scroll", kind.get_name()))
        .show(ui, |ui| panel.show(ui))
    });

    if !is_open {
      self.closed.push(kind);
    }

    let shown = shown?;
    let rect: egui::Rect = shown.response.rect;

    // egui lays a window's content out from the left edge its last width put it at and only then takes its new width,
    // so a window standing by its right edge that changed width is painted off its place, over a neighbour or cut;
    // one egui has not sized yet paints nothing. Built again, each stands where its width now puts it.
    if before.is_none_or(|before| (before - rect.width()).abs() > 0.5) {
      context.request_discard("a developer panel's window changed width");
    }

    if let Some(output) = shown.inner {
      // The window less the width its scroll took, plus its whole content's. egui answers the room the scroll was
      // offered, not the width it took: one that does not scroll sideways follows its content past that room, as in a
      // new window's first build, and one that does takes no more than that room. Counted as frame, that overflow
      // would be kept as the window's width until shut.
      let viewport: f32 = if is_held {
        output.inner_rect.width().min(output.content_size.x)
      } else {
        output.content_size.x
      };
      let natural: f32 = rect.width() - viewport + output.content_size.x;

      self.widths.insert(
        kind,
        DeveloperPanelWidth {
          widest: natural.max(last.widest),
          excess: held.map_or(last.excess, |held| (rect.width() - held).max(0.0)),
        },
      );
    }

    if place
      .docked
      .as_ref()
      .is_some_and(|dock| rect.right_top().distance(dock.corner) > Self::DRAGGED)
    {
      self.row.float(kind);
    }

    Some(rect)
  }
}
