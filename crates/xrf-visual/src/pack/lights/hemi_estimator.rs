use std::sync::Arc;

use xray_level::LevelLight;
use xrf_geometry::{BvhTracer, Ray, Tracer};
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::data::lights::hemi_cube::HemiCube;
use crate::data::lights::hemi_estimate::HemiEstimate;

/// Number of directions the sky is sampled along, `lt_hemisamples`.
const SKY_SAMPLES: usize = 26;

/// Sampled directions, `hdir` (`Layers/xrRender/LightTrack.cpp`).
const SKY_DIRECTIONS: [[f32; 3]; SKY_SAMPLES] = [
  [-0.26287, 0.52573, 0.80902],
  [0.27639, 0.44721, 0.85065],
  [-0.95106, 0.00000, 0.30902],
  [-0.95106, 0.00000, -0.30902],
  [0.58779, 0.00000, -0.80902],
  [0.58779, 0.00000, 0.80902],
  [-0.00000, 0.00000, 1.00000],
  [0.52573, 0.85065, 0.00000],
  [-0.26287, 0.52573, -0.80902],
  [-0.42533, 0.85065, 0.30902],
  [0.95106, 0.00000, 0.30902],
  [0.95106, 0.00000, -0.30902],
  [0.00000, 1.00000, 0.00000],
  [-0.58779, 0.00000, 0.80902],
  [-0.72361, 0.44721, 0.52573],
  [-0.72361, 0.44721, -0.52573],
  [-0.58779, 0.00000, -0.80902],
  [0.16246, 0.85065, -0.50000],
  [0.89443, 0.44721, 0.00000],
  [-0.85065, 0.52573, -0.00000],
  [0.16246, 0.85065, 0.50000],
  [0.68819, 0.52573, -0.50000],
  [0.27639, 0.44721, -0.85065],
  [0.00000, 0.00000, -1.00000],
  [-0.42533, 0.85065, -0.30902],
  [0.68819, 0.52573, 0.50000],
];

/// Length of a sky ray in metres; one that hits nothing counts as open (`calc_sky_hemi_value`).
const SKY_RANGE: f32 = 50.0;

/// Weight of the lights, `ps_r2_dhemi_light_scale`.
const LIGHT_SCALE: f32 = 0.2;

/// Share of a light that goes to the opposite face, `ps_r2_dhemi_light_flow`.
const LIGHT_FLOW: f32 = 0.1;

/// Lowest value of a face, `minHemiValue`.
const MIN_FACE: f32 = 1.0 / 255.0;

/// Height of the sample point over the sphere's centre, as a share of its radius (`CROS_impl::update`).
const SAMPLE_LIFT: f32 = 0.3;

/// Share of a visible light once its visibility energy reaches one, `energy / 2` (`prepare_lights`).
const SEEN_LIGHT_SHARE: f32 = 0.5;

/// Estimates the hemisphere lighting of a dynamic object standing still, as `CROS_impl` settles on it.
///
/// It combines the open share of the sampled sky with the level's compiled point lights (`build.lights`,
/// `CLight_DB::LoadHemi`) that reach the object unoccluded.
pub struct HemiEstimator {
  tracer: Arc<BvhTracer>,
  lights: Vec<LevelLight>,
  /// Sampled directions, normalised.
  sky: [[f32; 3]; SKY_SAMPLES],
}

impl HemiEstimator {
  /// Value one open sample adds to the faces it points toward, and the sky share with every sample open,
  /// `ps_r2_dhemi_sky_scale`.
  pub const OPEN_SKY: f32 = 0.08;

  /// Creates an estimator over the collision geometry, keeping only the point lights of `lights`.
  pub fn new(tracer: Arc<BvhTracer>, lights: &[LevelLight]) -> Self {
    Self {
      lights: lights.iter().filter(|light| light.is_point()).cloned().collect(),
      sky: SKY_DIRECTIONS.map(|direction| Vector3d::from(direction).normalize_or_zero().to_array()),
      tracer,
    }
  }

  /// Returns the number of point lights.
  pub fn get_light_count(&self) -> usize {
    self.lights.len()
  }

  /// Estimates the lighting of an object from the bounding sphere of its placed visual, in engine space.
  pub fn estimate(&self, centre: &Vector3d<f32>, radius: f32) -> HemiEstimate {
    let origin: Vector3d<f32> = Vector3d::new(centre.x, centre.y + SAMPLE_LIFT * radius, centre.z);
    let HemiEstimate { mut cube, sky } = self.estimate_sky(&origin);
    let (lit, light): (HemiCube, f32) = self.light(&origin, radius);

    for face in 0..HemiCube::FACES {
      cube.faces[face] += lit.faces[face] * (1.0 - LIGHT_FLOW) + LIGHT_FLOW * lit.faces[HemiCube::opposite(face)];
      cube.faces[face] = cube.faces[face].max(MIN_FACE);
    }

    HemiEstimate {
      cube,
      // `hemi_light` is added to the share of `calc_sky_hemi_value`.
      sky: (sky + light).max(MIN_FACE),
    }
  }

  /// Estimates the open sky at `position`, in engine space, without the lights and the lowest value.
  ///
  /// The result shows how sheltered a place is, however brightly it is lit.
  pub fn estimate_sky(&self, position: &Vector3d<f32>) -> HemiEstimate {
    let mut cube: HemiCube = HemiCube::default();
    let mut open: u32 = 0;

    for direction in &self.sky {
      if !self
        .tracer
        .is_blocked(&Ray::new(Vec3::from(position), Vec3::from(*direction), SKY_RANGE))
      {
        cube.accumulate(direction, Self::OPEN_SKY);
        open += 1;
      }
    }

    HemiEstimate {
      cube,
      sky: open as f32 / SKY_SAMPLES as f32 * Self::OPEN_SKY,
    }
  }

  /// Returns the light reaching a point by face (`CROS_impl::update`, R2) and in total (`hemi_light`).
  fn light(&self, position: &Vector3d<f32>, radius: f32) -> (HemiCube, f32) {
    let mut cube: HemiCube = HemiCube::default();
    let mut total: f32 = 0.0;

    for light in &self.lights {
      let toward: Vector3d<f32> = position - &light.position;
      let distance: f32 = toward.length();

      if distance >= radius + light.range || distance <= f32::EPSILON {
        continue;
      }

      // Traced from the light to the point, as `prepare_lights` does.
      let along: Vector3d<f32> = &toward / distance;

      if self
        .tracer
        .is_blocked(&Ray::new(Vec3::from(&light.position), Vec3::from(&along), distance))
      {
        continue;
      }

      let attenuation: f32 = (1.0
        / (light.attenuation_constant
          + light.attenuation_linear * distance
          + light.attenuation_quadratic * distance * distance)
        - distance * light.falloff)
        .max(0.0);

      // A light stored with no attenuation would add an infinite value.
      if !attenuation.is_finite() {
        continue;
      }

      let brightness: f32 = (light.diffuse.x + light.diffuse.y + light.diffuse.z) / 3.0 * SEEN_LIGHT_SHARE;

      cube.accumulate(&(-&along).to_array(), brightness * attenuation * LIGHT_SCALE);
      total += brightness * attenuation * LIGHT_SCALE;
    }

    (cube, total)
  }
}
