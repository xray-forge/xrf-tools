/// Class of a load within its handle: a higher class runs before any lower one, and one class runs in submission order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LoadPriority {
  /// Reads the rest of a level waits for, such as its parts and sector bounds, short work that finishes a sector, and
  /// the longest loads, such as terrain heights.
  Critical,
  /// Visible content of a level: sectors, models, textures, weather and object lighting.
  Normal,
  /// Work that can wait for the rest, such as a periodic estimate or a changed file read again.
  Background,
}
