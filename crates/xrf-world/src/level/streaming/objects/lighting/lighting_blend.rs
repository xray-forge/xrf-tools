use std::time::Duration;

use xrf_renderer_contract::{RenderSceneUpdate, StaticObjectHemisphere, StaticObjectLighting};

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::wanted_objects::WantedObjects;

/// Drawn lighting on its way to the latest estimates: a first estimate is drawn whole, a later one blended toward.
#[derive(Default)]
pub(crate) struct LightingBlend {
  /// Objects whose drawn lighting differs from their latest estimate, each once.
  blending: Vec<WorldObjectKey>,
}

impl LightingBlend {
  /// The share of the way to its latest estimate an object's drawn lighting moves a second; xray16:
  /// `ps_r2_lt_smooth`.
  const SMOOTHING: f32 = 1.0;

  /// How near every term of the drawn lighting comes to the estimate before it lands on it: half a step of the byte a
  /// face is packed into, and of an 8-bit display, so nothing seen changes.
  const EPSILON: f32 = 0.5 / 255.0;

  pub(crate) fn clear(&mut self) {
    self.blending.clear();
  }

  /// Settles the lighting of each object whose estimate returned while it is still `wanted`, and returns whether any
  /// was its first, which lets the object stand.
  pub(crate) fn take(&mut self, wanted: &mut WantedObjects, estimates: Vec<ObjectEstimate>) -> bool {
    let mut is_any_first: bool = false;

    for ObjectEstimate {
      key,
      transform,
      estimate,
    } in estimates
    {
      let Some(object) = wanted.find_mut(key) else {
        continue;
      };
      let lighting: Option<StaticObjectHemisphere> = estimate.map(|estimate| StaticObjectHemisphere {
        cube: estimate.cube.to_renderer_space().faces,
        sky: estimate.sky,
      });

      match object.lighting {
        // A movable object takes the estimate wherever it stands by now: it would never settle while it moves.
        ObjectLighting::Estimating if object.place.transform == transform || object.place.mobility.is_moving() => {
          object.place.lighting = lighting;
          object.estimate = lighting;
          object.lighting = ObjectLighting::Settled;
          is_any_first = true;
        }
        ObjectLighting::Updating => {
          let is_blending: bool = object.place.lighting != object.estimate;

          object.estimate = lighting;
          object.lighting = ObjectLighting::Settled;

          if !is_blending && object.place.lighting != lighting {
            self.blending.push(key);
          }
        }
        _ => {}
      }
    }

    is_any_first
  }

  /// Moves each blending object's drawn lighting toward its latest estimate by `step` of X-Ray's smoothing, posting
  /// those standing in one batch; lighting either side of which is unknown is drawn whole.
  pub(crate) fn advance(&mut self, updates: &mut Vec<RenderSceneUpdate>, wanted: &mut WantedObjects, step: Duration) {
    if self.blending.is_empty() {
      return;
    }

    // xray16: `CROS_impl::update_smooth`.
    let share: f32 = (step.as_secs_f32() * Self::SMOOTHING).clamp(0.0, 1.0);
    let mut lit: Vec<StaticObjectLighting> = Vec::with_capacity(self.blending.len());

    self.blending.retain(|key| {
      let Some(object) = wanted.find_mut(*key) else {
        return false;
      };
      let blended: Option<StaticObjectHemisphere> = match (object.place.lighting, object.estimate) {
        (Some(drawn), Some(estimate)) => Some(Self::blend(drawn, estimate, share)),
        (_, estimate) => estimate,
      };

      if blended != object.place.lighting {
        object.place.lighting = blended;

        if let Some(handle) = object.standing {
          lit.push(StaticObjectLighting {
            handle,
            lighting: blended,
          });
        }
      }

      blended != object.estimate
    });

    if !lit.is_empty() {
      updates.push(RenderSceneUpdate::UpdateLighting(lit));
    }
  }

  /// Moves `drawn` lighting `share` of the way to `estimate`, landing on it once every term is within `EPSILON`.
  fn blend(drawn: StaticObjectHemisphere, estimate: StaticObjectHemisphere, share: f32) -> StaticObjectHemisphere {
    let blended: StaticObjectHemisphere = StaticObjectHemisphere {
      cube: std::array::from_fn(|face| drawn.cube[face] + (estimate.cube[face] - drawn.cube[face]) * share),
      sky: drawn.sky + (estimate.sky - drawn.sky) * share,
    };
    let is_near: bool = (blended.sky - estimate.sky).abs() < Self::EPSILON
      && blended
        .cube
        .iter()
        .zip(&estimate.cube)
        .all(|(face, estimate)| (face - estimate).abs() < Self::EPSILON);

    if is_near { estimate } else { blended }
  }
}
