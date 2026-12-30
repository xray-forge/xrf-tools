use std::path::PathBuf;
use std::sync::LazyLock;

use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Facing, Ray};
use xrf_job::JobHandle;
use xrf_math::glam::Vec3;
use xrf_renderer_core::RayQueryDevice;
use xrf_testing::TestSkip;

use crate::ai::cover::ai_node_covers::AiNodeCovers;
use crate::detail::detail_lighting::DetailLighting;
use crate::geometry::mesh::geometry_mesh::GeometryMesh;
use crate::light::bake::light_backend::LightBackend;
use crate::light::lightmap::lit::lit_chart::LitChart;
use crate::light::point::light_color::LightColor;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::source::light_source::LightSource;
use crate::light::source::light_sources::LightSources;
use crate::ray::gpu::ray_gpu_batch::RayGpuBatch;
use crate::ray::gpu::ray_gpu_scene::RayGpuScene;
use crate::ray::gpu::ray_gpu_single::RayGpuSingle;
use crate::ray::gpu::ray_gpu_tracer::RayGpuTracer;
use crate::ray::ray_backend::RayBackend;
use crate::ray::ray_rules::RayRules;
use crate::ray::ray_trace_device::RayTraceDevice;
use crate::ray::ray_tracing::RayTracing;
use crate::shadow::shadow_materials::ShadowMaterials;
use crate::tests::ai::ai_covers;
use crate::tests::detail::detail_lighter::{lighting, lighting_on, tracer};
use crate::tests::light::charts;

/// Tracing on the GPU without DXC, and with the checkout's.
///
/// Every test shares them, since starting a device takes longer than tracing on it. A test that loses its GPU starts
/// its own.
static GPU_TRACINGS: LazyLock<[RayTracing; 2]> =
  LazyLock::new(|| [None, Some(get_checkout_dxc())].map(|dxc| RayTracing::new(RayBackend::Gpu, dxc, None)));

fn get_checkout_dxc() -> PathBuf {
  PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.sdks/dxc/dxcompiler.dll")
}

/// Returns those of `GPU_TRACINGS` whose GPU started, reporting each other one as skipped.
fn list_gpu_tracings() -> impl Iterator<Item = &'static RayTracing> {
  GPU_TRACINGS.iter().filter(|tracing| can_start_gpu(tracing))
}

fn can_start_gpu(tracing: &RayTracing) -> bool {
  tracing
    .start_gpu()
    .inspect_err(|error| TestSkip::report(format!("no GPU traces rays: {error}")))
    .is_ok()
}

#[test]
fn traces_on_d3d12_with_the_dxc_of_the_checkout() -> XrfResult {
  let tracing: &RayTracing = &GPU_TRACINGS[1];

  if get_checkout_dxc().is_file() && can_start_gpu(tracing) {
    let name: &str = &tracing.start_gpu()?.name;

    assert!(name.ends_with("(D3D12)"), "{name}");
  }

  Ok(())
}

#[test]
fn stops_a_ray_at_a_face_seen_from_its_front_alone() -> XrfResult {
  let tracer: BvhTracer = tracer();
  let rays: [Ray; 4] = [
    // Down onto the ground's front.
    Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0),
    // Up through the ground's back, then into the open beside the roof.
    Ray::new(Vec3::new(0.5, 0.0, 1.0), Vec3::Y, 10.0),
    // Up onto the roof's underside, its front.
    Ray::new(Vec3::new(3.0, 1.0, 1.0), Vec3::Y, 10.0),
    // Down toward the ground, but too short to reach it.
    Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 1.0),
  ];

  for tracing in list_gpu_tracings() {
    let device: &RayQueryDevice = tracing.start_gpu()?;
    let name: &str = &device.name;
    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
    let batch = |skip: u32| RayGpuBatch {
      singles: rays
        .iter()
        .zip(0..)
        .map(|(ray, index)| RayGpuSingle::new(ray, index, skip))
        .collect(),
      ray_count: rays.len(),
      ..RayGpuBatch::default()
    };

    assert_eq!(
      gpu.trace(&batch(RayGpuScene::NO_SKIP), RayRules::DETAILS)?,
      [0.0, 1.0, 0.0, 1.0],
      "{name}"
    );
    // By xrLC's rules a face stops a ray from either side.
    assert_eq!(
      gpu.trace(&batch(RayGpuScene::NO_SKIP), RayRules::LEVEL)?,
      [0.0, 0.0, 0.0, 1.0],
      "{name}"
    );
  }

  Ok(())
}

