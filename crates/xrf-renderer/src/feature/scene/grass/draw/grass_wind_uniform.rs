use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_core::ShaderStruct;

use crate::contract::feature::scene::render_grass_bending_settings::RenderGrassBendingSettings;
use crate::feature::scene::wind::foliage_wind_values::FoliageWindValues;
use crate::host::world::render_grass_bender::RenderGrassBender;

/// Rows of [`GrassWindUniform::benders`]: each slot's place, then its way, the camera's slot first.
const BENDER_ROWS: usize = (RenderGrassBender::LIMIT + 1) * 2;

/// How the grass sways and bends this frame, as `shaders/grass/tuft.wgsl` reads it: in the engine's space each wave's
/// lean across the ground, then each wave's direction with its phase in `w`, both over a turn; the benders in renderer
/// space.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, bytemuck::Pod, bytemuck::Zeroable, ShaderStruct)]
#[shader(name = "GrassWind")]
pub(crate) struct GrassWindUniform {
  /// `dir1` and `dir2`.
  pub wind_1: Vec4,
  pub wind_2: Vec4,
  pub wave_1: Vec4,
  pub wave_2: Vec4,
  /// The same four the frame before, which a tuft's motion is measured from.
  pub previous_wind_1: Vec4,
  pub previous_wind_2: Vec4,
  pub previous_wave_1: Vec4,
  pub previous_wave_2: Vec4,
  /// The flow-field foliage motion's wind, grass and trees strengths, its flow fields' drift this frame and the last,
  /// and the last frame's wind (`FoliageWindValues`).
  pub foliage_wind: Vec4,
  pub foliage_grass: Vec4,
  pub foliage_trees: Vec4,
  pub foliage_anim: Vec4,
  pub foliage_previous_anim: Vec4,
  pub foliage_flora: Vec4,
  pub foliage_previous_wind: Vec4,
  /// The gusts, this frame and the last.
  pub foliage_gusts: Vec4,
  pub foliage_previous_gusts: Vec4,
  /// One in `x` where a tuft stands along its ground's normal rather than straight up.
  pub alignment: Vec4,
  /// The benders in renderer space, as Screen Space Shaders' `benders_pos` holds them, two rows a slot and the camera's
  /// first: its place with its reach in `w` (nought or less for the settings' radius), then its way with its strength in
  /// `w` (a `y` under minus one for every way).
  pub benders: [Vec4; BENDER_ROWS],
  /// The same the frame before, which a bent tuft's motion is measured from (`benders_prevpos`).
  pub previous_benders: [Vec4; BENDER_ROWS],
  /// `benders_setup`: the radius, sideways and downward strengths of a bender of no reach of its own, then how many
  /// slots the shader loops over, the camera's counted, none where the grass is not bent.
  pub bending: Vec4,
  /// The same the frame before, so last frame's bend loops over last frame's slots.
  pub previous_bending: Vec4,
}

impl GrassWindUniform {
  /// A way that pushes every way and no strength, as `GrassBendersReset` leaves a slot (`0, -99, 0`).
  const EVERY_WAY: Vec4 = Vec4::new(0.0, -99.0, 0.0, 0.0);

  /// This sway after the one before it, or after itself for a first frame.
  pub(crate) fn following(mut self, before: Option<&Self>) -> Self {
    let before: Self = before.copied().unwrap_or(self);

    self.previous_wind_1 = before.wind_1;
    self.previous_wind_2 = before.wind_2;
    self.previous_wave_1 = before.wave_1;
    self.previous_wave_2 = before.wave_2;
    self
  }

  /// This sway with the flow-field foliage motion's values.
  pub(crate) fn with_foliage(mut self, foliage: &FoliageWindValues) -> Self {
    self.foliage_wind = foliage.wind;
    self.foliage_grass = foliage.grass;
    self.foliage_trees = foliage.trees;
    self.foliage_anim = foliage.anim;
    self.foliage_previous_anim = foliage.previous_anim;
    self.foliage_flora = foliage.flora;
    self.foliage_previous_wind = foliage.previous_wind;
    self.foliage_gusts = foliage.gusts;
    self.foliage_previous_gusts = foliage.previous_gusts;
    self
  }

  /// The same wind, the tufts standing along their ground's normal where `is_aligned`.
  pub(crate) fn with_alignment(mut self, is_aligned: bool) -> Self {
    self.alignment = Vec4::new(f32::from(u8::from(is_aligned)), 0.0, 0.0, 0.0);
    self
  }

  /// The same wind bent by the camera standing at `eye` and the first `benders` up to [`RenderGrassBender::LIMIT`], as
  /// `CDetailManager::hw_Render_dump` fills `benders_pos`; after them the benders and setup `before` bent by, or these
  /// for a first frame. A bender of no strength stands in every slot left.
  pub(crate) fn with_bending(
    mut self,
    (settings, eye, benders): (&RenderGrassBendingSettings, Vec3, &[RenderGrassBender]),
    before: Option<&Self>,
  ) -> Self {
    // Only the benders standing are looped over, unlike Screen Space Shaders' every slot the settings allow.
    let count: usize = if settings.is_enabled {
      benders.len().min(RenderGrassBender::LIMIT)
    } else {
      0
    };
    let camera: RenderGrassBender = RenderGrassBender {
      position: eye,
      direction: None,
      reach: None,
      strength: if settings.is_camera_bending { 1.0 } else { 0.0 },
    };

    self.benders = std::array::from_fn(|row| if row % 2 == 0 { Vec4::ZERO } else { Self::EVERY_WAY });

    for (slot, bender) in std::iter::once(&camera).chain(benders.iter().take(count)).enumerate() {
      self.benders[slot * 2] = bender.position.extend(bender.reach.unwrap_or(-1.0));
      self.benders[slot * 2 + 1] = bender
        .direction
        .map_or(Self::EVERY_WAY, |direction| direction.extend(0.0))
        .with_w(bender.strength);
    }

    self.bending = Vec4::new(
      settings.radius,
      settings.horizontal,
      settings.vertical,
      if settings.is_enabled { (count + 1) as f32 } else { 0.0 },
    );
    (self.previous_benders, self.previous_bending) =
      before.map_or((self.benders, self.bending), |before| (before.benders, before.bending));
    self
  }
}
