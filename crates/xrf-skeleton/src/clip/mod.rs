//! Clips and the tracks that move bones in them.

pub(crate) mod clip;
pub(crate) mod clip_mark;
pub(crate) mod clip_mask;
pub(crate) mod clip_set;
pub(crate) mod clip_track;
pub(crate) mod clip_track_source;

pub use clip::Clip;
pub use clip_mark::ClipMark;
pub use clip_mask::ClipMask;
pub use clip_set::ClipSet;
pub use clip_track::ClipTrack;
pub use clip_track_source::ClipTrackSource;
