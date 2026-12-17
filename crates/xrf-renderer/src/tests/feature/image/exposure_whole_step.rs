//! Where an exposure that starts over lands: on the scale it would settle at, from however far off it starts.

use std::time::{Duration, Instant};

use xrf_renderer_contract::{RenderColorSpace, RenderLightLevel, RenderViewOptions};
use xrf_renderer_core::{
  FrameGraph, GraphBindings, GraphBuffer, GraphCompileOptions, GraphRuntime, GraphTexture, PipelineCache,
  StorageArrayMut, StorageValueMut,
};

use crate::context::gpu_context::GpuContext;
use crate::feature::image::exposure::exposure_feature::ExposureFeature;
use crate::feature::image::exposure::exposure_parameters::ExposureParameters;
use crate::feature::image::exposure::exposure_pass::ExposurePass;
use crate::feature::image::exposure::histogram::exposure_histogram_parameters::ExposureHistogramParameters;
use crate::feature::image::exposure::histogram::exposure_histogram_uniform::ExposureHistogramUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::frame::targets::view_targets::ViewTargets;
use crate::lighting::srgb::SRGB_DISPLAY_POWER;
use crate::lighting::unit::light_unit::PHYSICAL_LIGHT_UNIT;
use crate::pass::build::pipeline_source::PipelineSource;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;

/// Texels a side of the frames metered.
const SIZE: u32 = 64;
/// How bright each quarter of a place is against the place.
const SPREAD: [f32; 4] = [0.4, 0.8, 1.0, 1.8];
/// Frames an exposure eases over to settle, at sixty a second.
const SETTLING: u32 = 300;
/// Stops from the settled scale a whole step may land, for what the engine's meter clips and rounds at the old one.
const LANDING_STOPS: f32 = 0.3;

/// A place's frames drawn at the exposure's own scale and metered by its passes, as a level's are.
struct MeteredPlace<'a> {
  context: &'a GpuContext,
  pass: ExposurePass,
  exposure: ExposureFeature,
  bins: wgpu::Buffer,
  runtime: GraphRuntime,
  options: RenderViewOptions,
  now: Instant,
}

