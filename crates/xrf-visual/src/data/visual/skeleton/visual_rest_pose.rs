use crate::data::visual::skeleton::visual_transform::VisualTransform;

/// Pose of a visual standing still, in model space and renderer coordinates.
///
/// It is the first frame of the `idle` cycle when the object plays one, and the bind pose otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct VisualRestPose {
  /// Bone names, in the visual's bone order.
  pub names: Vec<String>,
  /// Model-space bone transforms, in the same order.
  pub transforms: Vec<VisualTransform>,
}

impl VisualRestPose {
  /// Creates a pose from twelve floats per bone, basis then translation, as a frame of a baked motion holds them.
  pub fn of_floats(names: Vec<String>, floats: &[f32]) -> Option<Self> {
    let transforms: Vec<VisualTransform> = floats
      .as_chunks::<{ VisualTransform::FLOATS }>()
      .0
      .iter()
      .take(names.len())
      .map(VisualTransform::from_floats)
      .collect();

    Self::new(names, transforms)
  }

  /// Returns the transforms in the layout that [`Self::of_floats`] reads.
  pub fn to_floats(&self) -> Vec<f32> {
    self.transforms.iter().flat_map(VisualTransform::to_floats).collect()
  }

  /// Finds the transform of a bone by name, ignoring case as `LL_BoneID` does.
  pub fn find(&self, name: &str) -> Option<&VisualTransform> {
    let index: usize = self.names.iter().position(|it| it.eq_ignore_ascii_case(name))?;

    self.transforms.get(index)
  }

  /// Returns the transform of the first bone, the root (`LL_GetBoneRoot`), where effects and lights without a named
  /// bone sit.
  pub fn get_root(&self) -> Option<&VisualTransform> {
    self.transforms.first()
  }

  /// Creates a pose, or returns `None` when there are no bones or the counts differ.
  pub(crate) fn new(names: Vec<String>, transforms: Vec<VisualTransform>) -> Option<Self> {
    (names.len() == transforms.len() && !names.is_empty()).then_some(Self { names, transforms })
  }
}
