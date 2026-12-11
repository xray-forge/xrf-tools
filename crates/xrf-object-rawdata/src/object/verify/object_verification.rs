use crate::object::verify::object_geometry_stats::ObjectGeometryStats;
use crate::object::verify::object_verification_durations::ObjectVerificationDurations;

/// How an object compiled compares with an OGF it should stand in for: what differs, by what the engine reads it for,
/// how much of the geometry matched, and how long each area took.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectVerification {
  /// What the model is to the engine: its model type, user data, LODs and motion references.
  pub model: Vec<String>,
  /// Its bones by name, parent and order, and each bone's physics, which scripts, motions and saves key on.
  pub skeleton: Vec<String>,
  /// Its own motions by name, length and keys, and the parameters they play by.
  pub motions: Vec<String>,
  /// What it draws with each texture and shader, over every child drawing with them: the vertices and faces, and the
  /// bounds around them.
  pub geometry: Vec<String>,
  /// The children of each side and the vertices and faces matched between them.
  pub stats: ObjectGeometryStats,
  /// How long each area's comparison took.
  pub durations: ObjectVerificationDurations,
}

impl ObjectVerification {
  /// Whether nothing the engine reads differs.
  pub fn is_equivalent(&self) -> bool {
    self.list_differences().next().is_none()
  }

  /// Whether the reference sheds faces at a distance where the compile draws every one, which is no difference.
  pub fn is_drawn_whole(&self) -> bool {
    self.stats.progressive_children == 0 && self.stats.reference_progressive_children > 0
  }

  /// Every difference, area by area.
  pub fn list_differences(&self) -> impl Iterator<Item = &str> {
    [&self.model, &self.skeleton, &self.motions, &self.geometry]
      .into_iter()
      .flatten()
      .map(String::as_str)
  }
}
