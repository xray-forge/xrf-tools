use serde::Serialize;

/// Verdict on whether a bump's relief lies where its diffuse's features do.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum BumpAlignmentVerdict {
  /// The relief follows the diffuse's edges well above chance: one set, authored together.
  Aligned,
  /// Some agreement, but too little to decide: a soft or periodic texture, or a bump loosely drawn from its diffuse.
  Doubtful,
  /// Agreement near chance: a diffuse and a bump from different sets, as a partly installed pack or a descriptor with a
  /// borrowed bump leaves them.
  Mismatched,
  /// Nothing to compare in one of the two: a flat bump, or a diffuse of one colour.
  Featureless,
}

/// The thresholds come from the stock extended tree, whose sets have lifts from about -0.08 to 0.6. The inspected sets
/// under 0.03 have other art in their bump, such as other stones or moved weapon parts.
impl BumpAlignmentVerdict {
  /// Lowest lift over chance of an aligned set.
  pub const ALIGNED_LIFT: f64 = 0.1;
  /// Lift over chance below which a set is mismatched.
  pub const MISMATCHED_LIFT: f64 = 0.03;

  /// Returns the verdict's name for a report.
  pub fn label(self) -> &'static str {
    match self {
      Self::Aligned => "aligned",
      Self::Doubtful => "doubtful",
      Self::Mismatched => "mismatched",
      Self::Featureless => "featureless",
    }
  }

  /// Returns the verdict of a `lift` over chance.
  pub fn of(lift: f64) -> Self {
    if lift >= Self::ALIGNED_LIFT {
      Self::Aligned
    } else if lift < Self::MISMATCHED_LIFT {
      Self::Mismatched
    } else {
      Self::Doubtful
    }
  }
}
