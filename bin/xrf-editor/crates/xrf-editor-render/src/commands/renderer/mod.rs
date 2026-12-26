//! Commands of the renderer as a whole: settings, clock, backends, device, libraries, GPU memory, retains and profiler
//! marks.

pub(crate) mod configure;
pub(crate) mod describe_libraries;
pub(crate) mod describe_memory;
pub(crate) mod list_backends;
pub(crate) mod mark_profile;
pub(crate) mod release_retain;
pub(crate) mod retain;
pub(crate) mod step_clock;
pub(crate) mod watch_device;
