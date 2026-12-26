use xrf_math::glam::{Mat4, Vec3, Vec4};
use xrf_renderer_contract::{CameraView, RenderColorSpace, RenderRect, RenderTonemapMode, RenderViewOptions};

use crate::pass::view::camera_uniform::CameraUniform;
use crate::tests::shader::gpu_probe::run_camera_gpu_probe;

const OPACITIES: [f32; 5] = [0.0, 0.1, 0.5, 0.9, 1.0];

/// Returns a camera for each way a scene holds linear light: under linear lighting, and under the engine's with the
/// tonemap left to the output.
fn list_cameras() -> [CameraUniform; 2] {
  [
    (RenderColorSpace::Linear, RenderTonemapMode::default()),
    (RenderColorSpace::Gamma, RenderTonemapMode::Output),
  ]
  .map(|(color_space, tonemap)| {
    let mut options: RenderViewOptions = RenderViewOptions::default();

    options.features.color_space = color_space;
    options.features.tonemap = tonemap;
    options.mode.is_lit = true;
    options.mode.is_wireframe = false;
    assert!(options.is_scene_linear());

    let view: CameraView = CameraView::new(Vec3::ZERO, Mat4::IDENTITY, 60.0, 1.0, 0.5, 100.0);

    CameraUniform::new(&view, RenderRect::default(), Vec4::ZERO)
      .with_physical_light(&options)
      .with_linear_scene(options.is_scene_linear())
  })
}

/// Checks that `blend`, over a scene showing `under`, shows what `expected` makes of `under`, the surface's colour and
/// its opacity.
fn check_shown(blend: &str, expected: impl Fn(Vec3, Vec3, f32) -> Vec3) {
  // Dark land, a mid wall, a warm lamp's floor, the surfaces' own colours, and white.
  let colours: [Vec3; 6] = [
    Vec3::ZERO,
    Vec3::splat(0.04),
    Vec3::new(0.35, 0.3, 0.25),
    Vec3::new(0.9, 0.5, 0.05),
    Vec3::splat(0.501),
    Vec3::ONE,
  ];
  let cases: Vec<(Vec4, Vec4)> = colours
    .iter()
    .flat_map(|under| colours.iter().map(move |surface| (under, surface)))
    .flat_map(|(under, surface)| OPACITIES.map(|opacity| (under.extend(0.0), surface.extend(opacity))))
    .collect();
  let body: String = format!("let behind: vec3<f32> = scene_from_shown(first.rgb); answer = scene_shown({blend});");

  for camera in list_cameras() {
    let Some(answers) = run_camera_gpu_probe("common/scene_light", &camera, &body, &cases) else {
      return;
    };

    for ((under, surface), shown) in cases.iter().zip(answers) {
      let wanted: Vec3 = expected(under.truncate(), surface.truncate(), surface.w);

      assert!(
        shown.abs_diff_eq(wanted, 4e-3),
        "{surface} over {under} shows {shown}, not {wanted}"
      );
    }
  }
}

#[test]
fn lays_a_surface_as_its_opacity_does_in_display_values() {
  check_shown(
    "mix(behind, scene_from_shown(second.rgb), scene_opacity(behind, second.rgb, second.w))",
    |under, laid, opacity| under.lerp(laid, opacity),
  );
}

#[test]
fn adds_a_surface_in_display_values_up_to_white() {
  check_shown(
    "behind + scene_added(behind, second.rgb * second.w)",
    |under, added, opacity| (under + added * opacity).min(Vec3::ONE),
  );
}

#[test]
fn multiplies_what_is_behind_in_display_values_up_to_white() {
  check_shown(
    "behind * scene_multiplied(behind, second.rgb * 2.0)",
    |under, factor, _| (under * factor * 2.0).min(Vec3::ONE),
  );
}
