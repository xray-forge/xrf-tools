//! The renderer as a whole, addressed by no viewport: its settings and clock, the backends, device and libraries it
//! draws with, the GPU memory it holds, the retains keeping its GPU started between viewports, and the profiler's marks.

pub(crate) mod configure;
pub(crate) mod describe_libraries;
pub(crate) mod describe_memory;
pub(crate) mod list_backends;
pub(crate) mod mark_profile;
pub(crate) mod release_retain;
pub(crate) mod retain;
pub(crate) mod step_clock;
pub(crate) mod watch_device;
