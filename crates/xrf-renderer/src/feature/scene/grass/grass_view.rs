mod grass_view_cards;
mod grass_view_passes;

use xrf_math::glam::{IVec2, IVec4, Vec3};
use xrf_renderer_contract::{
  RenderAppliedGrass, RenderAppliedReport, RenderDrawableKind, RenderDrawableReport, RenderGrassSettings,
};

use crate::feature::scene::grass::build::grass_build::GrassBuild;
use crate::feature::scene::grass::build::grass_build_size::GrassBuildSize;
use crate::feature::scene::grass::build::grass_ring::GrassRing;
use crate::feature::scene::grass::cards::grass_card_build::GrassCardBuild;
use crate::feature::scene::grass::cards::grass_card_capacity::GrassCardCapacity;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::feature::scene::grass::draw::grass_wind_uniform::GrassWindUniform;
use crate::feature::scene::grass::grass_uniform::GrassUniform;
use crate::feature::scene::grass::grass_view_frame::GrassViewFrame;
use crate::feature::scene::grass::level::grass_level::GrassLevel;
use crate::feature::scene::grass::slots::grass_slot_light_uniform::GrassSlotLightUniform;
use crate::feature::scene::grass::trace::trace_grass_uniform::TraceGrassUniform;
use crate::feature::view::view_feature::ViewFeature;
use crate::feature::view::view_restart::ViewRestart;
use crate::feature::weather::wet::puddles::grass_puddles_uniform::GrassPuddlesUniform;
use crate::frame::readback::stats_readback::StatsReadback;
use crate::lighting::wind::foliage_motion::FoliageMotion;
use crate::lighting::wind::grass_wind::GrassWind;

/// Slots a frame plants at most: `dm_max_decompress`, the engine's own seven on the CPU, grown for a GPU that plants
/// them side by side. A step of the camera stales a row of the ring, well within it.
const PLANT_BUDGET: u32 = 2048;

/// Slots a frame plants under a lens of parallel rays: a level map's tile plants its whole ground anew, tens of
/// thousands of slots, within the frames it settles for.
const FLAT_PLANT_BUDGET: u32 = 32768;

/// A level's grass as one view plants it: every frame in a ring around its camera, the ring caching what it planted,
/// and drawn into the G-buffer swaying in the view's wind. The ring and lists are built again when the settings outgrow
/// them, or need less than half; a density changed plants every slot again.
pub(crate) struct GrassView {
  build: Option<GrassBuild>,
  values: GrassUniform,
  wind: GrassWind,
  /// How the grass sways this frame.
  sway: GrassWindUniform,
  /// How last frame bent the grass, which this frame's bent tufts are measured from.
  bent: Option<GrassWindUniform>,
  /// This frame's puddle sites, and where they stand, which no tuft is planted in.
  puddles: Option<(wgpu::TextureView, GrassPuddlesUniform)>,
  /// The grass level, steps, jitter and slope limit the planting last ran with, a change of any of which plants every
  /// slot again.
  planted: Option<(u64, i32, u32, u32)>,
  /// Whether this frame plants and draws.
  is_drawn: bool,
  /// The cards standing for the grass in its shadows and in the water's every-pixel reflected rays.
  cards: Option<GrassCards>,
  /// Whether the view traces the cards, and the mask their instance carries (`GrassCards::SHADOW_MASK`,
  /// `GrassCards::REFLECTION_MASK`).
  is_card_traced: bool,
  card_mask: u8,
  /// Whether the cards are laid out and their structure built anew this frame, or refit in place.
  card_build: GrassCardBuild,
  /// How many triangles the cards are made to hold.
  card_capacity: GrassCardCapacity,
  /// Metres from the eye the sun cascades draw the cards to this frame, none where they draw none; traced cards may
  /// stand further out.
  card_cascade_reach: Option<f32>,
  /// The planting as a traced hit reads it, no models while none is drawn.
  trace: TraceGrassUniform,
  /// The cull's total, read back without waiting on the GPU.
  stats: StatsReadback,
  /// How many triangles the cards' tufts asked for, read back a frame or more late, which their room is sized to.
  card_demand: StatsReadback,
  /// What the slots' light view reads this frame, none while the view shows none.
  slot_light: Option<GrassSlotLightUniform>,
  /// Whether its camera cut away since it last planted, which plants the whole ring at once; and whether this frame
  /// plants it so, owed again if the frame is abandoned.
  is_cut: bool,
  is_planting_cut: bool,
}

