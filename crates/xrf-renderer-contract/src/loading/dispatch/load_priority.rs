/// How soon a load submitted to the workers runs (`RenderWorkers::submit`): a higher class before any lower one queued,
/// those of one class in the order they were submitted.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LoadPriority {
  /// Reads the rest of a level waits for, as its parts and its sectors' measure, and the longest loads its readiness
  /// ends on, its terrains' heights.
  Critical,
  /// What a level shows: its sectors, models and textures, its weather and its objects' lighting.
  Normal,
  /// What can wait for the rest: a periodic estimate, a resident file read again for a change.
  Background,
}
