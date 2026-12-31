/// Key of a light, effect or sound that a host lists every frame, unique among the listed ones of its sort and constant
/// for as long as it lasts.
#[derive(Clone, Copy, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct WorldEffectKey {
  /// Number of the part of the host that lists it, so that parts give their own ids.
  pub group: u32,
  /// Id of what gives it, such as an object's key.
  pub id: u64,
  /// Number of it among those of the same id.
  pub index: u32,
}
