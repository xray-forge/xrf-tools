use crate::object::verify::object_geometry_stats::ObjectGeometryStats;
use crate::object::verify::object_verification_durations::ObjectVerificationDurations;

/// Comparison of a compiled object with the OGF it should stand in for, area by area.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ObjectVerification {
  /// Differences in model type, user data, LODs and motion references.
  pub model: Vec<String>,
  /// Differences in bone names, parents, order and physics, on which scripts, motions and saves key.
  pub skeleton: Vec<String>,
  /// Differences in the object's own motions, by name, length, keys and parameters.
  pub motions: Vec<String>,
  /// Differences in the vertices, faces and bounds drawn with each texture and shader, over every child using them.
  pub geometry: Vec<String>,
  /// Children of each side and the vertices and faces matched between them.
  pub stats: ObjectGeometryStats,
  /// Time taken by the comparison of each area.
  pub durations: ObjectVerificationDurations,
}

impl ObjectVerification {
  /// Returns whether nothing read by the engine differs.
  pub fn is_equivalent(&self) -> bool {
    self.list_differences().next().is_none()
  }

  /// Returns whether the reference sheds faces at a distance where the compile draws every one, which is no difference.
  pub fn is_drawn_whole(&self) -> bool {
    self.stats.progressive_children == 0 && self.stats.reference_progressive_children > 0
  }

  /// Lists every difference, area by area.
  pub fn list_differences(&self) -> impl Iterator<Item = &str> {
    [&self.model, &self.skeleton, &self.motions, &self.geometry]
      .into_iter()
      .flatten()
      .map(String::as_str)
  }
}
