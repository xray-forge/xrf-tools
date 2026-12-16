use xrf_math::glam::{Vec3, Vec4};
use xrf_math::{EPS_L, Vector3d};
use xrf_renderer_contract::{CameraFrustum, RenderDirectionalLight};
use xrf_visual::{LightDescription, LightKind, LightSource};

use crate::feature::lighting::lights::asks::light_gates::LightGates;
use crate::feature::lighting::lights::asks::light_in_view::{LightFades, LightInView};
use crate::feature::lighting::lights::asks::lights_frame::LightsFrame;
use crate::feature::lighting::lights::lights_feature::LightsFeature;
use crate::lighting::lamp::light_basis::LightBasis;
use crate::scene::level::lights::level_lights::LevelLights;
use crate::scene::level::lights::light_key::LightKey;

/// Metres from the eye to a shadowed light's reach within which, out of view, its faces are kept ready for a turn, and
/// how many such lights are.
const WARM_REACH: f32 = 3.0;
const WARM_MOST: usize = 8;

/// Metres from the eye a directional light is lit from, its rays as good as parallel over what a view shows of so near,
/// and how far it is binned over.
const DIRECTIONAL_DISTANCE: f32 = 1_000.0;
const DIRECTIONAL_REACH: f32 = 100_000.0;

/// What a view asks of its scene's local lights this frame, picked by its camera (`pick`): the lights it sees, nearest
/// first, as many as its records hold, and the shadowed ones out of view kept ready near the eye, with the frame it
/// lights them and has their faces drawn by. The scene settles every view's asks for faces at once
/// (`LevelLightShadows::settle`); the view then writes its lights from its own (`LightsFeature::write_lights`).
pub(crate) struct LightAsks {
  pub frame: LightsFrame,
  /// Where the camera looks, which a spot facing it asks bigger faces by.
  pub forward: Vec3,
  /// The lights it sees, nearest first, as many as its records hold.
  pub in_view: Vec<LightInView>,
  /// The shadowed lights out of view the eye stands near, nearest first, their faces kept ready for a turn.
  pub ready: Vec<LightInView>,
  /// The lights it sees past those its records hold.
  pub excess: u32,
  /// The lights it is lit by from afar (`LightKey::Directional`), each as a point standing far from its eye.
  pub directional: Vec<LightDescription>,
}

impl LightAsks {
  /// Picks of a scene's `lights` those a view sees this frame by its camera and settings, nearest first, as many as its
  /// records hold, and the shadowed ones out of view the eye stands near, kept ready, each as far as `gates` lets it
  /// show.
  pub(crate) fn pick(lights: &LevelLights, frame: LightsFrame, gates: LightGates<'_>) -> Self {
    let (mut in_view, mut ready): (Vec<LightInView>, Vec<LightInView>) = if frame.settings.is_enabled {
      let mut in_view: Vec<LightInView> = Self::collect_in_view(lights, &frame, gates);

      in_view.sort_by(|a, b| a.distance.total_cmp(&b.distance));
      in_view.into_iter().partition(|it| it.is_seen)
    } else {
      (Vec::new(), Vec::new())
    };
    let excess: u32 = in_view.len().saturating_sub(LightsFeature::MAX_LIGHTS) as u32;

    in_view.truncate(LightsFeature::MAX_LIGHTS);
    ready.truncate(WARM_MOST);

    Self {
      frame,
      forward: -frame.camera.view.inverse().z_axis.truncate(),
      in_view,
      ready,
      excess,
      directional: Vec::new(),
    }
  }