impl GrassView {
  pub(crate) fn new(device: &wgpu::Device) -> Self {
    Self {
      build: None,
      values: GrassUniform {
        generation: 0,
        ..Default::default()
      },
      wind: GrassWind::default(),
      sway: GrassWindUniform::default(),
      bent: None,
      puddles: None,
      planted: None,
      is_drawn: false,
      cards: None,
      is_card_traced: false,
      card_mask: 0,
      card_build: GrassCardBuild::default(),
      card_capacity: GrassCardCapacity::default(),
      card_cascade_reach: None,
      trace: TraceGrassUniform::default(),
      stats: StatsReadback::new(device),
      card_demand: StatsReadback::new(device),
      slot_light: None,
      is_cut: false,
      is_planting_cut: false,
    }
  }

  /// Takes the stale slots this frame plants at most (`get_budget`), the cut that planting the whole ring answers
  /// taken with it.
  pub(crate) fn take_budget(&mut self, is_orthographic: bool) -> u32 {
    let budget: u32 = self.get_budget(is_orthographic);

    self.is_planting_cut = std::mem::take(&mut self.is_cut);

    budget
  }

  /// The stale slots its next frame plants at most: within a budget a frame, which fills the ring a jump staled over
  /// some frames, nearest first; but every one after a cut, so the new place is never shown with its grass missing.
  pub(crate) fn get_budget(&self, is_orthographic: bool) -> u32 {
    if self.is_cut {
      u32::MAX
    } else if is_orthographic {
      FLAT_PLANT_BUDGET
    } else {
      PLANT_BUDGET
    }
  }

