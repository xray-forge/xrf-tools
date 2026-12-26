use crate::feature::tracing::scene_trace::requests::trace_request_list::TraceRequestList;
use crate::feature::tracing::scene_trace::requests::water_rays::WaterRays;
use crate::feature::weather::water::reflection::water_visibility::WaterVisibility;
use crate::frame::targets::frame_texture::FrameTexture;
use crate::frame::targets::history::History;
use crate::frame::targets::view_targets::ViewTargets;

/// Reflection of the refractive water: its histories, and the rays it leaves to the scene trace.
pub(crate) struct WaterReflection {
  /// Two histories at the drawn size; each frame reads one and writes the other.
  pub histories: History<FrameTexture>,
  /// Rays left to the scene trace, while the water traces; a stub otherwise (`fit_trace`).
  pub requests: TraceRequestList,
  /// Records left to the scene trace, while every pixel is asked to trace; a stub otherwise (`fit_trace`).
  pub rays: WaterRays,
  /// Drawn size of the targets it was created for.
  pub size: (u32, u32),
  /// Whether any of the reflecting water is visible, which tracing every pixel waits for.
  pub visibility: WaterVisibility,
}

impl WaterReflection {
  pub(crate) const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Format of this frame's reflection before the history: the colour, and the distance along the view of the surface
  /// it hit.
  pub(crate) const CURRENT_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;
  /// Drawn pixels for each request the list has room for. When the list overflows, the pixels wait longer between their
  /// rays.
  pub(crate) const REQUEST_SHARE: u32 = 8;
  /// Factor on the wait between rays for a still, dim reflection under the reflections' ray budgets, the same as for
  /// the dim tier of the surfaces.
  pub(crate) const DIM_TURNS: u32 = 4;

  pub(crate) fn new(device: &wgpu::Device, targets: &ViewTargets) -> Self {
    let size: (u32, u32) = (targets.width, targets.height);

    Self {
      histories: History::new(|side| {
        FrameTexture::new(
          device,
          ["water reflection 0", "water reflection 1"][side],
          size,
          Self::FORMAT,
          wgpu::TextureUsages::empty(),
        )
      }),
      requests: TraceRequestList::new(device, "water reflection", 0),
      rays: WaterRays::new(device, "water reflection", 0),
      size,
      visibility: WaterVisibility::new(device),
    }
  }

  /// Resizes the ray buffers for this frame's tracing.
  ///
  /// The list holds an eighth of the drawn pixels while the water traces. The records hold every drawn pixel while a
  /// full trace is asked for, also when no water is visible, so water that appears or disappears recreates neither
  /// buffer.
  pub(crate) fn fit_trace(&mut self, device: &wgpu::Device, is_traced: bool, is_full_trace_asked: bool) {
    let pixels: u32 = self.size.0 * self.size.1;

    self.requests.fit(
      device,
      if is_traced {
        pixels.div_ceil(Self::REQUEST_SHARE)
      } else {
        0
      },
    );
    self.rays.fit(device, if is_full_trace_asked { pixels } else { 0 });
  }
}
