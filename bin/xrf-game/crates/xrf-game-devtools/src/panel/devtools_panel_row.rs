use xrf_collections::BTreeSet;

use crate::panel::devtools_panel_kind::DevtoolsPanelKind;

/// Order of the open panels: docked in a row from the right edge, the first opened rightmost, or floating once dragged.
///
/// An opened panel joins the row's left end, and the row closes the gap of a closed or dragged one.
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub(crate) struct DevtoolsPanelRow {
  docked: Vec<DevtoolsPanelKind>,
  floating: BTreeSet<DevtoolsPanelKind>,
}

impl DevtoolsPanelRow {
  /// Updates the row to this build's `open` panels: docks new ones at its left end in `open` order and drops closed
  /// ones.
  pub(crate) fn follow(&mut self, open: &[DevtoolsPanelKind]) {
    self.docked.retain(|kind| open.contains(kind));
    self.floating.retain(|kind| open.contains(kind));

    for kind in open {
      if !self.docked.contains(kind) && !self.floating.contains(kind) {
        self.docked.push(*kind);
      }
    }
  }

  /// Takes `kind` out of the row to float where it is dragged.
  pub(crate) fn float(&mut self, kind: DevtoolsPanelKind) {
    if self.docked.contains(&kind) {
      self.docked.retain(|docked| *docked != kind);
      self.floating.insert(kind);
    }
  }

  /// Returns docked panels from the right edge leftwards.
  pub(crate) fn get_docked(&self) -> &[DevtoolsPanelKind] {
    &self.docked
  }

  pub(crate) fn is_floating(&self, kind: DevtoolsPanelKind) -> bool {
    self.floating.contains(&kind)
  }

  /// Returns the width cap at which panels of `widths` fit side by side in `room`; `None` when they already fit. Only
  /// panels wider than the cap shrink, sharing the room left equally.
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
