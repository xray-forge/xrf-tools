use std::path::PathBuf;

use xrf_error::XrfResult;
use xrf_geometry::{BvhTracer, Facing, Ray};
use xrf_math::glam::Vec3;
use xrf_renderer_core::{GpuInstanceFlags, RayQueryDevice, RayQueryDeviceDescriptor};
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

fn dxcs() -> [Option<PathBuf>; 2] {
  [
    None,
    Some(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../.sdks/dxc/dxcompiler.dll")),
  ]
}

fn device(dxc: Option<&PathBuf>) -> Option<RayQueryDevice> {
  RayQueryDevice::request(RayQueryDeviceDescriptor {
    dxc: dxc.map(PathBuf::as_path),
    gpu: None,
    flags: GpuInstanceFlags::read_for_tests(),
  })
  .inspect_err(|error| TestSkip::report(format!("no GPU traces rays: {error}")))
  .ok()
}

#[test]
fn stops_a_ray_at_a_face_seen_from_its_front_alone() -> XrfResult {
  let tracer: BvhTracer = tracer();
  let rays: [Ray; 4] = [
    // Down onto the ground's top, its front.
    Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0),
    // Up through the ground from below, its back, then into the open beside the roof.
    Ray::new(Vec3::new(0.5, 0.0, 1.0), Vec3::Y, 10.0),
    // Up onto the roof's underside, its front.
    Ray::new(Vec3::new(3.0, 1.0, 1.0), Vec3::Y, 10.0),
    // Down toward the ground, ending short of it.
    Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 1.0),
  ];

  for dxc in dxcs() {
    let Some(device) = device(dxc.as_ref()) else {
      continue;
    };
    let name: String = device.name.clone();

    // Where the checkout holds DXC, the device asked with it traces on D3D12 rather than falling back.
    if dxc.as_ref().is_some_and(|dxc| dxc.is_file()) {
      assert!(name.ends_with("(D3D12)"), "{name}");
    }

    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(&device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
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
    // By xrLC's rules a face stops a ray from either side: the ground's back too.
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
  // The ground stops it unless it passes the face it meets.
  let ray: Ray = Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0);
  let mut met: Option<u32> = None;

  xrf_geometry::Tracer::for_each_hit(&tracer, &ray, |hit| met = met.or(Some(hit.face)));

  let met: u32 = met.expect("the ray meets the ground");

  for dxc in dxcs() {
    let Some(device) = device(dxc.as_ref()) else {
      continue;
    };
    let name: String = device.name.clone();
    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(&device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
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
    // The detail lighter's rules pass no face.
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
  // Down through the roof and the ground. The device ends the ray at whichever it likes, so passing each in turn also
  // has it end at the one passed, the other still to be found.
  let ray: Ray = Ray::new(Vec3::new(3.1, 10.0, 0.7), Vec3::NEG_Y, 20.0);
  let mut met: Vec<u32> = Vec::new();

  xrf_geometry::Tracer::for_each_hit_facing(&tracer, &ray, Facing::Both, |hit| met.push(hit.face));

  assert_eq!(met.len(), 2, "the ray meets the roof and the ground");

  for dxc in dxcs() {
    let Some(device) = device(dxc.as_ref()) else {
      continue;
    };
    let name: String = device.name.clone();
    let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(&device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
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
  // A lamp 6 m over the wall's foot, 1 m behind it: the wall's top shades the floor's far half from it.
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

  for dxc in dxcs() {
    if device(dxc.as_ref()).is_none() {
      continue;
    }

    let tracing: RayTracing = RayTracing::new(RayBackend::Gpu, dxc.clone(), None);
    let on_gpu: Vec<LitChart> = charts::light_by(&mesh, &lights, |lighter, floor| {
      LightBackend::start(&tracing, lighter)?.light_charts(
        lighter,
        std::slice::from_ref(floor),
        &xrf_job::JobHandle::inert(),
      )
    })?;

    assert_eq!(on_gpu, std::slice::from_ref(&on_cpu), "{dxc:?}");
  }

  Ok(())
}

#[test]
fn lights_samples_on_no_face_as_the_cpu_does() -> XrfResult {
  let mesh: GeometryMesh = charts::floor_and_wall(0.0);
  // A lamp behind the wall: the samples near the wall are in its shadow, those further out see the lamp over it.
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
  let light = |backend: RayBackend, dxc: Option<&std::path::Path>| {
    charts::light_by(&mesh, &lights, |lighter, _| {
      LightBackend::start(
        &RayTracing::new(backend, dxc.map(std::path::Path::to_path_buf), None),
        lighter,
      )?
      .light_samples(lighter, &samples)
    })
  };
  let on_cpu: Vec<LightColor> = light(RayBackend::Cpu, None)?;

  assert!(
    on_cpu.iter().any(|color| color.rgb == Vec3::ZERO),
    "the wall shades some from the lamp"
  );
  assert!(
    on_cpu.iter().any(|color| color.rgb != Vec3::ZERO),
    "the lamp reaches some over the wall"
  );
  assert!(on_cpu.iter().all(|color| color.sun == 0.8 && color.hemi == 0.5));

  for dxc in dxcs() {
    if device(dxc.as_ref()).is_none() {
      continue;
    }

    let on_gpu: Vec<LightColor> = light(RayBackend::Gpu, dxc.as_deref())?;

    assert_eq!(on_gpu.len(), on_cpu.len());

    // The lamp's attenuation and cosine part from the CPU's in a last bit, some 500 times under a stored step.
    for (on_gpu, on_cpu) in on_gpu.iter().zip(&on_cpu) {
      assert!(
        on_gpu.rgb.abs_diff_eq(on_cpu.rgb, 1.0e-6),
        "{dxc:?}: {on_gpu:?}, {on_cpu:?}"
      );
      assert_eq!((on_gpu.hemi, on_gpu.sun), (on_cpu.hemi, on_cpu.sun), "{dxc:?}");
    }
  }

  Ok(())
}

#[test]
fn lights_the_slots_as_the_cpu_does() -> XrfResult {
  for dxc in dxcs() {
    if device(dxc.as_ref()).is_none() {
      continue;
    }

    let on_gpu: DetailLighting = lighting_on(RayBackend::Gpu, dxc.as_deref())?;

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
  let on_cpu: Vec<AiNodeCovers> = ai_covers::covers(&tracer, RayBackend::Cpu, None)?;

  for dxc in dxcs() {
    if device(dxc.as_ref()).is_none() {
      continue;
    }

    assert_eq!(
      ai_covers::covers(&tracer, RayBackend::Gpu, dxc.as_deref())?,
      on_cpu,
      "{dxc:?}"
    );
  }

  Ok(())
}

/// A GPU lost during a compile is an error to whatever traces on it, and to a scene started on it after, so a compile
/// free to choose goes on tracing on the CPU.
#[test]
fn a_lost_gpu_fails_a_trace_and_starts_no_scene() -> XrfResult {
  let Some(device) = device(None) else {
    return Ok(());
  };
  let tracer: BvhTracer = tracer();
  let ray: Ray = Ray::new(Vec3::new(0.5, 2.0, 1.0), Vec3::NEG_Y, 10.0);
  let gpu: RayGpuTracer = RayGpuTracer::new(RayGpuScene::new(&device, &tracer, &ShadowMaterials::new_opaque(4))?)?;
  let batch: RayGpuBatch = RayGpuBatch {
    singles: vec![RayGpuSingle::new(&ray, 0, RayGpuScene::NO_SKIP)],
    ray_count: 1,
    ..RayGpuBatch::default()
  };

  assert_eq!(gpu.trace(&batch, RayRules::LEVEL)?, [0.0]);

  device.device.destroy();

  assert!(gpu.trace(&batch, RayRules::LEVEL).is_err());
  assert!(RayGpuScene::new(&device, &tracer, &ShadowMaterials::new_opaque(4)).is_err());

  Ok(())
}
