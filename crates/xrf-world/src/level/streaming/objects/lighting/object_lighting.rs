/// How far an object's lighting has come, which it stands only once settled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ObjectLighting {
  /// Not looked at since it was wanted: a spawned object's comes with its model, a fed one's is to be estimated.
  Unsettled,
  /// Asked of the workers, its answer not taken yet.
  Estimating,
  /// In its place, none where the level could not light it.
  Settled,
}
