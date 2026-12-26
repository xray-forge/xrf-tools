#![doc = include_str!("../README.md")]

pub(crate) mod gpu_timeline;
pub(crate) mod gpu_zone;
pub(crate) mod scope;

pub use profiling::{finish_frame, scope};

pub use crate::gpu_timeline::GpuTimeline;
pub use crate::gpu_zone::GpuZone;
pub use crate::scope::Scope;

/// Whether this build streams to Tracy; check it to skip work done only to describe a zone. The check folds away.
pub const IS_ENABLED: bool = cfg!(feature = "tracy");

/// Starts the Tracy client; call it once, first thing in `main`.
///
/// In a `tracy` build, a zone opened before the client starts panics.
pub fn start() {
  #[cfg(feature = "tracy")]
  tracy_client::Client::start();
}

/// Puts a message on the capture's timeline.
pub fn send_message(text: &str) {
  #[cfg(feature = "tracy")]
  if let Some(client) = tracy_client::Client::running() {
    client.message(text, 0);
  }

  #[cfg(not(feature = "tracy"))]
  let _ = text;
}

/// Call stack frames recorded per allocation.
///
/// It is enough to name the owner past the collection types and the allocator, and few enough to keep a capture of a
/// level open usable.
#[cfg(feature = "tracy-memory")]
const ALLOCATION_STACK_DEPTH: u16 = 12;

#[cfg(feature = "tracy-memory")]
#[global_allocator]
static ALLOCATOR: tracy_client::ProfiledAllocator<std::alloc::System> =
  tracy_client::ProfiledAllocator::new(std::alloc::System, ALLOCATION_STACK_DEPTH);
