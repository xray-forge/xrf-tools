use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};
use xrf_renderer_contract::{
  CameraView, RenderColorSpace, RenderLightLevel, RenderLighting, RenderRect, RenderViewOptions,
};
use xrf_renderer_core::{
  BufferInit, FrameGraph, GraphBindings, GraphColorAttachment, GraphCompileOptions, GraphDepthAttachment, GraphRuntime,
  GraphTexture, GraphTextureDescriptor, StorageArray, StorageValue,
};

use crate::feature::effects::display_blend::display_blend_parameters::DisplayBlendParameters;
use crate::feature::effects::particles::particle_batch::ParticleBatch;
use crate::feature::effects::particles::particle_parameters::ParticleParameters;
use crate::feature::image::exposure::adaptation::exposure_decisions::ExposureDecisions;
use crate::feature::image::exposure::adaptation::exposure_state::ExposureState;
use crate::feature::lighting::shadows::cascades::sun_shadow_map_parameters::SunShadowMapParameters;
use crate::feature::lighting::shadows::shadow_uniform::ShadowUniform;
use crate::frame::frame_encoder::FrameEncoder;
use crate::frame::targets::view_targets::ViewTargets;
use crate::lighting::unit::light_units::LightUnits;
use crate::pass::frame_lighting::lighting_frame::LightingFrame;
use crate::pass::frame_lighting::lighting_uniform::LightingUniform;
use crate::pass::level_passes::LevelPasses;
use crate::pass::view::camera_uniform::CameraUniform;
use crate::pass::view::first_person_lens::FirstPersonLens;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::particles::particle_blend::ParticleBlend;
use crate::scene::level::particles::particle_surface_record::ParticleSurfaceRecord;
use crate::scene::level::particles::particle_vertex::ParticleVertex;
use crate::shader::shader_library::ShaderLibrary;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_gpu::build_test_gpu;
use crate::thread::gpu::gpu_state::GpuState;

const LEVELS: [Option<RenderLightLevel>; 4] = [
  None,
  Some(RenderLightLevel::Authored),
  Some(RenderLightLevel::Anchored),
  Some(RenderLightLevel::Physical),
];

// Grey a slot without a texture samples as.
const UNTEXTURED: f32 = 128.0 / 255.0;

fn options_at(level: Option<RenderLightLevel>) -> RenderViewOptions {
  let mut options: RenderViewOptions = RenderViewOptions::default();

  options.mode.is_lit = true;
  options.mode.is_wireframe = false;

  if let Some(level) = level {
    options.features.color_space = RenderColorSpace::Linear;
    options.features.light_level = level;
  }

  options
}

fn noon_at(share: f32) -> RenderLighting {
  let noon: RenderLighting = RenderLighting::default();

  RenderLighting {
    sun_color: noon.sun_color * share,
    hemisphere_color: noon.hemisphere_color * share,
    ambient_color: noon.ambient_color * share,
    ..noon
  }
}

fn read_half(bits: u16) -> f32 {
  let (exponent, fraction): (i32, f32) = (i32::from(bits >> 10), f32::from(bits & 0x3ff) / 1024.0);

  if exponent == 0 {
    fraction * 2.0_f32.powi(-14)
  } else {
    (1.0 + fraction) * 2.0_f32.powi(exponent - 15)
  }
}

fn clear_depth(device: &wgpu::Device, queue: &wgpu::Queue, view: &wgpu::TextureView, depth: f32) {
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
    label: Some("particles test depth"),
    depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
      view,
      depth_ops: Some(wgpu::Operations {
        load: wgpu::LoadOp::Clear(depth),
        store: wgpu::StoreOp::Store,
      }),
      stencil_ops: None,
    }),
    ..Default::default()
  });
  queue.submit([encoder.finish()]);
}

fn create_shadow(device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
  let texture: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
    label: Some("particles test shadow"),
    size: wgpu::Extent3d::default(),
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: ViewTargets::DEPTH,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });

  clear_depth(device, queue, &texture.create_view(&Default::default()), 1.0);

  texture.create_view(&wgpu::TextureViewDescriptor {
    dimension: Some(wgpu::TextureViewDimension::D2Array),
    ..Default::default()
  })
}

