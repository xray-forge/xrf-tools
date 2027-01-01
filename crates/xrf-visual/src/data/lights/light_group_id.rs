use xray_spawn::SpawnId;

/// Group of lights that are dimmed together, as the lights of one zone are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct LightGroupId(pub u32);

impl From<SpawnId> for LightGroupId {
  fn from(SpawnId(id): SpawnId) -> Self {
    Self(id)
  }
}
