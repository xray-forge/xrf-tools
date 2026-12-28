use xray_level::LevelLightRole;
use xrf_geometry::{Ray, TraceHit, Tracer};
use xrf_job::parallel::prelude::*;
use xrf_math::glam::Vec3;

use crate::light::point::light_color::LightColor;
use crate::light::point::light_occluders::LightOccluders;
use crate::light::point::light_point_variant::LightPointVariant;
use crate::light::point::light_ray::LightRay;
use crate::light::point::light_sample_point::LightSamplePoint;
use crate::light::point::light_term::LightTerm;
use crate::light::source::light_source::LightSource;
use crate::light::source::light_sources::LightSources;
use crate::ray::ray_rules::RayRules;
use crate::ray::ray_transmission::RayTransmission;

/// The SDK's `LightPoint`: light a point with a normal gathers, each light scaled by what its shadow ray lets through.
///
/// Static lights give their colour by the cosine. The sun and the sky give an amount, by the cosine only for a
/// positioned light. A positioned light fades with its attenuation and ends at its range, and a light behind the point
/// gives nothing and traces no ray.
///
/// xrLC's `-att` option (linear attenuation) and `LT_SECONDARY` lights, which only its radiosity pass makes, are not
/// supported.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct LightPoint {
  pub(crate) variant: LightPointVariant,
}

impl LightPoint {
  /// xrLC's `LightPoint`, for vertices, lightmap texels and implicit maps.
  pub(crate) const LEVEL: Self = Self {
    variant: LightPointVariant::Level,
  };

  /// xrDO_Light's `LightPoint`, for detail slots.
  pub(crate) const DETAILS: Self = Self {
    variant: LightPointVariant::Details,
  };

  /// Distance in metres a shadow ray's origin is lifted along the point's normal.
  pub(crate) const POINT_LIFT: f32 = 0.01;

  /// Further distance in metres a directional sky light's shadow ray starts along its direction.
  pub(crate) const HEMI_LIFT: f32 = 0.001;

  /// Range of a directional light's shadow ray in metres.
  pub(crate) const DIRECTIONAL_RANGE: f32 = 1000.0;

  /// Points [`Self::light_all`] lights in order with one memory of blocking faces.
  const REMEMBERED_RUN: usize = 1024;

  /// Lights `points` in parallel as [`Self::evaluate_remembering`] does, in runs of [`Self::REMEMBERED_RUN`] points.
  pub(crate) fn light_all(
    &self,
    points: &[LightSamplePoint],
    lights: &LightSources,
    roles: &[LevelLightRole],
    tracer: &(impl Tracer + Sync),
    opacity: impl Fn(&TraceHit) -> f32 + Sync,
  ) -> Vec<LightColor> {
    points
      .par_chunks(Self::REMEMBERED_RUN)
      .flat_map_iter(|run| {
        let mut occluders: LightOccluders = LightOccluders::new(lights);

        run
          .iter()
          .map(|point| self.evaluate_remembering(point, lights, roles, tracer, &opacity, &mut occluders))
          .collect::<Vec<LightColor>>()
      })
      .collect()
  }

  /// Returns the shadow ray from `point` toward `light`, or `None` when the light gives the point nothing.
  pub(crate) fn get_ray(
    &self,
    role: LevelLightRole,
    light: &LightSource,
    point: &LightSamplePoint,
  ) -> Option<LightRay> {
    if light.is_directional {
      let toward: Vec3 = -light.direction;
      let cosine: f32 = toward.dot(point.normal);

      if cosine <= 0.0 {
        return None;
      }

      let (origin, factor): (Vec3, f32) = match role {
        LevelLightRole::Rgb => (point.lifted, cosine * light.energy),
        LevelLightRole::Sun => (point.lifted, light.energy),
        // Only the sky's rays are lifted; the other origins keep their exact floats.
        LevelLightRole::Hemi => (point.lifted + toward * Self::HEMI_LIFT, light.energy),
      };

      return Some(LightRay {
        ray: Ray::new(origin, toward, Self::DIRECTIONAL_RANGE),
        term: LightTerm {
          factor,
          ..LightTerm::NOTHING
        },
      });
    }

    let distance_squared: f32 = point.point.distance_squared(light.position);

    if distance_squared > light.range_squared {
      return None;
    }

    let toward: Vec3 = Self::normalize_safe(light.position - point.point);
    let cosine: f32 = toward.dot(point.normal);

    if cosine <= 0.0 {
      return None;
    }

    let distance: f32 = distance_squared.sqrt();
    let [constant, linear, quadratic] = light.attenuation;
    let attenuation: f32 = constant + linear * distance + quadratic * distance_squared;
    let (scale, divisor): (f32, f32) = match (self.variant, role) {
      (LightPointVariant::Level, LevelLightRole::Rgb) => (1.0 / attenuation - distance * light.falloff, 1.0),
      _ => (1.0, attenuation),
    };

    Some(LightRay {
      ray: Ray::new(point.lifted, toward, distance),
      term: LightTerm {
        factor: cosine * light.energy,
        scale,
        divisor,
        ray: LightTerm::NO_RAY,
      },
    })
  }

  /// Returns the light `point` gathers from the `roles` of `lights`, in that order, with `opacity` giving each hit's
  /// opacity.
  ///
  /// Each ray is first tested against the face that last blocked its light (`rayTrace`'s cached polygon). A block there
  /// saves the query and gives the same light.
  pub(crate) fn evaluate_remembering(
    &self,
    point: &LightSamplePoint,
    lights: &LightSources,
    roles: &[LevelLightRole],
    tracer: &impl Tracer,
    opacity: impl Fn(&TraceHit) -> f32,
    occluders: &mut LightOccluders,
  ) -> LightColor {
    let mut color: LightColor = LightColor::default();
    let rules: RayRules = self.variant.get_rules();

    for role in roles {
      for (number, light) in lights.get(*role).iter().enumerate() {
        let Some(LightRay { ray, term }) = self.get_ray(*role, light, point) else {
          continue;
        };
        let is_stopped: bool = occluders.get(*role, number).is_some_and(|face| {
          tracer
            .get_triangle(face)
            .cross(&ray, rules.facing)
            .is_some_and(|crossing| {
              opacity(&TraceHit {
                face,
                distance: crossing.distance,
                u: crossing.u,
                v: crossing.v,
              }) >= 1.0
            })
        });

        if is_stopped {
          continue;
        }

        let RayTransmission {
          transmittance,
          occluder,
        } = rules.trace(tracer, &ray, &opacity);

        if let Some(face) = occluder {
          occluders.set(*role, number, face);
        }

        let amount: f32 = LightTerm { ray: 0, ..term }.get_amount(&[transmittance]);

        match role {
          LevelLightRole::Rgb => color.rgb += light.diffuse * amount,
          LevelLightRole::Hemi => color.hemi += amount,
          LevelLightRole::Sun => color.sun += amount,
        }
      }
    }

    color
  }

  /// Normalises `vector`, leaving one that is too short unchanged (`Fvector::normalize_safe`).
  fn normalize_safe(vector: Vec3) -> Vec3 {
    let length_squared: f32 = vector.length_squared();

    if length_squared > f32::MIN_POSITIVE {
      vector * (1.0 / length_squared).sqrt()
    } else {
      vector
    }
  }
}
