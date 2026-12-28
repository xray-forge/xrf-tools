/// Bone of a partition and the index of its key run in every motion of the bank (`rm_bones[m_idx]` in
/// `motions_value::load`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonPartBone {
  pub name: String,
  pub run: u32,
}
