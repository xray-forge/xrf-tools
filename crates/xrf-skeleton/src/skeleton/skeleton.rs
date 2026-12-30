use crate::skeleton::bone::Bone;

/// Bones of a model, which clips move and shapes hang on.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Skeleton {
  pub bones: Vec<Bone>,
}

impl Skeleton {
  /// Finds the first bone named `name`, whatever its case.
  pub fn find_bone(&self, name: &str) -> Option<usize> {
    self.bones.iter().position(|bone| bone.name.eq_ignore_ascii_case(name))
  }
}