#[test]
fn passes_a_ray_through_its_own_face_by_xrlc_s_rules() -> XrfResult {
  let tracer: BvhTracer = tracer();
  // The ground stops the ray unless its face is skipped.
  let ray: Ray = Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0);
  let mut met: Option<u32> = None;

  xrf_geometry::Tracer::for_each_hit(&tracer, &ray, |hit| met = met.or(Some(hit.face)));

  let met: u32 = met.expect("the ray meets the ground");

  for tracing in list_gpu_tracings() {
    let device: &RayQueryDevice = tracing.start_gpu()?;
    let name: &str = &device.name;
    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
    let batch = |skip: u32| RayGpuBatch {
      singles: vec![RayGpuSingle::new(&ray, 0, skip)],
      ray_count: 1,
      ..RayGpuBatch::default()
    };

    assert_eq!(
      gpu.trace(&batch(gpu.scene.get_skip(Some(met))), RayRules::LEVEL)?,
      [1.0],
      "{name}"
    );
    assert_eq!(
      gpu.trace(&batch(RayGpuScene::NO_SKIP), RayRules::LEVEL)?,
      [0.0],
      "{name}"
    );
    // The detail lighter's rules skip no face.
    assert_eq!(
      gpu.trace(&batch(gpu.scene.get_skip(Some(met))), RayRules::DETAILS)?,
      [0.0],
      "{name}"
    );
  }

  Ok(())
}

#[test]
fn stops_a_ray_at_another_face_than_its_own() -> XrfResult {
  let tracer: BvhTracer = tracer();
  // Down through the roof and the ground. The device may end the ray at either, so skipping each in turn also covers a
  // ray that ends at the skipped one with the other still to find.
  let ray: Ray = Ray::new(Vec3::new(3.1, 10.0, 0.7), Vec3::NEG_Y, 20.0);
  let mut met: Vec<u32> = Vec::new();

  xrf_geometry::Tracer::for_each_hit_facing(&tracer, &ray, Facing::Both, |hit| met.push(hit.face));

  assert_eq!(met.len(), 2, "the ray meets the roof and the ground");

  for tracing in list_gpu_tracings() {
    let device: &RayQueryDevice = tracing.start_gpu()?;
    let name: &str = &device.name;
    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
    let batch: RayGpuBatch = RayGpuBatch {
      singles: met
        .iter()
        .zip(0..)
        .map(|(face, index)| RayGpuSingle::new(&ray, index, gpu.scene.get_skip(Some(*face))))
        .collect(),
      ray_count: met.len(),
      ..RayGpuBatch::default()
    };

    assert_eq!(gpu.trace(&batch, RayRules::LEVEL)?, [0.0, 0.0], "{name}");
  }

  Ok(())
}

#[test]
fn lights_a_chart_by_a_lamp_and_the_sun_as_the_cpu_does() -> XrfResult {
  let mesh: GeometryMesh = charts::floor_and_wall(0.0);
  // A lamp 6 m above the wall's foot and 1 m behind it, so the wall shades the floor's far half.
  let lamp: LightSource = LightSource {
    is_directional: false,
    is_point: true,
    position: Vec3::new(1.0, 6.0, 3.0),
    direction: Vec3::NEG_Y,
    range: 10.0,
    range_squared: 100.0,
    ..charts::sun(1.0)
  };
  let lights: LightSources = LightSources {
    rgb: vec![lamp],
    hemi: Vec::new(),
    sun: vec![charts::sun(0.8)],
  };
  let on_cpu: LitChart = charts::light_by(&mesh, &lights, |lighter, floor| lighter.light(floor));

  assert!(
    on_cpu
      .layer
      .surface
      .iter()
      .any(|texel| *texel != on_cpu.layer.surface[0]),
    "the lamp's shadow leaves the chart more than one colour"
  );

  for tracing in list_gpu_tracings() {
    let on_gpu: Vec<LitChart> = charts::light_by(&mesh, &lights, |lighter, floor| {
      LightBackend::start(tracing, lighter)?.light_charts(lighter, std::slice::from_ref(floor), &JobHandle::inert())
    })?;

    assert_eq!(on_gpu, std::slice::from_ref(&on_cpu), "{}", tracing.start_gpu()?.name);
  }

  Ok(())
}

