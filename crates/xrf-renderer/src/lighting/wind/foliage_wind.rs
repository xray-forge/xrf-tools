use std::f32::consts::FRAC_PI_2;

use xrf_math::glam::{DVec3, Vec3, Vec4};
use xrf_renderer_contract::{RENDER_STRONGEST_WIND, RenderFoliageSettings, RenderWind};

use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::lighting::wind::foliage_motion::FoliageMotion;
use crate::scene::level::level_time::LevelTime;
use crate::scene::level::view_time::ViewTime;

/// How far the flow-field foliage's flow fields have drifted.
///
/// Summed in `f64` at each frame's wind, so a change of wind changes their speed, never where they stand, and a frame
/// still adds to a day's sum.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FoliageWind {
  /// Metres drifted across the engine's ground in `xy` before the trees' or the grass's speed, the trunks' clock in
  /// `z`.
  anim: DVec3,
  previous: DVec3,
  /// Metres the gusts have travelled downwind, this frame and the last: a distance along the wind rather than a place,
  /// so a turning wind turns the gusts about the level and not about all the way they came.
  travelled: f64,
  previous_travelled: f64,
  /// The wind the last frame was drawn in.
  wind: Option<Vec4>,
}

impl FoliageWind {
  /// The least share of the strongest wind the fields drift at, so a near calm does not crawl in slow motion.
  const LEAST_DRIFT: f32 = 0.2;
  /// The cells along the wind the gusts' noise repeats over, which keeps their place precise however long the wind
  /// blows (`GUST_MASK` in `shaders/common/foliage_wind.wgsl`).
  pub(crate) const GUST_REPEAT: f64 = 1024.0;
  /// The cells the gusts' broad and smaller layer move by as the wind crosses their spacing: the broad's are a spacing
  /// each, the smaller's 0.45 of one (`GUST_BROAD` and `GUST_MIDDLE` there), running 1.3 times as fast.
  const GUST_PACE: (f64, f64) = (1.0, 1.3 / 0.45);
  /// The flow field's units its drift is taken within: the fewest whose every layer's cells are whole repeats of its
  /// noise there (`FLOW_MASK`), since the fewer they are the finer an `f32` steps. At a hundred of them it steps by
  /// under a hundred-thousandth of one, a fortieth of what the least drift covers in a 144th of a second.
  pub(crate) const FLOW_REPEAT: f64 = 128.0;
  /// The flow field's units a metre of drift covers for the trees and for the grass (`TREES_FLOW` and `GRASS_FLOW`
  /// there).
  pub(crate) const TREES_FLOW: f64 = 0.02;
  pub(crate) const GRASS_FLOW: f64 = 0.018;

  /// Moves the fields on by the view's step at this frame's `wind`, as far as `motion` lets them; `wetness`, from
  /// nothing to one, bends the leaves' normals harder.
  pub(crate) fn advance(
    &mut self,
    time: ViewTime,
    settings: &RenderFoliageSettings,
    wind: RenderWind,
    motion: FoliageMotion,
    wetness: f32,
  ) -> FoliageWindValues {
    let is_windy: bool = motion == FoliageMotion::Blowing;
    let elapsed: f64 = time.get_advance();
    let strength: f32 = wind.get_strength().max(settings.min_speed);
    let velocity: f32 = strength.max(Self::LEAST_DRIFT);
    let turn: f32 = -wind.direction + FRAC_PI_2;
    let (sine, cosine): (f32, f32) = turn.sin_cos();

    self.previous = self.anim;
    self.previous_travelled = self.travelled;

    if is_windy {
      self.travelled += f64::from(velocity * RENDER_STRONGEST_WIND) * elapsed;
      self.anim +=
        Vec3::new(velocity * cosine, velocity * sine, (velocity * 1.33).clamp(0.0, 1.0)).as_dvec3() * elapsed;
    }

    let trees_flow: f64 = f64::from(settings.trees_speed) * Self::TREES_FLOW;
    let grass_flow: f64 = f64::from(settings.grass_speed) * Self::GRASS_FLOW;
    let speed: f32 = if is_windy { strength } else { 0.0 };

    let blowing: Vec4 = Vec4::new(cosine, sine, speed, (speed * 1.66).sqrt().clamp(0.0, 1.0));

    FoliageWindValues {
      wind: blowing,
      previous_wind: self.wind.replace(blowing).unwrap_or(blowing),
      grass: Vec4::new(0.0, settings.grass_turbulence, settings.grass_push, settings.grass_wave),
      gusts: Self::get_gusts(settings, self.travelled),
      previous_gusts: Self::get_gusts(settings, self.previous_travelled),
      trees: Vec4::new(
        0.0,
        settings.trees_trunk,
        settings.trees_bend,
        u32::from(settings.is_flow_field()) as f32,
      ),
      trees_anim: Self::get_anim(self.anim, trees_flow, settings.trees_trunk),
      previous_trees_anim: Self::get_anim(self.previous, trees_flow, settings.trees_trunk),
      grass_anim: Self::get_anim(self.anim, grass_flow, settings.trees_trunk),
      previous_grass_anim: Self::get_anim(self.previous, grass_flow, settings.trees_trunk),
      flora: Vec4::new(0.0, 0.0, wetness, u32::from(settings.is_flow_field()) as f32),
    }
  }

  /// The gusts as `shaders/common/foliage_wind.wgsl` reads them, `travelled` metres downwind, each layer's move taken
  /// within the cells its noise repeats over.
  fn get_gusts(settings: &RenderFoliageSettings, travelled: f64) -> Vec4 {
    let spacings: f64 = travelled / f64::from(settings.gust_spacing);
    let (broad, middle): (f64, f64) = Self::GUST_PACE;

    Vec4::new(
      settings.gusts,
      settings.gust_spacing,
      LevelTime::wrap(spacings * broad, Self::GUST_REPEAT),
      LevelTime::wrap(spacings * middle, Self::GUST_REPEAT),
    )
  }

  /// The drift as `shaders/common/foliage_wind.wgsl` reads it: the flow field's, `flow` of its units a metre, within
  /// its repeat, and the trunks' clock within the period of their `cos(phase) * sin(phase * 5)` swing at `trunk_speed`.
  fn get_anim(anim: DVec3, flow: f64, trunk_speed: f32) -> Vec4 {
    let swing: f64 = std::f64::consts::TAU / f64::from(trunk_speed);

    Vec4::new(
      LevelTime::wrap(anim.x * flow, Self::FLOW_REPEAT),
      LevelTime::wrap(anim.y * flow, Self::FLOW_REPEAT),
      LevelTime::wrap(anim.z, swing),
      0.0,
    )
  }
}