#[derive(Clone, Copy)]
struct SpriteCase<'a> {
  blend: ParticleBlend,
  options: &'a RenderViewOptions,
  lighting: &'a RenderLighting,
  is_shadowed: bool,
  /// Distance ahead of the eye in metres.
  distance: f32,
  is_first_person: bool,
  lens: Option<FirstPersonLens>,
  /// Depth the scene holds behind or before it.
  depth: f32,
  /// Opacity its particle is painted with.
  opacity: u8,
  /// Light the scene holds behind it.
  behind: f32,
  /// Number of sprites drawn one over another.
  layers: u32,
}

fn create_camera() -> CameraView {
  CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.1, 100.0)
}

fn get_depth(view_projection: Mat4, distance: f32) -> f32 {
  view_projection.project_point3(Vec3::new(0.0, 0.0, -distance)).z
}

fn draw_sprite(gpu: &GpuState, shaders: &ShaderLibrary, case: SpriteCase<'_>) -> Vec3 {
  let SpriteCase {
    blend,
    options,
    lighting,
    is_shadowed,
    distance,
    is_first_person,
    lens,
    depth: stored,
    opacity,
    behind,
    layers,
  } = case;
  let (device, queue): (&wgpu::Device, &wgpu::Queue) = (&gpu.context.device, &gpu.context.queue);
  let passes: LevelPasses<'_> = gpu.get_level_passes(shaders);
  let view: ViewBinding = ViewBinding::new(device, &gpu.view_layout);
  let camera: CameraView = create_camera();
  let mut encoder: FrameEncoder = FrameEncoder::new(device, FrameEncoder::create_belt(device));

  view.write(
    &mut encoder,
    &CameraUniform::new(
      &camera,
      RenderRect {
        x: 0,
        y: 0,
        width: 1,
        height: 1,
      },
      Vec4::ONE,
    )
    .with_physical_light(options)
    .with_linear_scene(options.is_scene_linear())
    .with_first_person(lens),
  );
  queue.submit([encoder.finish().0]);

  let mut uniform: LightingUniform = LightingUniform::new(
    lighting,
    Mat4::IDENTITY,
    options,
    &LightingFrame {
      exposure: ExposureDecisions::default(),
      display: Vec4::ZERO,
      light_units: LightUnits::of(options, lighting),
      daylight: None,
      sky_blend: 0.0,
      is_irradiance_up: false,
      cloud_drift: Vec4::ZERO,
      sun_sprite: Vec4::ZERO,
    },
  );

  // Projected sky of the frame's first pass, uniform here.
  if options.is_light_linear() {
    uniform.sky_harmonics[0] = lighting.hemisphere_color.extend(0.0);
  }

  // Every point falls in the middle of the one cascade.
  let shadow_uniform: ShadowUniform = ShadowUniform {
    matrices: [Mat4::from_cols(Vec4::ZERO, Vec4::ZERO, Vec4::ZERO, Vec4::new(0.0, 0.0, 0.5, 1.0)); 4],
    count: u32::from(is_shadowed),
    resolution: 1.0,
    ..bytemuck::Zeroable::zeroed()
  };
  let shadow: wgpu::TextureView = create_shadow(device, queue);
  let corners: [ParticleVertex; 4] =
    [(-10.0, -10.0), (-10.0, 10.0), (10.0, -10.0), (10.0, 10.0)].map(|(x, y)| ParticleVertex {
      position: Vec3::new(x, y, -distance),
      color: u32::from_le_bytes([u8::MAX, u8::MAX, u8::MAX, opacity]),
      uv: Vec2::splat(0.5),
      surface: 0,
      flags: if is_first_person {
        ParticleVertex::IS_FIRST_PERSON
      } else {
        0
      },
    });
  let create_storage = |contents: &[u8]| -> wgpu::Buffer {
    BufferInit::create(
      device,
      &wgpu::util::BufferInitDescriptor {
        label: Some("particles test storage"),
        contents,
        usage: wgpu::BufferUsages::STORAGE,
      },
    )
  };
  let vertices: wgpu::Buffer = create_storage(bytemuck::cast_slice(&corners.repeat(layers as usize)));
  // Slot without a texture, a mid grey.
  let surfaces: wgpu::Buffer = create_storage(bytemuck::bytes_of(&ParticleSurfaceRecord::default()));
  let exposure: wgpu::Buffer = create_storage(bytemuck::bytes_of(&ExposureState {
    adapted: 1.0,
    used: 1.0,
    ..bytemuck::Zeroable::zeroed()
  }));
  let scene: wgpu::Texture = device.create_texture(&wgpu::TextureDescriptor {
    label: Some("particles test scene"),
    size: wgpu::Extent3d::default(),
    mip_level_count: 1,
    sample_count: 1,
    dimension: wgpu::TextureDimension::D2,
    format: ViewTargets::SCENE,
    usage: wgpu::TextureUsages::RENDER_ATTACHMENT
      | wgpu::TextureUsages::STORAGE_BINDING
      | wgpu::TextureUsages::TEXTURE_BINDING
      | wgpu::TextureUsages::COPY_SRC,
    view_formats: &[],
    texture_binding_view_dimension: None,
  });
  let scene_view: wgpu::TextureView = scene.create_view(&Default::default());
  let depth: wgpu::TextureView = ViewTargets::create_depth(device, (1, 1));

  clear_depth(device, queue, &depth, stored);

  let batches: [ParticleBatch; 1] = [ParticleBatch {
    blend,
    first: 0,
    count: layers,
  }];
  let mut runtime: GraphRuntime = GraphRuntime::new(device, queue);

  {
    let mut graph: FrameGraph<'_> = FrameGraph::new();
    let mut bindings: GraphBindings<'_> = GraphBindings::new();
    let depth_target = bindings.import_view(&mut graph, "particles test depth", &depth);
    let target = bindings.import_view(&mut graph, "particles test scene", &scene_view);
    let parameters: ParticleParameters<'_> = ParticleParameters {
      vertices: StorageArray::new(bindings.import_buffer(&mut graph, "particles test vertices", &vertices)),
      surfaces: StorageArray::new(bindings.import_buffer(&mut graph, "particles test surfaces", &surfaces)),
      lighting: runtime.push_uniform(&uniform),
      exposure: StorageValue::new(bindings.import_buffer(&mut graph, "particles test exposure", &exposure)),
      sun_maps: SunShadowMapParameters {
        cascades: bindings.import_view(&mut graph, "particles test shadow", &shadow),
      },
      shadows: runtime.push_uniform(&shadow_uniform),
      depth_target,
      clamped_sampler: passes.effects.particles.get_clamped_sampler(),
    };

    let layer: GraphTexture = graph.create_texture(GraphTextureDescriptor::new_2d(
      "particles test layer",
      1,
      1,
      ViewTargets::SCENE,
    ));
    let blend: DisplayBlendParameters = DisplayBlendParameters {
      scene: target,
      layer,
      lighting: parameters.lighting,
      exposure: parameters.exposure,
    };
    let whole: [RenderRect; 1] = [RenderRect {
      x: 0,
      y: 0,
      width: 1,
      height: 1,
    }];

    graph
      .add_raster_pass("particles test scene")
      .color(GraphColorAttachment::new(
        target,
        wgpu::LoadOp::Clear(wgpu::Color {
          r: f64::from(behind),
          g: f64::from(behind),
          b: f64::from(behind),
          a: 1.0,
        }),
      ))
      .record(|_| {});

    if options.is_scene_linear() {
      graph
        .add_raster_pass("particles test layer")
        .color(GraphColorAttachment::new(
          layer,
          wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT),
        ))
        .record(|_| {});
    }

    // A scene that holds display values already is drawn into directly.
    graph
      .add_raster_pass("particles test")
      .color(GraphColorAttachment::new(
        if options.is_scene_linear() { layer } else { target },
        wgpu::LoadOp::Load,
      ))
      .depth(GraphDepthAttachment::new_read_only(depth_target))
      .parameters(&parameters)
      .record(|context| {
        passes.effects.particles.record_colour(
          context,
          &view,
          &parameters,
          gpu.textures.get_bind_group(None),
          &batches,
        );
      });

    if options.is_scene_linear() {
      graph
        .add_compute_pass("particles test into scene")
        .parameters(&blend)
        .record(|context| passes.effects.display_blend.record(context, &view, &blend, &whole));
    }

    let commands: Vec<wgpu::CommandBuffer> = graph
      .compile(&GraphCompileOptions::default())
      .unwrap()
      .execute((device, queue), &mut runtime, &bindings)
      .unwrap()
      .commands;

    queue.submit(commands);
  }

  let readback: wgpu::Buffer = device.create_buffer(&wgpu::BufferDescriptor {
    label: Some("particles test readback"),
    size: 8,
    usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
    mapped_at_creation: false,
  });
  let mut encoder: wgpu::CommandEncoder = device.create_command_encoder(&Default::default());

  encoder.copy_texture_to_buffer(
    scene.as_image_copy(),
    wgpu::TexelCopyBufferInfo {
      buffer: &readback,
      layout: wgpu::TexelCopyBufferLayout::default(),
    },
    wgpu::Extent3d::default(),
  );
  queue.submit([encoder.finish()]);
  readback.slice(..).map_async(wgpu::MapMode::Read, |_| ());
  device.poll(wgpu::PollType::wait_indefinitely()).unwrap();

  let texel: [u16; 4] = bytemuck::pod_read_unaligned(&readback.slice(..).get_mapped_range().unwrap());

  Vec3::new(read_half(texel[0]), read_half(texel[1]), read_half(texel[2]))
}