  /// Fits the planting to the settings and the camera, building the ring and lists again where the settings outgrow
  /// them, and the cards where the grass casts shadows, traced where the view traces its light and drawn into the sun's
  /// cascades where they shadow the frame.
  pub(crate) fn prepare(
    &mut self,
    device: &wgpu::Device,
    level: Option<&GrassLevel>,
    settings: &RenderGrassSettings,
    frame: &GrassViewFrame<'_>,
  ) {
    let GrassViewFrame {
      camera,
      discard_below,
      time,
      is_windy,
      strength,
      foliage,
      puddles,
      slot_value,
      benders,
      ..
    } = *frame;

    // Shown whether or not the grass is drawn: the slots stand without it.
    self.slot_light = slot_value.map(|value| GrassSlotLightUniform {
      grid: level.map_or(IVec4::ZERO, |level| IVec4::from_array(level.grid)),
      value: value as u32,
      _pad: [0; 3],
    });
    let wind: GrassWindUniform = self
      .wind
      .advance(time, FoliageMotion::of(is_windy), strength)
      .with_foliage(foliage)
      .with_alignment(settings.is_aligned)
      .with_bending((&settings.bending, camera.position, benders), self.bent.as_ref());

    self.bent = Some(wind);

    self.is_drawn = false;
    self.is_planting_cut = false;
    self.trace = TraceGrassUniform::default();

    // Off, it holds nothing: its ring and lists are made again, and every slot planted, once it is back.
    let Some(level) = level.filter(|level| settings.is_enabled && level.model_count > 0) else {
      self.release();

      return;
    };

    self.fit_cards(device, settings, frame);

    // `dm_current_size`, `dm_current_fade` and `d_size`, from `r__detail_radius` and `r__detail_density`.
    let reach: i32 = (settings.get_radius() / 4.0).floor() as i32 * 2;
    let density: f32 = Self::get_density(
      settings.density,
      reach,
      GrassRing::of(camera),
      device.limits().max_storage_buffer_binding_size,
    );
    let steps: i32 = (GrassRing::SLOT_METERS / density).ceil() as i32;
    let jitter: f32 = density / 1.7;
    let wanted: GrassBuildSize = GrassBuildSize::wanted(
      reach.cast_unsigned(),
      ((steps + 1) * (steps + 1)).cast_unsigned(),
      device.limits().max_storage_buffer_binding_size,
    );

    if self.build.as_ref().is_none_or(|build| !build.size.is_fitting(&wanted)) {
      self.build = Some(GrassBuild::new(device, wanted));
      // A ring made anew holds nothing, so every slot is planted into it.
      self.planted = None;
    }

    // A slope's limit decides which tufts stand, and the scene's grass replaced holds other slots and models, so a
    // change of either plants every slot again too.
    let slope_limit: f32 = settings.slope_limit.to_radians();
    let planted: (u64, i32, u32, u32) = (level.key, steps, jitter.to_bits(), slope_limit.to_bits());

    if self.planted != Some(planted) {
      self.planted = Some(planted);
      self.values.generation += 1;
    }

    let Some(build) = &self.build else {
      return;
    };
    let eye: Vec3 = Vec3::new(camera.position.x, camera.position.y, -camera.position.z);
    // Traced, the cards stand as far as their radius; drawn into the cascades alone, as far as those reach.
    let (card_reach, card_fade): (f32, f32) = GrassCards::get_reach(
      settings,
      if self.is_card_traced {
        None
      } else {
        self.card_cascade_reach
      },
    );

    self.values = GrassUniform {
      eye: eye.extend(if camera.is_orthographic() { 0.0 } else { 1.0 }),
      planes: camera.get_planes(),
      center: IVec2::new(
        (eye.x / GrassRing::SLOT_METERS + 0.5).floor() as i32,
        (eye.z / GrassRing::SLOT_METERS + 0.5).floor() as i32,
      ),
      reach,
      steps,
      grid: IVec4::from_array(level.grid),
      fade: 2.0 * reach as f32 - 0.5,
      jitter,
      height: settings.height,
      discard_below,
      per_cell: build.size.per_cell,
      bands: build.size.bands,
      capacity: build.size.capacity,
      model_count: level.model_count,
      tuft_reach: level.tuft_reach,
      slope_limit,
      card_reach,
      card_fade,
      card_slots: GrassCards::get_slots(card_reach).cast_signed(),
      card_thin_from: GrassCards::get_thin_from(self.is_card_traced),
      budget: self.take_budget(camera.is_orthographic()),
      ..self.values
    };
    self.lay_out_cards(device);
    self.sway = wind;
    self.puddles = Some((puddles.0.clone(), puddles.1));
    self.is_drawn = true;
    self.trace = TraceGrassUniform {
      grid: self.values.grid,
      steps,
      fade: self.values.fade,
      height: settings.height,
      model_count: level.model_count,
      slope_limit,
      card_reach: if self.get_trace_instance().is_some() {
        GrassCards::get_whole_reach(settings)
      } else {
        0.0
      },
      shadow_strength: settings.get_shadow_strength(),
      _pad: 0.0,
    };
  }

  /// The spacing the tufts are planted at: `density`'s, or, a `ring` planted flat, as much wider as the lists need to
  /// hold every slot's within `reach`. A view through a lens keeps its spacing and loses its farthest bands where the
  /// lists run out, its least seen; a level map's tile must plant all of its ground alike.
  pub(crate) fn get_density(density: f32, reach: i32, ring: GrassRing, binding_limit: u64) -> f32 {
    if ring == GrassRing::Lens {
      return density;
    }

    let line: u64 = u64::from(reach.unsigned_abs()) * 2 + 1;
    let room: u64 = binding_limit / GrassBuildSize::ITEM_BYTES / line.saturating_mul(line).max(1);
    // A slot's candidates stand `steps + 1` a side, so the most that fit stand the root of the room less one apart.
    let steps: f32 = ((room as f32).sqrt().floor() - 1.0).max(1.0);

    density.max(GrassRing::SLOT_METERS / steps).min(0.99)
  }

