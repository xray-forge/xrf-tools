use xrf_skeleton::SkeletonBoneShape;

/// One bone shape a shot can strike, `SBoneShape` as `CCF_Skeleton` keeps it: the bone it rides, its shape in that
/// bone's engine space, and the game material a hit on it reports.
#[derive(Clone, Debug, PartialEq)]
pub struct HitBox {
  pub bone: usize,
  pub shape: SkeletonBoneShape,
  pub material: String,
}