// Under linear lighting a sprite covering the scene darkens with the light and in shadow. An added one shows as
// painted, as does every sprite under the engine's light.
#[test]
fn only_covering_sprites_show_the_light_on_them_and_only_under_linear_lighting() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();

  for level in LEVELS {
    let options: RenderViewOptions = options_at(level);
    let draw = |blend: ParticleBlend, share: f32, is_shadowed: bool| {
      draw_sprite(
        &gpu,
        &shaders,
        SpriteCase {
          blend,
          options: &options,
          lighting: &noon_at(share),
          is_shadowed,
          distance: 5.0,
          is_first_person: false,
          lens: None,
          depth: 0.0,
          opacity: u8::MAX,
          behind: 0.0,
          layers: 1,
        },
      )
    };

    for blend in [
      ParticleBlend::Opaque,
      ParticleBlend::CutOut,
      ParticleBlend::Blend,
      ParticleBlend::Add,
      ParticleBlend::AlphaAdd,
    ] {
      let case: String = format!("{blend:?} at {level:?}");
      let lit: Vec3 = draw(blend, 1.0, false);
      let dim: Vec3 = draw(blend, 0.1, false);
      let shadowed: Vec3 = draw(blend, 1.0, true);

      assert!(lit.min_element() > 0.0, "{case}: {lit}");

      if level.is_some() && blend.is_covering() {
        assert!(
          dim.max_element() < lit.min_element() * 0.5,
          "{case}: {dim} against {lit}"
        );
        assert!(shadowed.cmplt(lit).all(), "{case}: {shadowed} in shadow against {lit}");
        assert!(
          shadowed.min_element() > 0.0,
          "{case}: the sky still lights it in shadow"
        );
      } else {
        assert_eq!(dim, lit, "{case}");
        assert_eq!(shadowed, lit, "{case} in shadow");
      }
    }
  }
}

