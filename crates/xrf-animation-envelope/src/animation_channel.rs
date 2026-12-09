use std::borrow::Cow;

use crate::animation_envelope::AnimationEnvelope;

/// One envelope a file carries, under the name an author knows its channel by, such as `position x` or
/// `base color red`.
#[derive(Clone, Debug, PartialEq)]
pub struct AnimationChannel<'a> {
  /// The channel's name, borrowed when the format names it outright and built when it composes one.
  pub name: Cow<'static, str>,
  pub envelope: &'a AnimationEnvelope,
}
