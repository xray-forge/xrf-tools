pub(crate) mod frame_pacer;
pub(crate) mod frame_pacing;
pub(crate) mod just_in_time_pacer;
#[cfg(windows)]
pub(crate) mod present_fence;
pub(crate) mod present_timer;
pub(crate) mod recent_times;
pub(crate) mod reflex_pacer;
pub(crate) mod spin_sleep;
pub(crate) mod submitted_frame_time;
pub(crate) mod undrawn_pacer;
