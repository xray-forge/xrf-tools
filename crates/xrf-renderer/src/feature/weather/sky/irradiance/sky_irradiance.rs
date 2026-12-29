use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageValue, StorageValueMut, UniformBinding};

use crate::feature::view::frame_lighting::lighting_uniform::LightingUniform;
use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::irradiance::sky_irradiance_parameters::SkyIrradianceParameters;
use crate::feature::weather::sky::irradiance::sky_level_uniform::SkyLevelUniform;
use crate::feature::weather::sky::sky_parameters::SkyParameters;

/// Irradiance of the sky under linear lighting.
///
/// The first pass of the frame projects the sky as drawn into harmonics and writes the frame's lighting levelled by
/// them. Every later pass is lit by the sky of the same frame, also when the weather or the clock jumps.
pub(crate) struct SkyIrradiance {
  /// Lighting as last levelled: the `LightingUniform` that the later passes bind.
  levelled: wgpu::Buffer,
  level: SkyLevelUniform,
}

impl SkyIrradiance {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      levelled: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("levelled lighting"),
        size: size_of::<LightingUniform>() as u64,
        usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::UNIFORM,
        mapped_at_creation: false,
      }),
      level: SkyLevelUniform::default(),
    }
  }

  /// Takes the `level` that scales this frame's sky to the light.
  pub(crate) fn prepare(&mut self, level: SkyLevelUniform) {
    self.level = level;
  }

  /// Adds the projection of this frame's `sky` and returns the levelled lighting, which every later pass binds in place
  /// of the view's own.
  pub(crate) fn add_pass<'a>(
    &'a self,
    GraphDeclaration {
      graph,
      bindings,
      runtime,
    }: GraphDeclaration<'_, 'a>,
    ViewRecord { passes, lit, .. }: ViewRecord<'a>,
    sky: SkyParameters<'a>,
  ) -> UniformBinding<LightingUniform> {
    let levelled: GraphBuffer = bindings.import_buffer(&mut *graph, "levelled lighting", &self.levelled);
    let parameters: SkyIrradianceParameters<'_> = SkyIrradianceParameters {
      sky_cube_0: sky.sky_cube_0,
      sky_cube_1: sky.sky_cube_1,
      sky_environment_0: sky.sky_environment_0,
      sky_environment_1: sky.sky_environment_1,
      sky_clouds_0: sky.sky_clouds_0,
      sky_clouds_1: sky.sky_clouds_1,
      sky_clamp: sky.sky_clamp,
      sky_repeat: sky.sky_repeat,
      lighting: lit.lighting,
      sky_level: runtime.push_uniform(&self.level),
      exposure: StorageValue::new(lit.exposure),
      levelled: StorageValueMut::new(levelled),
    };

    graph
      .add_compute_pass("sky irradiance")
      .parameters(&parameters)
      .record(move |context| passes.weather.sky_irradiance.record(context, &parameters));

    UniformBinding::from_buffer(levelled)
  }
}
