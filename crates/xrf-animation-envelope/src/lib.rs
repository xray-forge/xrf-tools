#![doc = include_str!("../README.md")]

pub(crate) mod animation_behavior;
pub(crate) mod animation_channel;
pub(crate) mod animation_envelope;
pub(crate) mod animation_envelope_evaluation;
pub(crate) mod animation_interpolation;
pub(crate) mod animation_key;
pub(crate) mod animation_playback;
pub(crate) mod animation_shape;
pub(crate) mod animation_wrap;

pub use crate::animation_behavior::AnimationBehavior;
pub use crate::animation_channel::AnimationChannel;
pub use crate::animation_envelope::AnimationEnvelope;
pub use crate::animation_interpolation::AnimationInterpolation;
pub use crate::animation_key::AnimationKey;
pub use crate::animation_playback::AnimationPlayback;
pub use crate::animation_shape::AnimationShape;
