//! Motions chunk, `OGF_S_MOTIONS`: a count, then a payload of key runs per motion, and the decoded keys of each bone.

mod skeleton_bone_motion;
mod skeleton_motion_cursor;
mod skeleton_motion_payload;
mod skeleton_motions_chunk;

pub use skeleton_bone_motion::SkeletonBoneMotion;
pub(crate) use skeleton_motion_cursor::SkeletonMotionCursor;
pub use skeleton_motion_payload::SkeletonMotionPayload;
pub(crate) use skeleton_motions_chunk::SkeletonMotionsChunk;