#[test]
fn stacked_smoke_and_fire_blend_over_any_ground_as_display_values_do() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let land: f32 = get_depth(create_camera().get_view_projection(), 50.0);
  // The engine's curve and its display's, whose white is 1.7.
  let encode = |light: f32| (light * (1.0 + light / 2.89) / (1.0 + light)).powf(1.0 / 2.2);
  let options: RenderViewOptions = options_at(Some(RenderLightLevel::Authored));
  // Dim enough that lit white stays below painted white, where added sprites stop.
  let lighting: RenderLighting = noon_at(0.01);
  let draw = |blend: ParticleBlend, opacity: u8, layers: u32, behind: f32, depth: f32| {
    encode(
      draw_sprite(
        &gpu,
        &shaders,
        SpriteCase {
          blend,
          options: &options,
          lighting: &lighting,
          is_shadowed: false,
          distance: 5.0,
          is_first_person: false,
          lens: None,
          depth,
          opacity,
          behind,
          layers,
        },
      )
      .y,
    )
  };
  let smoke: f32 = draw(ParticleBlend::Blend, u8::MAX, 1, 0.0, land);
  let flame: f32 = draw(ParticleBlend::AlphaAdd, u8::MAX, 1, 0.0, land);

  for (behind, depth) in [(0.0, land), (0.01, land), (0.3, land), (0.3, 0.0), (4.0, 0.0)] {
    let under: f32 = encode(behind);

    for (opacity, layers) in [(15, 1_u8), (15, 8), (60, 3), (180, 5)] {
      let share: f32 = f32::from(opacity) / 255.0;
      let case: String = format!("{layers} at {opacity} over {behind} at depth {depth}");
      let veiled: f32 = smoke + (under - smoke) * (1.0 - share).powi(i32::from(layers));
      let lit: f32 = (under + flame * share * f32::from(layers)).min(under.max(1.0));
      let drawn: f32 = draw(ParticleBlend::Blend, opacity, u32::from(layers), behind, depth);
      let added: f32 = draw(ParticleBlend::AlphaAdd, opacity, u32::from(layers), behind, depth);

      assert!((drawn - veiled).abs() < 4e-3, "smoke, {case}: {drawn} not {veiled}");
      assert!((added - lit).abs() < 4e-3, "fire, {case}: {added} not {lit}");
    }

    for (blend, times) in [(ParticleBlend::Multiply, 1.0), (ParticleBlend::MultiplyDoubled, 2.0)] {
      let factor: f32 = UNTEXTURED * times;
      let drawn: f32 = draw(blend, u8::MAX, 2, behind, depth);

      assert!(
        (drawn - (under * factor * factor).min(under.max(1.0))).abs() < 4e-3,
        "{blend:?} over {behind} at depth {depth}: {drawn}"
      );
    }
  }
}

