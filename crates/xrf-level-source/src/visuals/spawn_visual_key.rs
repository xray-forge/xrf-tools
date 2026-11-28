/// A spawned visual as it is read and kept: its name, and the motion whose first frame poses it.
#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub(crate) struct SpawnVisualKey {
  pub(crate) name: String,
  pub(crate) motion: String,
}
