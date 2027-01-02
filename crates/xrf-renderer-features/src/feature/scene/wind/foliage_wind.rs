use xrf_math::glam::{DVec3, Vec2, Vec4};
use xrf_renderer_contract::{RENDER_STRONGEST_WIND, RenderFoliageSettings, RenderWind};
use xrf_renderer_scene::{LevelTime, ViewTime};

use crate::feature::scene::wind::foliage_motion::FoliageMotion;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;

/// Drift of the flow fields that move the foliage.
///
/// It is summed in `f64` at each frame's wind, so a change of wind changes the speed and never the position, and a
/// frame's step is not lost in the sum of a day.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) struct FoliageWind {
  /// Drift in metres across the ground plane in `xy`, before the speed of the trees or the grass, and the clock of
  /// the trunks in `z`; then the last frame's.
  anim: DVec3,
  previous: DVec3,
  /// Metres the gusts have travelled downwind, this frame and the last. As a distance and not a position, it lets a
  /// turning wind turn the gusts around the level.
  travelled: f64,
  previous_travelled: f64,
  /// Wind of the last frame.
  wind: Option<Vec4>,
}

impl FoliageWind {
  /// Least drift speed of the fields as a share of the strongest wind, so foliage does not crawl in a near calm.
  const LEAST_DRIFT: f32 = 0.2;
  /// Cells along the wind after which the noise of the gusts repeats (`GUST_MASK` in
  /// `shaders/common/foliage_wind.wgsl`), which keeps their position precise over any time.
  pub(crate) const GUST_REPEAT: f64 = 1024.0;
  /// Cells that the broad and the smaller layer of the gusts move while the wind crosses one spacing. A broad cell is
  /// one spacing; a smaller one is 0.45 of it (`GUST_BROAD` and `GUST_MIDDLE` there) and moves 1.3 times as fast.
  const GUST_PACE: (f64, f64) = (1.0, 1.3 / 0.45);
  /// Units after which the flow field repeats: the least number that is a whole number of noise repeats for every layer
  /// (`FLOW_MASK`).
  ///
  /// A small number keeps the `f32` steps fine. At a hundred units a step is under 1e-5 of a unit, 1/40 of the least
  /// drift in 1/144 of a second.
  pub(crate) const FLOW_REPEAT: f64 = 128.0;
  /// Units of the flow field for each metre of drift, for the trees and then the grass (`TREES_FLOW` and `GRASS_FLOW`
  /// there).
  pub(crate) const TREES_FLOW: f64 = 0.02;
  pub(crate) const GRASS_FLOW: f64 = 0.018;

  /// Advances the fields by the view's time step in this frame's `wind`, unless `motion` holds them still. `wetness`,
  /// from zero to one, bends the normals of the leaves more.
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
    // The flow fields are laid on the ground plane, whose second axis is `-z` (`shaders/common/ground_plane.wgsl`).
    let downwind: Vec2 = wind.get_downwind() * Vec2::new(1.0, -1.0);

    self.previous = self.anim;
    self.previous_travelled = self.travelled;

    if is_windy {
      self.travelled += f64::from(velocity * RENDER_STRONGEST_WIND) * elapsed;
      self.anim += (downwind * velocity)
        .extend((velocity * 1.33).clamp(0.0, 1.0))
        .as_dvec3()
        * elapsed;
    }

    let trees_flow: f64 = f64::from(settings.trees_speed) * Self::TREES_FLOW;
    let grass_flow: f64 = f64::from(settings.grass_speed) * Self::GRASS_FLOW;
    let speed: f32 = if is_windy { strength } else { 0.0 };

    let blowing: Vec4 = Vec4::new(downwind.x, downwind.y, speed, (speed * 1.66).sqrt().clamp(0.0, 1.0));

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

  /// Returns the gusts for `shaders/common/foliage_wind.wgsl` after `travelled` metres downwind, the move of each layer
  /// wrapped to the repeat of its noise.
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

  /// Returns the drift for `shaders/common/foliage_wind.wgsl`: the flow field's, at `flow` units a metre and wrapped to
  /// its repeat, and the clock of the trunks, wrapped to the period of their `cos(phase) * sin(phase * 5)` swing at
  /// `trunk_speed`.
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
