use crate::feature::tracing::reflections::history::reflection_frame::ReflectionFrame;
use crate::feature::tracing::reflections::trace::reflection_trace::ReflectionTrace;
use crate::feature::tracing::scene_trace::requests::trace_request_list::TraceRequestList;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::history::History;

/// Screen-space reflection state kept between frames: the denoiser's frames, absent while DLSS ray reconstruction takes
/// the trace raw, and the rays the trace leaves to the scene pass.
pub(crate) struct ReflectionHistory {
  pub frames: Option<History<ReflectionFrame>>,
  /// Frames swapped since creation, which vary each pixel's noise.
  pub frame: u32,
  /// Traced size.
  pub size: (u32, u32),
  /// Drawn size of the frame it was made for.
  pub frame_size: (u32, u32),
  /// Rays the trace leaves to the scene pass each frame, with room for a share of the traced pixels while it traces and
  /// a stub otherwise.
  pub requests: TraceRequestList,
}

impl ReflectionHistory {
  pub(crate) const RADIANCE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const SURFACE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  pub(crate) const HELD_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba32Float;
  /// Traced pixels per request of the list's room. A pixel whose ray does not fit keeps its last reflection, or the
  /// sky.
  pub(crate) const REQUEST_SHARE: u32 = 4;
  /// Traced pixels per request of a raw trace's least room, in which every pixel traces every frame. The list grows
  /// with demand (`get_raw_capacity`).
  pub(crate) const RAW_REQUEST_SHARE: u32 = 2;
  /// Room of a raw trace's list over the rays its frames asked for, and the step in requests by which it grows or
  /// shrinks.
  const RAW_REQUEST_MARGIN: f32 = 1.25;
  const RAW_REQUEST_STEP: u32 = 65_536;

  /// Returns the next room of a raw trace's list that has room for `current` requests over `traced` pixels and was last
  /// `asked` for that many rays.
  ///
  /// It is `RAW_REQUEST_MARGIN` times the demand in whole steps, between the list's least share and a ray a pixel. It
  /// grows at once and shrinks only when the new room is at most half the old, so small changes never recreate the
  /// list. A raw pixel past the list has no held reflection and shows the sky, so the list must not overflow.
  pub(crate) fn get_raw_capacity(traced: u32, current: u32, asked: u32) -> u32 {
    let least: u32 = traced.div_ceil(Self::RAW_REQUEST_SHARE);
    let wanted: u32 = ((asked as f32 * Self::RAW_REQUEST_MARGIN) as u32)
      .div_ceil(Self::RAW_REQUEST_STEP)
      .saturating_mul(Self::RAW_REQUEST_STEP)
      .clamp(least, traced.max(least));

    if wanted > current || wanted.saturating_mul(2) <= current {
      wanted
    } else {
      current.clamp(least, traced.max(least))
    }
  }

  /// Creates the history for `trace` over a frame of `frame_size`, with the denoiser's frames unless the trace is raw.
  pub(crate) fn new(device: &wgpu::Device, trace: ReflectionTrace, frame_size: (u32, u32)) -> Self {
    let (size, is_denoised): ((u32, u32), bool) = (Self::get_traced_size(trace, frame_size), !trace.is_raw);
    let create = |label: &str, size: (u32, u32), format: wgpu::TextureFormat, usage: wgpu::TextureUsages| {
      FrameTexture::new(device, label, size, format, usage)
    };
    let none: wgpu::TextureUsages = wgpu::TextureUsages::empty();

    Self {
      frames: is_denoised.then(|| {
        History::new(|side| ReflectionFrame {
          radiance: create(
            ["reflection history 0", "reflection history 1"][side],
            size,
            Self::RADIANCE_FORMAT,
            none,
          ),
          surface: create(
            ["reflection history surface 0", "reflection history surface 1"][side],
            size,
            Self::SURFACE_FORMAT,
            none,
          ),
          held: create(
            ["reflection history held 0", "reflection history held 1"][side],
            size,
            Self::HELD_FORMAT,
            none,
          ),
          full: create(
            ["reflection history full 0", "reflection history full 1"][side],
            frame_size,
            Self::RADIANCE_FORMAT,
            none,
          ),
        })
      }),
      frame: 0,
      size,
      frame_size,
      requests: TraceRequestList::new(device, "reflection trace", 0),
    }
  }

  /// Returns whether the history fits `trace` over a frame of `frame_size`, in size and in being denoised.
  pub(crate) fn is_sized(&self, trace: ReflectionTrace, frame_size: (u32, u32)) -> bool {
    self.size == Self::get_traced_size(trace, frame_size)
      && self.frame_size == frame_size
      && self.frames.is_some() != trace.is_raw
  }

  /// Returns the size at which `trace` traces a frame of `frame_size`.
  pub(crate) fn get_traced_size(trace: ReflectionTrace, (width, height): (u32, u32)) -> (u32, u32) {
    let ratio: u32 = trace.get_ratio();

    (width.div_ceil(ratio), height.div_ceil(ratio))
  }

  /// Returns whether the denoiser has the last frame to read.
  pub(crate) fn has_history(&self) -> bool {
    self.frames.as_ref().is_some_and(History::is_valid)
  }

  /// Makes the written set the one read.
  pub(crate) fn swap(&mut self) {
    if let Some(frames) = &mut self.frames {
      frames.swap();
    }

    self.frame = self.frame.wrapping_add(1);
  }

  /// Drops the denoiser's frames. A motion restart also resets the frame count and the noise.
  pub(crate) fn restart(&mut self, restart: ViewRestart) {
    if let Some(frames) = &mut self.frames {
      match restart {
        ViewRestart::Motion => frames.restart(),
        ViewRestart::Cut | ViewRestart::Light => frames.invalidate(),
      }
    }

    if restart == ViewRestart::Motion {
      self.frame = 0;
    }
  }
}
