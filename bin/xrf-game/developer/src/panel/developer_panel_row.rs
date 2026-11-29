use std::collections::BTreeSet;

use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// Where the open panels stand: docked in a row from the window's right edge in the order they were opened, the first
/// rightmost, or floating where a drag left them until they are shut. A panel opened, or opened again, joins the row at
/// its left end; one shut leaves it, the row closing up. Plain data, no egui type.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct DeveloperPanelRow {
  docked: Vec<DeveloperPanelKind>,
  floating: BTreeSet<DeveloperPanelKind>,
}

impl DeveloperPanelRow {
  /// Follows the panels `open` this build: each newly open docked at the row's left end, in `open`'s order, and each no
  /// longer open let go, docked or floating.
  pub(crate) fn follow(&mut self, open: &[DeveloperPanelKind]) {
    self.docked.retain(|kind| open.contains(kind));
    self.floating.retain(|kind| open.contains(kind));

    for kind in open {
      if !self.docked.contains(kind) && !self.floating.contains(kind) {
        self.docked.push(*kind);
      }
    }
  }

  /// Takes `kind` out of the row to float where it was dragged, the row closing up behind it.
  pub(crate) fn float(&mut self, kind: DeveloperPanelKind) {
    if self.docked.contains(&kind) {
      self.docked.retain(|docked| *docked != kind);
      self.floating.insert(kind);
    }
  }

  /// The docked panels, from the right edge leftwards.
  pub(crate) fn get_docked(&self) -> &[DeveloperPanelKind] {
    &self.docked
  }

  pub(crate) fn is_floating(&self, kind: DeveloperPanelKind) -> bool {
    self.floating.contains(&kind)
  }

  /// The widest a docked panel may be, so panels of `widths` fit side by side in `room`: none where they fit as they
  /// are; else the one width that, capping only the panels wider than it, fills the room, so narrow panels keep their
  /// width and the wide ones share what is left equally.
  pub(crate) fn find_cap(widths: &[f32], room: f32) -> Option<f32> {
    if widths.iter().sum::<f32>() <= room {
      return None;
    }

    let mut sorted: Vec<f32> = widths.to_vec();
    let mut left: f32 = room;

    sorted.sort_by(f32::total_cmp);

    for (index, width) in sorted.iter().enumerate() {
      let sharing: f32 = (sorted.len() - index) as f32;

      if width * sharing > left {
        return Some(left / sharing);
      }

      left -= width;
    }

    None
  }
}