impl<'a> MeteredPlace<'a> {
  fn new(context: &'a GpuContext, options: RenderViewOptions) -> Self {
    let device: &wgpu::Device = &context.device;
    let shaders: ShaderLibrary = ShaderLibrary::default();
    let cache: PipelineCache = PipelineCache::new();

    Self {
      context,
      pass: ExposurePass::new(PipelineSource {
        cache: &cache,
        device,
        shaders: &shaders,
      })
      .expect("the exposure's shaders compile"),
      exposure: ExposureFeature::new(device, &context.queue),
      bins: device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("test exposure bins"),
        size: u64::from(ExposureHistogramUniform::BINS + ExposureHistogramUniform::ENGINE_SLOTS) * 4,
        usage: wgpu::BufferUsages::STORAGE,
        mapped_at_creation: false,
      }),
      runtime: GraphRuntime::new(device, &context.queue),
      options,
      now: Instant::now(),
    }
  }

  fn is_linear(&self) -> bool {
    self.options.is_light_linear()
  }

  /// Draws a place lit at `light` at the scale the exposure stands at and meters it, a sixtieth of a second on. The
  /// light is a display value under the engine's light and the authored levels, and
  /// cd/m² under the physical.
  fn meter(&mut self, light: f32) {
    let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&self.context.device, &self.context.queue);

    self.now += Duration::from_micros(16_667);
    self.exposure.prepare(queue, &self.options, false, self.now);

    let scale: f32 = self.read_scale();
    let level: RenderLightLevel = self.options.features.light_level;
    let is_linear: bool = self.is_linear();
    let colours: [f32; 4] = SPREAD.map(|share| match (is_linear, level) {
      (false, _) => light * share * scale / 9.0,
      (true, RenderLightLevel::Physical) => light * share * scale,
      (true, _) => (light * share).powf(SRGB_DISPLAY_POWER) * PHYSICAL_LIGHT_UNIT * scale,
    });
    let format: wgpu::TextureFormat = if is_linear {
      ViewTargets::SCENE
    } else {
      ViewTargets::HIGH
    };
    let drawn: wgpu::TextureView = self.draw(format, colours);
    let depth: wgpu::TextureView = self.draw_depth();
    let commands: Vec<wgpu::CommandBuffer> = {
      let mut graph: FrameGraph<'_> = FrameGraph::new();
      let mut bindings: GraphBindings<'_> = GraphBindings::new();
      let drawn: GraphTexture = bindings.import_view(&mut graph, "test frame", &drawn);
      let state: GraphBuffer = bindings.import_buffer(&mut graph, "test exposure", &self.exposure.state);
      let pass: &ExposurePass = &self.pass;

      if is_linear {
        let mut lighting: LightingUniform = bytemuck::Zeroable::zeroed();

        lighting.pre_exposure.z = PHYSICAL_LIGHT_UNIT;

        let parameters: ExposureHistogramParameters = ExposureHistogramParameters {
          scene: drawn,
          depth_target: bindings.import_view(&mut graph, "test depth", &depth),
          state: StorageValueMut::new(state),
          bins: StorageArrayMut::new(bindings.import_buffer(&mut graph, "test bins", &self.bins)),
          params: self.runtime.push_uniform(self.exposure.get_histogram()),
          lighting: self.runtime.push_uniform(&lighting),
        };

        graph
          .add_compute_pass("test histogram")
          .parameters(&parameters)
          .keep()
          .record(move |context| pass.record_histogram(context, &parameters, (SIZE, SIZE)));
      } else {
        let parameters: ExposureParameters = ExposureParameters {
          high: drawn,
          state: StorageValueMut::new(state),
          params: self.runtime.push_uniform(&self.exposure.params),
        };

        graph
          .add_compute_pass("test exposure")
          .parameters(&parameters)
          .keep()
          .record(move |context| pass.record(context, &parameters));
      }

      graph
        .compile(&GraphCompileOptions::default())
        .expect("the graph compiles")
        .execute((device, queue), &mut self.runtime, &bindings)
        .expect("the graph runs")
        .commands
    };

    queue.submit(commands);
  }

  /// Eases in a place lit at `light` until the scale stands still, and answers it.
  fn settle(&mut self, light: f32) -> f32 {
    for _ in 0..SETTLING {
      self.meter(light);
    }

    self.read_scale()
  }

  fn read_scale(&self) -> f32 {
    let device: &wgpu::Device = &self.context.device;
    let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
      label: Some("test exposure scale"),
      size: 4,
      usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
      mapped_at_creation: false,
    });
    let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

    encoder.copy_buffer_to_buffer(&self.exposure.state, 0, &readback, 0, 4);
    self.context.queue.submit([encoder.finish()]);
    readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
    device
      .poll(wgpu::PollType::wait_indefinitely())
      .expect("the GPU finishes");

    let scale: f32 = bytemuck::pod_read_unaligned(&readback.slice(..).get_mapped_range().expect("mapped"));

    scale
  }

  /// A frame of four bands across, each of its colour, as `format` holds them.
  fn draw(&self, format: wgpu::TextureFormat, colours: [f32; 4]) -> wgpu::TextureView {
    let texture: wgpu::Texture = self.create_target(format, wgpu::TextureUsages::COPY_DST);
    let is_half: bool = format == wgpu::TextureFormat::Rgba16Float;
    let bytes: Vec<u8> = (0..SIZE * SIZE)
      .flat_map(|texel| {
        let colour: f32 = colours[(texel % SIZE * 4 / SIZE) as usize];

        if is_half {
          [Self::get_half(colour).to_le_bytes(); 4].concat()
        } else {
          vec![(colour.clamp(0.0, 1.0) * 255.0).round() as u8; 4]
        }
      })
      .collect();

    self.context.queue.write_texture(
      texture.as_image_copy(),
      &bytes,
      wgpu::TexelCopyBufferLayout {
        offset: 0,
        bytes_per_row: Some(bytes.len() as u32 / SIZE),
        rows_per_image: None,
      },
      texture.size(),
    );

    texture.create_view(&Default::default())
  }

  /// A depth of land alone, no sky.
  fn draw_depth(&self) -> wgpu::TextureView {
    let view: wgpu::TextureView = self
      .create_target(
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
      )
      .create_view(&Default::default());
    let mut encoder: wgpu::CommandEncoder = self.context.device.create_command_encoder(&Default::default());

    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
      depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
        view: &view,
        depth_ops: Some(wgpu::Operations {
          load: wgpu::LoadOp::Clear(0.5),
          store: wgpu::StoreOp::Store,
        }),
        stencil_ops: None,
      }),
      ..Default::default()
    });
    self.context.queue.submit([encoder.finish()]);

    view
  }

  fn create_target(&self, format: wgpu::TextureFormat, usage: wgpu::TextureUsages) -> wgpu::Texture {
    self.context.device.create_texture(&wgpu::TextureDescriptor {
      label: Some("test exposure frame"),
      size: wgpu::Extent3d {
        width: SIZE,
        height: SIZE,
        depth_or_array_layers: 1,
      },
      mip_level_count: 1,
      sample_count: 1,
      dimension: wgpu::TextureDimension::D2,
      format,
      usage: usage | wgpu::TextureUsages::TEXTURE_BINDING,
      view_formats: &[],
      texture_binding_view_dimension: None,
    })
  }

  /// `value`, not below zero, as a half float, the largest one at most.
  fn get_half(value: f32) -> u16 {
    if value >= 65_504.0 {
      return 0x7bff;
    }

    let exponent: f32 = value.log2().floor();

    if exponent < -14.0 {
      return (value * 24.0_f32.exp2()).round() as u16;
    }

    ((exponent as i32 + 15) as u16 * 1024) + ((value / exponent.exp2() - 1.0) * 1024.0).round() as u16
  }
}

