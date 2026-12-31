use std::fmt::{Display, Formatter, Result as FmtResult};

use crate::compare::light_spread::LightSpread;

/// Light difference between two compiles of a level.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct LevelLightComparison {
  /// Difference at the sample points of lightmapped faces, over every channel of their pages.
  pub(super) texels: LightSpread,
  /// Difference at the vertices of vertex-lit faces, over colour, sun and sky.
  pub(super) vertices: LightSpread,
}

impl Display for LevelLightComparison {
  fn fmt(&self, formatter: &mut Formatter<'_>) -> FmtResult {
    let spreads = [
      ("its lightmapped surfaces' light", &self.texels),
      ("its vertices' light", &self.vertices),
    ];
    let mut measured = spreads.iter().filter(|(_, spread)| spread.get_count() > 0).peekable();

    if measured.peek().is_none() {
      return write!(formatter, "no surface of its level carries light to measure");
    }

    for (index, (name, spread)) in measured.enumerate() {
      let separator: &str = if index == 0 { "" } else { "; " };

      write!(formatter, "{separator}{name} is {spread}")?;
    }

    Ok(())
  }
}
