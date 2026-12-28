use xray_skeleton::SkeletonBoneShape;

/// Bone shape that a shot can strike, X-Ray's `SBoneShape` in `CCF_Skeleton`: its bone, its shape in the bone's engine
/// space, and the game material that a hit reports.
#[derive(Clone, Debug, PartialEq)]
pub struct HitBox {
  pub bone: usize,
  pub shape: SkeletonBoneShape,
  pub material: String,
}