fn options(color_space: RenderColorSpace, light_level: RenderLightLevel) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.features.color_space = color_space;
  options.features.light_level = light_level;

  options
}

// A cut's first frame is metered at the old place's scale, far too bright or far too dark, and the step taken whole
// from it lands within a fraction of a stop of where the new place settles, rather than swinging past it: the engine's
// meter reads what the frame shows, so its own step from far off overshoots by stops.
#[test]
fn a_whole_step_lands_where_the_exposure_settles() {
  let Some(context) = create_test_context("to adapt with") else {
    return;
  };

  let gamma: RenderViewOptions = options(RenderColorSpace::Gamma, RenderLightLevel::Authored);
  let authored: RenderViewOptions = options(RenderColorSpace::Linear, RenderLightLevel::Authored);
  let physical: RenderViewOptions = options(RenderColorSpace::Linear, RenderLightLevel::Physical);

  // Each model's dark and bright places.
  for (name, options, dark, bright) in [
    ("gamma", gamma, 0.05, 1.5),
    ("authored", authored, 0.05, 1.5),
    ("physical", physical, 0.05, 800.0),
  ] {
    let mut place: MeteredPlace<'_> = MeteredPlace::new(&context, options);

    place.settle(dark);

    for (from, to) in [(dark, bright), (bright, dark)] {
      place.exposure.restart(ViewRestart::Cut);
      place.meter(to);

      let landed: f32 = place.read_scale();
      let off: f32 = (landed / place.settle(to)).log2();

      assert!(off.abs() < LANDING_STOPS, "{name} from {from} to {to}: {off} stops off");
    }
  }
}
