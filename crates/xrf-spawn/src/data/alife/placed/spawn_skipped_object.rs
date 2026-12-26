/// An object of a spawn that could not be read, with its index in the spawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SpawnSkippedObject {
  pub index: u32,
  pub reason: String,
}