// Only a nearer first-person surface covers a first-person sprite, and it fades into a farther one by their true
// distances. A view without the lens draws none of it.
#[test]
fn first_person_sprites_draw_before_the_world_and_among_first_person_objects() {
  let Some(context) = create_test_context("to draw with") else {
    return;
  };
  let shaders: ShaderLibrary = ShaderLibrary::default();
  let gpu: GpuState = build_test_gpu(context, &shaders).unwrap();
  let camera: CameraView = create_camera();
  let lens: FirstPersonLens = FirstPersonLens::of(&camera, Some(40.0)).expect("a lens over a perspective");
  let options: RenderViewOptions = options_at(None);
  let lighting: RenderLighting = noon_at(1.0);
  let world_at = |distance: f32| get_depth(camera.get_view_projection(), distance);
  let first_person_at = |distance: f32| get_depth(lens.get_view_projection(&camera), distance);

  for blend in [ParticleBlend::Blend, ParticleBlend::Add] {
    let ordinary: SpriteCase<'_> = SpriteCase {
      blend,
      options: &options,
      lighting: &lighting,
      is_shadowed: false,
      distance: 0.5,
      is_first_person: false,
      lens: Some(lens),
      depth: 0.0,
      opacity: u8::MAX,
      behind: 0.0,
      layers: 1,
    };
    let first_person: SpriteCase<'_> = SpriteCase {
      is_first_person: true,
      ..ordinary
    };
    let draw = |case: SpriteCase<'_>, depth: f32| draw_sprite(&gpu, &shaders, SpriteCase { depth, ..case });
    let whole: Vec3 = draw(ordinary, 0.0);

    assert!(whole.min_element() > 0.0, "{blend:?}: {whole}");
    assert_eq!(draw(first_person, 0.0), whole, "{blend:?} over nothing");
    assert_eq!(
      draw(ordinary, world_at(0.2)),
      Vec3::ZERO,
      "{blend:?} behind a world surface"
    );
    assert_eq!(
      draw(first_person, world_at(0.2)),
      whole,
      "{blend:?} first-person behind a world surface"
    );
    assert_eq!(
      draw(first_person, first_person_at(0.3)),
      Vec3::ZERO,
      "{blend:?} behind a first-person surface"
    );

    let faded: Vec3 = draw(ordinary, world_at(0.9));

    assert!(
      faded.min_element() > 0.0 && faded.cmplt(whole * 0.9).all(),
      "{blend:?}: {faded} of {whole}"
    );

    for (behind, depth) in [("the world", world_at(0.9)), ("first-person", first_person_at(0.9))] {
      let drawn: Vec3 = draw(first_person, depth);

      assert!(
        drawn.abs_diff_eq(faded, whole.max_element() * 0.02),
        "{blend:?} before {behind}: {drawn} against {faded}"
      );
    }

    assert_eq!(
      draw(
        SpriteCase {
          lens: None,
          ..first_person
        },
        0.0
      ),
      Vec3::ZERO,
      "{blend:?} without the lens"
    );
  }
}
