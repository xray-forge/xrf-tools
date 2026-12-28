use serde::Serialize;
use xrf_navigation_mesh::NavigationLink;

/// Link from one polygon of the navigation mesh to another that no plain step crosses.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameNavigationLinkReading {
  /// `connection` or `drop`.
  pub kind: &'static str,
  /// Polygon the link leads to.
  pub polygon: usize,
  pub start_m: [f32; 3],
  pub end_m: [f32; 3],
}

impl GameNavigationLinkReading {
  /// Creates the reading of `link`.
  pub(crate) fn of(link: &NavigationLink) -> Self {
    Self {
      kind: link.kind.get_name(),
      polygon: link.polygon.get_index(),
      start_m: link.start.to_array(),
      end_m: link.end.to_array(),
    }
  }
}
