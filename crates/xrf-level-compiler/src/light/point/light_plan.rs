use xrf_geometry::Ray;
use xrf_level::LevelLightRole;
use xrf_math::glam::Vec3;

use crate::light::point::light_point::LightPoint;
use crate::light::point::light_ray::LightRay;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::point::light_term::LightTerm;
use crate::light::source::light_roles::LightRoles;
use crate::light::source::light_source::LightSource;
use crate::light::source::light_sources::LightSources;
use crate::ray::ray_group::RayGroup;

/// [`LightPoint`] split in two for a few points: their shadow rays described, then what each lets through turned into
/// each light's amount as `LightPoint` turns it. Planned and finished on the CPU, its rays traced by either backend,
/// so a lighter whose rays are few lights alike on both to the last bit.
///
/// Rays are numbered in group order: a light's rays together, one for each point it gives anything, in point order.
#[derive(Clone, Debug)]
pub struct LightPlan {
  pub(crate) light_point: LightPoint,
  /// Each role's lights the points take, by index among the lights of that role.
  pub(crate) selected: LightRoles<Vec<u32>>,
  /// The number of each role's selected light's first ray.
  firsts: LightRoles<Vec<u32>>,
  pub(crate) points: Vec<LightSamplePoint>,
  pub(crate) groups: Vec<RayGroup>,
  /// How many rays the groups make.
  pub(crate) ray_count: usize,
}

impl LightPlan {
  /// The most points a plan holds, a packet's facing bits.
  const MOST_POINTS: usize = RayGroup::FACING_WORDS * 32;

  /// The plan lighting `points`, at most [`Self::MOST_POINTS`], by `light_point` from the `selected` of `lights`, each
  /// role's in [`LevelLightRole::ALL`]'s order: a light at a time, a directional light's rays as a packet, each ray
  /// toward a light at a position on its own, made here as `LightPoint` makes it.
  pub(crate) fn new(
    light_point: LightPoint,
    points: Vec<LightSamplePoint>,
    lights: &LightSources,
    selected: LightRoles<Vec<u32>>,
  ) -> Self {
    debug_assert!(
      points.len() <= Self::MOST_POINTS,
      "a plan's points fit a packet's facing bits"
    );

    let mut plan: Self = Self {
      light_point,
      selected,
      firsts: LightRoles::default(),
      points,
      groups: Vec::new(),
      ray_count: 0,
    };

    for (role, lights) in lights.iter() {
      for index in 0..plan.selected.get(role).len() {
        let light: &LightSource = &lights[plan.selected.get(role)[index] as usize];

        plan.add_light(role, light);
      }
    }

    plan
  }

  /// What each selected light gives each point, by what the plan's rays let through, `transmittances` by their
  /// numbers: each role's in turn, a light's amounts for every point in turn, `LightPoint`'s terms made again.
  pub(crate) fn get_amounts(&self, lights: &LightSources, transmittances: &[f32]) -> LightRoles<Vec<f32>> {
    LightRoles::from_fn(|role| {
      let selected: &[u32] = self.selected.get(role);
      let mut amounts: Vec<f32> = Vec::with_capacity(selected.len() * self.points.len());

      for (source, first) in selected.iter().zip(self.firsts.get(role)) {
        let light: &LightSource = &lights.get(role)[*source as usize];
        let mut ray: u32 = *first;

        for point in &self.points {
          amounts.push(match self.light_point.get_ray(role, light, point) {
            Some(LightRay { term, .. }) => {
              let amount: f32 = LightTerm { ray, ..term }.get_amount(transmittances);

              ray += 1;

              amount
            }
            None => 0.0,
          });
        }
      }

      amounts
    })
  }

  /// `group`'s rays as the CPU makes them, from the plan's points, in their points' order.
  pub(crate) fn make_rays(&self, group: &RayGroup) -> Vec<Ray> {
    match group {
      RayGroup::Directional {
        toward,
        lift,
        range,
        facing,
        ..
      } => self
        .points
        .iter()
        .enumerate()
        .filter(|(index, _)| RayGroup::is_facing(facing, *index))
        .map(|(_, point)| {
          // No lift leaves the origin's own floats.
          let start: Vec3 = if *lift == 0.0 {
            point.lifted
          } else {
            point.lifted + *toward * *lift
          };

          Ray::new(start, *toward, *range)
        })
        .collect(),
      RayGroup::Single { ray, .. } => vec![*ray],
    }
  }

  /// The rays `light` of `role` asks, one for each point it gives anything ([`LightPoint::get_ray`]): a directional
  /// light's sharing its direction, as one packet; a light at a position's each on its own.
  fn add_light(&mut self, role: LevelLightRole, light: &LightSource) {
    let first: usize = self.ray_count;
    let mut facing: [u32; RayGroup::FACING_WORDS] = [0; RayGroup::FACING_WORDS];

    self.firsts.get_mut(role).push(first as u32);

    for (index, point) in self.points.iter().enumerate() {
      let Some(LightRay { ray, .. }) = self.light_point.get_ray(role, light, point) else {
        continue;
      };

      if light.is_directional {
        facing[index / 32] |= 1 << (index % 32);
      } else {
        self.groups.push(RayGroup::Single {
          ray,
          index: self.ray_count as u32,
        });
      }

      self.ray_count += 1;
    }

    if light.is_directional && self.ray_count > first {
      self.groups.push(RayGroup::Directional {
        toward: -light.direction,
        lift: match role {
          LevelLightRole::Hemi => LightPoint::HEMI_LIFT,
          LevelLightRole::Rgb | LevelLightRole::Sun => 0.0,
        },
        range: LightPoint::DIRECTIONAL_RANGE,
        facing,
        first: first as u32,
      });
    }
  }
}

#[cfg(feature = "gpu")]
impl crate::ray::gpu::ray_gpu_plan::RayGpuPlan for LightPlan {
  fn get_origins(&self) -> impl Iterator<Item = Vec3> {
    self.points.iter().map(|point| point.lifted)
  }

  fn get_groups(&self) -> &[RayGroup] {
    &self.groups
  }

  fn get_ray_count(&self) -> usize {
    self.ray_count
  }
}
