use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::lighting::material_slice::material_slice;
use crate::lighting::srgb::srgb_encoded;

/// Calibration props as `shaders/frame/calibration.wgsl` reads them: three spheres, then the colour chart.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "Calibration")]
#[expect(clippy::use_self, reason = "an array length in a field cannot name `Self`")]
pub(crate) struct CalibrationUniform {
  /// Each prop's world centre, then a sphere's radius or half the chart's width.
  pub props: [Vec4; CalibrationUniform::PROPS],
  /// Each prop's sRGB-encoded albedo, then its gloss.
  pub surfaces: [Vec4; CalibrationUniform::PROPS],
  /// Each prop's material slice, as `material_slice` packs it.
  pub slices: Vec4,
  /// Chart's axis across, then 0.
  pub right: Vec4,
  /// Chart's axis up, then half its height.
  pub up: Vec4,
}

impl CalibrationUniform {
  /// Number of props: the spheres, then the chart.
  pub(crate) const PROPS: usize = 4;
  /// Number of spheres, which is also the chart's index.
  #[cfg(test)]
  pub(crate) const SPHERES: u32 = 3;
  /// Albedo of the grey card, middle grey.
  pub(crate) const GREY: f32 = 0.18;
  /// Albedo of the white sphere.
  pub(crate) const WHITE: f32 = 0.8;
  /// Albedo of the mirror sphere, a polished metal's reflectance at normal incidence.
  pub(crate) const MIRROR: f32 = 0.9;
  /// Radius of the spheres, in metres.
  pub(crate) const RADIUS: f32 = 0.25;
  /// Half width and half height of the chart in metres, in the reference chart's proportions.
  pub(crate) const CHART_HALF: (f32, f32) = (0.6, 0.4);
  /// Distances in metres: from the camera to the props, between the spheres' centres, and from the grey sphere to the
  /// chart's edge.
  pub(crate) const AHEAD: f32 = 3.0;
  pub(crate) const SPACING: f32 = 0.65;
  pub(crate) const CHART_CLEARANCE: f32 = 0.45;
  /// Gloss of a matte surface and of the mirror.
  pub(crate) const MATTE_GLOSS: f32 = 2.0 / 255.0;
  pub(crate) const MIRROR_GLOSS: f32 = 1.0;
  /// Engine material of a dielectric prop (`Blinn`) and of the mirror (`metal`).
  pub(crate) const DIELECTRIC_MATERIAL: f32 = 1.0;
  pub(crate) const METAL_MATERIAL: f32 = 3.0;

  /// Places the props `AHEAD` metres from `eye` along the levelled `forward`, in a row across it.
  ///
  /// The grey sphere is straight ahead, where the spot meter reads, the white and the mirror sphere to its left, and
  /// the chart to its right, facing the eye.
  pub(crate) fn new(eye: Vec3, forward: Vec3) -> Self {
    let level: Vec3 = Vec3::new(forward.x, 0.0, forward.z)
      .try_normalize()
      .unwrap_or(Vec3::NEG_Z);
    let right: Vec3 = level.cross(Vec3::Y).normalize();
    let centre: Vec3 = eye + level * Self::AHEAD;
    let sphere = |step: f32| -> Vec4 { (centre + right * (step * Self::SPACING)).extend(Self::RADIUS) };
    let chart: Vec3 = centre + right * (Self::RADIUS + Self::CHART_CLEARANCE + Self::CHART_HALF.0);
    let matte = |albedo: f32| -> Vec4 { Vec3::splat(srgb_encoded(albedo)).extend(Self::MATTE_GLOSS) };
    let mirror: f32 = srgb_encoded(Self::MIRROR);
    let dielectric: f32 = material_slice(Self::DIELECTRIC_MATERIAL);

    Self {
      props: [
        sphere(0.0),
        sphere(-1.0),
        sphere(-2.0),
        chart.extend(Self::CHART_HALF.0),
      ],
      surfaces: [
        matte(Self::GREY),
        matte(Self::WHITE),
        Vec3::splat(mirror).extend(Self::MIRROR_GLOSS),
        Vec3::ONE.extend(Self::MATTE_GLOSS),
      ],
      slices: Vec4::new(dielectric, dielectric, material_slice(Self::METAL_MATERIAL), dielectric),
      // The chart faces the eye, so its axis across runs from the eye's left to its right.
      right: right.extend(0.0),
      up: Vec3::Y.extend(Self::CHART_HALF.1),
    }
  }
}