  /// The planting as a traced hit reads it this frame.
  pub(crate) fn get_trace_uniform(&self) -> &TraceGrassUniform {
    &self.trace
  }

  /// What the ring's slots are planted under, moved each time every slot is planted again.
  #[cfg(test)]
  pub(crate) fn get_generation(&self) -> u32 {
    self.values.generation
  }

  /// The cards, none where none are kept.
  #[cfg(test)]
  pub(crate) fn get_cards(&self) -> Option<&GrassCards> {
    self.cards.as_ref()
  }

  /// Whether this frame laid its cards out anew rather than refit them.
  #[cfg(test)]
  pub(crate) fn is_card_rebuilt(&self) -> bool {
    self.card_build.is_rebuilt()
  }

  /// Writes into `applied` the grass as planted by `settings`, none where none is.
  pub(crate) fn describe(&self, applied: &mut RenderAppliedReport, settings: &RenderGrassSettings) {
    applied.grass = self.get_applied(settings);
  }

  fn get_applied(&self, settings: &RenderGrassSettings) -> Option<RenderAppliedGrass> {
    let build = self.build.as_ref().filter(|_| self.is_drawn)?;
    let line: u32 = self.values.reach.cast_unsigned() * 2 + 1;
    let cells: u32 = line * line;
    let candidates: u32 = ((self.values.steps + 1) * (self.values.steps + 1)).cast_unsigned();

    Some(RenderAppliedGrass {
      radius: self.values.reach as f32 * GrassRing::SLOT_METERS,
      density: settings.density,
      height: settings.height,
      tufts: build.size.capacity.min(cells.saturating_mul(build.size.per_cell)),
      wanted: cells.saturating_mul(candidates),
    })
  }

  /// What a recent frame drew: the cull's latest total read back, and the most the lists hold.
  pub(crate) fn take_report(&mut self) -> RenderDrawableReport {
    let [drawn, ..] = self.stats.take();

    RenderDrawableReport {
      kind: RenderDrawableKind::Grass,
      drawn,
      capacity: self
        .build
        .as_ref()
        .filter(|_| self.is_drawn)
        .map_or(0, |build| build.size.capacity),
    }
  }

  /// Lets go of everything it holds, made again once it is asked for.
  fn release(&mut self) {
    self.build = None;
    self.puddles = None;
    self.planted = None;
    self.cards = None;
  }
}

impl ViewFeature for GrassView {
  /// Asks for the cull's total and the cards' demand this frame copied out.
  fn end_frame(&mut self) {
    self.stats.request();
    self.card_demand.request();
  }

  /// Drops the copies the frame made.
  fn abandon_frame(&mut self) {
    self.stats.abandon();
    self.card_demand.abandon();
    // Whether the cards' structure took the frame's build, or the ring its planting, is not known: made again, the next
    // builds it whole, and lays it out anew until every slot is surely planted.
    self.cards = None;
    self.card_build = GrassCardBuild::default();
    // A cut's frame that was not submitted planted nothing: the next plants the whole ring.
    self.is_cut |= std::mem::take(&mut self.is_planting_cut);
  }

  /// Its motion restarted, the engine's sway starts again from nothing, as at a view's first frame; a cut leaves it,
  /// which follows the time and not the camera. Either forgets last frame's benders, the camera's among them, so a
  /// bent tuft is not moved from where it stood before the jump. A cut plants the whole ring next frame.
  fn restart(&mut self, restart: ViewRestart) {
    match restart {
      ViewRestart::Motion => self.wind = GrassWind::default(),
      ViewRestart::Cut => self.is_cut = true,
      ViewRestart::Light => {}
    }

    self.bent = None;
  }
}
