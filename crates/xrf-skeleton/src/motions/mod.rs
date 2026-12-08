//! The motions chunk, `OGF_S_MOTIONS`: a count, then each motion's payload of key runs, and what decoding them yields
//! per bone.

mod skeleton_bone_motion;
mod skeleton_motion_cursor;
mod skeleton_motion_payload;
mod skeleton_motions_chunk;

pub use skeleton_bone_motion::SkeletonBoneMotion;
pub(crate) use skeleton_motion_cursor::SkeletonMotionCursor;
pub use skeleton_motion_payload::SkeletonMotionPayload;
pub(crate) use skeleton_motions_chunk::SkeletonMotionsChunk;
