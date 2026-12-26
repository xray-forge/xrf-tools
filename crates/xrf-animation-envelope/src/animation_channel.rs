use std::borrow::Cow;

use crate::animation_envelope::AnimationEnvelope;

/// Named envelope of a file, such as `position x` or `base color red`.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationChannel<'a> {
  /// Display name of the channel.
  pub name: Cow<'static, str>,
  pub envelope: &'a AnimationEnvelope,
}

impl<'a> AnimationChannel<'a> {
  pub fn new(name: impl Into<Cow<'static, str>>, envelope: &'a AnimationEnvelope) -> Self {
    Self {
      name: name.into(),
      envelope,
    }
  }
}
