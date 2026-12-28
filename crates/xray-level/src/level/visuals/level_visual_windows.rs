use xray_ogf::OgfSlideWindow;

use crate::geom::window::level_geom_slide_window::LevelGeomSlideWindow;

/// Slide windows of a progressive visual, its levels of detail finest first: a static mesh's own `OGF_SWIDATA`, or the
/// table of `level.geom` a tree names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LevelVisualWindows<'a> {
  Own(&'a [OgfSlideWindow]),
  Table(&'a [LevelGeomSlideWindow]),
}

impl LevelVisualWindows<'_> {
  /// Iterates the windows, finest first.
  pub fn iter(&self) -> impl Iterator<Item = LevelGeomSlideWindow> + '_ {
    let (own, table): (&[OgfSlideWindow], &[LevelGeomSlideWindow]) = match self {
      Self::Own(windows) => (windows, &[]),
      Self::Table(windows) => (&[], windows),
    };

    own
      .iter()
      .map(|window| LevelGeomSlideWindow {
        offset: window.offset,
        triangles: window.num_tris,
        vertices: window.num_verts,
      })
      .chain(table.iter().copied())
  }

  /// Returns the first window, which draws the full detail.
  pub fn get_full_detail(&self) -> Option<LevelGeomSlideWindow> {
    self.iter().next()
  }

  pub fn len(&self) -> usize {
    match self {
      Self::Own(windows) => windows.len(),
      Self::Table(windows) => windows.len(),
    }
  }

  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }
}
