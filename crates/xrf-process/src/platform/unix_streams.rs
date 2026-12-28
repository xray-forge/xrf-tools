/// Standard streams of the calling process. A Unix process gets the streams it is started with and no others.
pub(crate) struct PlatformStreams;

impl PlatformStreams {
  pub(crate) const fn withhold() {}
}
