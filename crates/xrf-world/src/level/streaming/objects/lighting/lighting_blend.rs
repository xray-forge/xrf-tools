use std::time::Duration;

use xrf_renderer_contract::{RenderSceneUpdate, StaticObjectLighting, StaticObjectSkyVisibility};

use crate::host::object::world_object_key::WorldObjectKey;
use crate::level::streaming::objects::lighting::object_estimate::ObjectEstimate;
use crate::level::streaming::objects::lighting::object_lighting::ObjectLighting;
use crate::level::streaming::objects::wanted_objects::WantedObjects;

/// Drawn lighting of objects blending to their latest estimate; a first estimate is applied whole.
#[derive(Default)]
pub(crate) struct LightingBlend {
  /// Objects whose drawn lighting differs from their latest estimate, without duplicates.
  blending: Vec<WorldObjectKey>,
}

impl LightingBlend {
  /// Share of the way to the latest estimate that drawn lighting moves per second, `ps_r2_lt_smooth`.
  const SMOOTHING: f32 = 1.0;

  /// Largest difference per term at which drawn lighting snaps to the estimate: half a step of an 8-bit value, as
  /// packed and displayed, so the snap is invisible.
  const EPSILON: f32 = 0.5 / 255.0;

  pub(crate) fn clear(&mut self) {
    self.blending.clear();
  }

  /// Settles the lighting of each `wanted` object whose own request was answered, and returns whether any was its
  /// first, which allows the object to be placed.
  pub(crate) fn take(&mut self, wanted: &mut WantedObjects, estimates: Vec<ObjectEstimate>) -> bool {
    let mut is_any_first: bool = false;

    for ObjectEstimate {
      request,
      key,
      hemisphere,
    } in estimates
    {
      let Some(object) = wanted.find_mut(key) else {
        continue;
      };

      match object.lighting {
        ObjectLighting::Estimating(number) if number == request => {
          object.place.lighting = hemisphere;
          object.estimate = hemisphere;
          object.lighting = ObjectLighting::Settled;
          is_any_first = true;
        }
        ObjectLighting::Updating(number) if number == request => {
          let is_blending: bool = object.place.lighting != object.estimate;

          object.estimate = hemisphere;
          object.lighting = ObjectLighting::Settled;

          if !is_blending && object.place.lighting != hemisphere {
            self.blending.push(key);
          }
        }
        _ => {}
      }
    }

    is_any_first
  }

  /// Blends drawn lighting towards the latest estimates by `step`, posting the placed objects in one batch.
  ///
  /// Lighting unknown before or after is applied whole.
  pub(crate) fn advance(&mut self, updates: &mut Vec<RenderSceneUpdate>, wanted: &mut WantedObjects, step: Duration) {
    if self.blending.is_empty() {
      return;
    }

    // Same as `CROS_impl::update_smooth`.
    let share: f32 = (step.as_secs_f32() * Self::SMOOTHING).clamp(0.0, 1.0);
    let mut lit: Vec<StaticObjectLighting> = Vec::with_capacity(self.blending.len());

    self.blending.retain(|key| {
      let Some(object) = wanted.find_mut(*key) else {
        return false;
      };
      let blended: Option<StaticObjectSkyVisibility> = match (object.place.lighting, object.estimate) {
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

  /// Moves `drawn` lighting `share` of the way to `estimate`, and snaps to it once every term is within `EPSILON`.
  fn blend(
    drawn: StaticObjectSkyVisibility,
    estimate: StaticObjectSkyVisibility,
    share: f32,
  ) -> StaticObjectSkyVisibility {
    let blended: StaticObjectSkyVisibility = StaticObjectSkyVisibility {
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
