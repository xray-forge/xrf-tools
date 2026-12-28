use serde::{Deserialize, Serialize};
use xrf_geometry::VertexPacking;

/// Method of packing face corners into vertices and motion poses into keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PackingMethod {
  /// The Actor Editor's export, which tidies an object being authored.
  ///
  /// Corners within a millimetre become one point, faces left without area are dropped, and a key is cut to the step
  /// below it.
  #[default]
  ActorEditor,
  /// Every corner stays where it stands, and a key takes the nearest step, at the width that gives a position back.
  ///
  /// It suits an object decompiled from a model, whose finest detail the export's millimetre would draw together.
  Exact,
}

impl PackingMethod {
  /// Returns `packing`, one of the exports', as changed by this method.
  pub(crate) const fn apply(self, packing: VertexPacking) -> VertexPacking {
    match self {
      Self::ActorEditor => packing,
      Self::Exact => packing.exact(),
    }
  }
}