#[test]
fn lights_samples_on_no_face_as_the_cpu_does() -> XrfResult {
  let mesh: GeometryMesh = charts::floor_and_wall(0.0);
  // A lamp behind the wall: samples near the wall are in its shadow, those further out see the lamp over it.
  let lights: LightSources = LightSources {
    rgb: vec![LightSource {
      is_directional: false,
      is_point: true,
      position: Vec3::new(1.0, 6.0, 3.0),
      direction: Vec3::NEG_Y,
      range: 10.0,
      range_squared: 100.0,
      ..charts::sun(1.0)
    }],
    hemi: vec![charts::sun(0.5)],
    sun: vec![charts::sun(0.8)],
  };
  let samples: Vec<LightSamplePoint> = (0..600)
    .map(|index| {
      let step: f32 = index as f32 / 600.0;

      LightSamplePoint::new(
        Vec3::new(0.1 + 1.8 * step, 0.5, 0.2 + 1.6 * step),
        Vec3::new(0.0, 1.0, 0.25).normalize(),
      )
    })
    .collect();
  let light = |tracing: &RayTracing| {
    charts::light_by(&mesh, &lights, |lighter, _| {
      LightBackend::start(tracing, lighter)?.light_samples(lighter, &samples)
    })
  };
  let on_cpu: Vec<LightColor> = light(&RayTracing::on_cpu())?;

  assert!(
    on_cpu.iter().any(|color| color.rgb == Vec3::ZERO),
    "the wall shades some from the lamp"
  );
  assert!(
    on_cpu.iter().any(|color| color.rgb != Vec3::ZERO),
    "the lamp reaches some over the wall"
  );
  assert!(on_cpu.iter().all(|color| color.sun == 0.8 && color.hemi == 0.5));

  for tracing in list_gpu_tracings() {
    let name: &str = &tracing.start_gpu()?.name;
    let on_gpu: Vec<LightColor> = light(tracing)?;

    assert_eq!(on_gpu.len(), on_cpu.len());

    // The lamp's attenuation and cosine differ from the CPU's in a last bit, about 500 times less than a stored step.
    for (on_gpu, on_cpu) in on_gpu.iter().zip(&on_cpu) {
      assert!(
        on_gpu.rgb.abs_diff_eq(on_cpu.rgb, 1.0e-6),
        "{name}: {on_gpu:?}, {on_cpu:?}"
      );
      assert_eq!((on_gpu.hemi, on_gpu.sun), (on_cpu.hemi, on_cpu.sun), "{name}");
    }
  }

  Ok(())
}

#[test]
fn lights_the_slots_as_the_cpu_does() -> XrfResult {
  for tracing in list_gpu_tracings() {
    let on_gpu: DetailLighting = lighting_on(tracing)?;

    assert_eq!(on_gpu.details, lighting()?.details, "{}", on_gpu.traced_on);
    assert!(
      matches!(on_gpu.traced_on, RayTraceDevice::Gpu { .. }),
      "{}",
      on_gpu.traced_on
    );
  }

  Ok(())
}

#[test]
fn covers_the_ai_map_as_the_cpu_does() -> XrfResult {
  let tracer: BvhTracer = ai_covers::wall();
  let on_cpu: Vec<AiNodeCovers> = ai_covers::covers(&tracer, &RayTracing::on_cpu())?;

  for tracing in list_gpu_tracings() {
    assert_eq!(
      ai_covers::covers(&tracer, tracing)?,
      on_cpu,
      "{}",
      tracing.start_gpu()?.name
    );
  }

  Ok(())
}

/// A lost GPU must fail both a trace and a new scene, so a compile free to choose continues on the CPU.
#[test]
fn a_lost_gpu_fails_a_trace_and_starts_no_scene() -> XrfResult {
  let tracing: RayTracing = RayTracing::new(RayBackend::Gpu, None, None);

  if !can_start_gpu(&tracing) {
    return Ok(());
  }

  let device: &RayQueryDevice = tracing.start_gpu()?;
  let tracer: BvhTracer = tracer();
  let ray: Ray = Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0);
  let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
  let batch: RayGpuBatch = RayGpuBatch {
    singles: vec![RayGpuSingle::new(&ray, 0, RayGpuScene::NO_SKIP)],
    ray_count: 1,
    ..RayGpuBatch::default()
  };

  assert_eq!(gpu.trace(&batch, RayRules::LEVEL)?, [0.0]);

  device.device.destroy();

  assert!(gpu.trace(&batch, RayRules::LEVEL).is_err());
  assert!(RayGpuScene::new(device, &tracer, &ShadowMaterials::new_opaque(4)).is_err());

  Ok(())
}
