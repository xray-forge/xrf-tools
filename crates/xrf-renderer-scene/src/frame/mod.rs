//! What a frame is made of below its passes: its targets, uploads, readbacks and timing, and the view and level time it
//! is drawn for.

pub(crate) mod frame_task;
pub(crate) mod frame_upload;
pub(crate) mod jitter_guard;
pub(crate) mod readback;
pub(crate) mod scene_time;
pub(crate) mod targets;
pub(crate) mod time_slicing;
pub(crate) mod timing;
pub(crate) mod view_id;
pub(crate) mod view_time;
