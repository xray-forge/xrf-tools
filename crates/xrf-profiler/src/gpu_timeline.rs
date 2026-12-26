use crate::gpu_zone::GpuZone;

/// GPU timeline beside the CPU's zones in a capture, built from timestamps the GPU wrote.
///
/// It does nothing without the `tracy` feature or a running client.
#[derive(Default)]
pub struct GpuTimeline {
  #[cfg(feature = "tracy")]
  context: Option<tracy_client::GpuContext>,
}

impl GpuTimeline {
  /// Sends zones stamped in ticks of `period` nanoseconds.
  ///
  /// The first call anchors the timeline, taking the GPU timestamp `origin` as now, so zones sit later than the CPU's
  /// by the time the stamps took to read back.
  #[cfg(feature = "tracy")]
  pub fn send<N: AsRef<str>>(&mut self, origin: u64, period: f32, zones: impl IntoIterator<Item = GpuZone<N>>) {
    if self.context.is_none() {
      self.context = tracy_client::Client::running().and_then(|client| {
        client
          .new_gpu_context(
            Some("GPU"),
            tracy_client::GpuContextType::Invalid,
            origin.cast_signed(),
            period,
          )
          .ok()
      });
    }

    let Some(context) = &self.context else {
      return;
    };

    for zone in zones {
      if let Ok(mut span) = context.span_alloc(zone.name.as_ref(), "", "", 0) {
        span.end_zone();
        span.upload_timestamp_start(zone.begin.cast_signed());
        span.upload_timestamp_end(zone.end.max(zone.begin).cast_signed());
      }
    }
  }

  /// Does nothing without the `tracy` feature.
  #[cfg(not(feature = "tracy"))]
  pub fn send<N: AsRef<str>>(&mut self, _origin: u64, _period: f32, _zones: impl IntoIterator<Item = GpuZone<N>>) {}
}