  /// The same, lit from afar by `lights` too, ahead of every other: none while the view draws no lights.
  pub(crate) fn with_directional(mut self, lights: &[RenderDirectionalLight]) -> Self {
    if !self.frame.settings.is_enabled || lights.is_empty() {
      return self;
    }

    let eye: Vec3 = self.frame.camera.position;

    self.directional = lights.iter().map(|light| Self::stand_directional(light, eye)).collect();

    let directional = self.directional.iter().enumerate().map(|(index, light)| {
      let basis: LightBasis = LightBasis::of(light);

      LightInView {
        distance: 0.0,
        is_seen: true,
        key: LightKey::Directional(index),
        bound: basis.get_bound(light),
        basis,
        fades: LightFades::WHOLE,
        share: 1.0,
      }
    });

    self.in_view.splice(0..0, directional);
    self.excess += self.in_view.len().saturating_sub(LightsFeature::MAX_LIGHTS) as u32;
    self.in_view.truncate(LightsFeature::MAX_LIGHTS);

    self
  }

  /// A directional light as the point of the same colour it is lit as, standing against its direction from `eye`.
  fn stand_directional(light: &RenderDirectionalLight, eye: Vec3) -> LightDescription {
    let position: Vec3 = eye - light.direction * DIRECTIONAL_DISTANCE;

    LightDescription {
      kind: LightKind::Point,
      position: Vector3d::new(position.x, position.y, position.z),
      direction: Vector3d::new(0.0, -1.0, 0.0),
      right: Vector3d::new(1.0, 0.0, 0.0),
      color: light.color.to_array(),
      range: DIRECTIONAL_REACH,
      range_jitter: 0.0,
      cone: 0.0,
      near: 0.0,
      projector: None,
      animator: None,
      animator_scale: 1.0,
      is_shadowed: false,
      source: LightSource::Lamp,
      volumetric: None,
    }
  }

  /// The lights a view sees this frame, by its camera and settings: in its frustum, or, out of it, a shadowed one the
  /// eye stands near, its faces kept ready for a turn; each with its fades by the cull's levels of detail and its
  /// campfire's share; none a campfire or a torrid zone has put out, nor a detector-hidden artefact's unless `gates`
  /// lights them.
  fn collect_in_view(lights: &LevelLights, frame: &LightsFrame, gates: LightGates<'_>) -> Vec<LightInView> {
    let LightsFrame {
      camera, settings, lod, ..
    } = *frame;
    let is_shadowing: bool = frame.is_shadowing();
    let frustum: CameraFrustum = camera.get_frustum();
    let eye: Vec3 = camera.position;

    lights
      .list()
      .filter(|(_, light)| settings.is_level_lights || light.source != LightSource::Level)
      .filter(|(_, light)| gates.is_detector_hidden_lit || !light.source.is_detector_hidden())
      // A torrid zone's idle light: out while its zone runs slow (`o_switch_2_slow`), as the world switched it.
      .filter(|(_, light)| {
        light
          .source
          .get_slow_mode_zone()
          .is_none_or(|id| !gates.slow_zones.contains(&id))
      })
      .filter_map(|(key, light)| {
        // A campfire's idle light: out while it is, faded over a turn (`UpdateWorkload`).
        let share: f32 = light
          .source
          .get_campfire()
          .map_or(1.0, |id| gates.campfire_shares.get(&id).copied().unwrap_or(1.0));

        if share <= 0.0 {
          return None;
        }

        let basis: LightBasis = LightBasis::of(light);
        let bound: Vec4 = basis.get_bound(light);
        let is_visible: bool = frustum.reaches(bound);

        let distance: f32 = (eye.distance(bound.truncate()) - bound.w).max(0.0);

        // Out of view, only a shadowed light the eye stands near is kept, its faces ready for a turn.
        if !is_visible && !(is_shadowing && light.is_shadowed && distance <= WARM_REACH) {
          return None;
        }

        let fades: LightFades = if is_shadowing && light.is_shadowed {
          LightFades::of(light, &basis, eye, lod)
        } else {
          LightFades::WHOLE
        };

        // `light::get_LOD`: a shadowed light is drawn at all only past `EPS_L`.
        (fades.shown > EPS_L).then_some(LightInView {
          distance,
          is_seen: is_visible,
          key,
          basis,
          bound,
          fades,
          share,
        })
      })
      .collect()
  }
}
