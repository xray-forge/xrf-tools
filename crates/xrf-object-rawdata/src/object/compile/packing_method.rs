use serde::{Deserialize, Serialize};
use xrf_geometry::VertexPacking;

/// How a compile packs an object's face corners into vertices, and the poses of its own motions into keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum PackingMethod {
  /// The Actor Editor's export: corners within a millimetre of each other become one point, faces left with none of
  /// their area are dropped, and a key is cut to the step below it. It tidies an object being authored.
  #[default]
  ActorEditor,
  /// Every corner stays where it stands, and a key takes the step nearest to it, a position at the width that gives it
  /// back: for an object decompiled from a model, whose points and poses are those the game draws, and whose finest
  /// detail the export's millimetre would draw together.
  Exact,
}

impl PackingMethod {
  /// What `packing`, one of the exports', becomes under this method.
  pub(crate) const fn apply(self, packing: VertexPacking) -> VertexPacking {
    match self {
      Self::ActorEditor => packing,
      Self::Exact => packing.exact(),
    }
  }
}
