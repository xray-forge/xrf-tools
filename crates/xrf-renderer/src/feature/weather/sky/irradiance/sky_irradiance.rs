use xrf_renderer_core::{GraphBuffer, GraphDeclaration, StorageValue, StorageValueMut, UniformBinding};

use crate::feature::view::record::view_record::ViewRecord;
use crate::feature::weather::sky::irradiance::sky_irradiance_parameters::SkyIrradianceParameters;
use crate::feature::weather::sky::irradiance::sky_level_uniform::SkyLevelUniform;
use crate::feature::weather::sky::sky_parameters::SkyParameters;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;

/// Linear lighting's sky irradiance: the frame's first pass projects the sky as the frame draws it into harmonics and
/// writes the frame's lighting with the levels they give it, so every pass after it lights by the sky it shows, a
/// weather's or a clock's jump in the same frame.
pub(crate) struct SkyIrradiance {
  /// The lighting as levelled last, a `LightingUniform` every pass binds as its uniform.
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

  /// Takes what brings this frame's sky to the light's `level`.
  pub(crate) fn prepare(&mut self, level: SkyLevelUniform) {
    self.level = level;
  }

  /// Projects the `sky` this frame and answers the view's lighting at the levels it gives, which every pass declared
  /// after this one binds in its place.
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
