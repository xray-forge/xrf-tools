use std::collections::BTreeSet;

use crate::panel::developer_panel_kind::DeveloperPanelKind;

/// Open panel positions: docked in a row from the right edge in opening order, first rightmost, or floating where
/// dragged until closed. Opened panels join the row's left end; closed ones leave and the row closes up. Plain data
/// without egui types.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct DeveloperPanelRow {
  docked: Vec<DeveloperPanelKind>,
  floating: BTreeSet<DeveloperPanelKind>,
}

impl DeveloperPanelRow {
  /// Updates to this build's `open` panels: new ones dock at the row's left end in `open` order, closed ones are
  /// dropped.
  pub(crate) fn follow(&mut self, open: &[DeveloperPanelKind]) {
    self.docked.retain(|kind| open.contains(kind));
    self.floating.retain(|kind| open.contains(kind));

    for kind in open {
      if !self.docked.contains(kind) && !self.floating.contains(kind) {
        self.docked.push(*kind);
      }
    }
  }

  /// Removes `kind` from the row to float where dragged, closing the gap.
  pub(crate) fn float(&mut self, kind: DeveloperPanelKind) {
    if self.docked.contains(&kind) {
      self.docked.retain(|docked| *docked != kind);
      self.floating.insert(kind);
    }
  }

  /// Returns docked panels from the right edge leftwards.
  pub(crate) fn get_docked(&self) -> &[DeveloperPanelKind] {
    &self.docked
  }

  pub(crate) fn is_floating(&self, kind: DeveloperPanelKind) -> bool {
    self.floating.contains(&kind)
  }

  /// Returns the width cap that fits panels of `widths` side by side in `room`, or `None` when they already fit. Only
  /// panels wider than the cap shrink, sharing the remaining room equally.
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
