/// One bone a partition names, and the key run every motion of the bank stores for it: `motions_value::load` reads the
/// run as `m_idx` and points it at the bone (`rm_bones[m_idx]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SkeletonPartBone {
  pub name: String,
  pub run: u32,
}
