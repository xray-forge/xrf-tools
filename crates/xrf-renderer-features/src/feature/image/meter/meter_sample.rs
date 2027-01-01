use xrf_renderer_contract::RenderMeterReading;
use xrf_renderer_core::ShaderStruct;

/// Sample written by the spot meter, as declared in `shaders/frame/meter.wgsl`: the light at the spot and its G-buffer
/// values; `drawn` is the share of its texels covered by a surface.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "MeterSample")]
pub(crate) struct MeterSample {
  pub luminance: f32,
  pub stops: f32,
  pub exposure: f32,
  pub drawn: f32,
  pub albedo: f32,
  pub gloss: f32,
  pub diffuse: f32,
  pub specular: f32,
  pub distance: f32,
  /// One when the lighting is linear and the luminance is in cd/m².
  pub photometric: f32,
}

/// Calibration constant `K` of a reflected-light meter (ISO 2720), as camera makers set it.
const REFLECTED_CALIBRATION: f32 = 12.5;

impl MeterSample {
  /// Converts the sample to a reading, with surface values only when the spot covers a surface.
  pub(crate) fn to_reading(self) -> RenderMeterReading {
    let surface = |value: f32| (self.drawn > 0.0).then_some(value);

    RenderMeterReading {
      luminance: self.luminance,
      stops: self.stops,
      exposure: self.exposure,
      ev100: (self.photometric > 0.5).then(|| (self.luminance.max(1e-6) * 100.0 / REFLECTED_CALIBRATION).log2()),
      albedo: surface(self.albedo),
      gloss: surface(self.gloss),
      diffuse: surface(self.diffuse),
      specular: surface(self.specular),
      distance: surface(self.distance),
    }
  }
}
