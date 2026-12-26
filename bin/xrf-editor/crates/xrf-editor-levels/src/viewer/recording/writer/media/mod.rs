//! Media Foundation bindings: a probe of its delay-loaded libraries, a session that keeps it started on a thread, and a
//! sink around its Sink Writer.

mod media_probe;
#[cfg(windows)]
mod media_session;
#[cfg(windows)]
mod media_sink;

pub(crate) use media_probe::MediaProbe;
#[cfg(windows)]
pub(crate) use media_session::MediaSession;
#[cfg(windows)]
pub(crate) use media_sink::MediaSink;
