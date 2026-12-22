use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::{HashMap, HashSet};
use xrf_math::glam::Vec3;
use xrf_streaming::LoadWorkers;

use crate::host::level::render_level_source::RenderLevelSource;
use crate::host::world::feedback::render_streaming_progress::RenderStreamingProgress;
use crate::host::world::render_grass_bender::RenderGrassBender;
use crate::host::world::render_motion_pose::RenderMotionPose;
use crate::host::world::render_scene_update::RenderSceneUpdate;
use crate::lighting::wind::ambient_gust::AmbientGust;
use crate::viewport::render_viewport_id::RenderViewportId;

/// What the world gives a scene each frame: its source, clocks, updates, streaming progress, driving viewport, and its
/// effects' and moving zones' state.
pub struct RenderSceneFrame {
  pub source: Arc<dyn RenderLevelSource>,
  /// The workers the level's own loads go under, its handle's: the renderer stages the scene's sectors and loads the
  /// textures it asks for under them, so they follow the level's priority, and a level let go drops what it queued.
  pub workers: LoadWorkers,
  /// The frame on which the world first played the level, shown or preloaded; the level's clock
  /// (`LevelScene::get_time`), effects and sound all run from it, so they keep one time, and a sequence's times count
  /// from it.
  pub opened: Instant,
  /// How long the level has played at this frame, the pauses it was driven through left out: the level's clock, which
  /// its picture moves by as its effects and sound do.
  pub level_time: Duration,
  /// The engine's time (`Device.dwTimeGlobal`): frame steps summed, never running back, which particles step by as
  /// the world's effects do, so a sequence's jump of the level clock is one short step to them.
  pub engine_time: Duration,
  /// The viewport whose camera stands for the actor: the first still showing the scene.
  pub driver: Option<RenderViewportId>,
  /// Whether the world keeps the scene only for a level asked again, neither shown nor kept loaded, so the renderer may
  /// let it go to keep its streaming pools (`RenderSceneFeedback::is_evicted`).
  pub is_released: bool,
  pub updates: Vec<RenderSceneUpdate>,
  pub streaming: RenderStreamingProgress,
  /// Every skinned object's bones as segments in renderer space, child then parent, which the skeleton overlay draws;
  /// none while no viewport draws one (`RenderSceneFeedback::is_skeleton_drawn`).
  pub skeleton_segments: Arc<[(Vec3, Vec3)]>,
  /// The wind the ambient effects blow this frame, which the grass, the rain and the campfires read.
  pub gust: AmbientGust,
  /// How much of each campfire's idle light shows this frame, by its spawned object's id.
  pub campfire_shares: HashMap<u16, f32>,
  /// The zones running slow this frame (`o_switch_2_slow`), by their spawned objects' ids, whose torrid idle lights
  /// are out.
  pub slow_zones: HashSet<u16>,
  /// Whether the lights of the artefacts a detector must reveal are lit, as their models are drawn.
  pub is_detector_hidden_lit: bool,
  /// Each object motion's pose and velocity this frame, by motion name.
  pub motions: HashMap<String, RenderMotionPose>,
  /// The driving camera's smoothed hemi, the sky's alone, which says how far outdoors it stands; none where it is not
  /// estimated.
  pub camera_hemi: Option<f32>,
  /// Ids, ascending, of the level objects whose sounds play this frame; their helpers draw lit.
  pub sounding: Vec<u32>,
  /// What bends the grass this frame besides the camera, as many as the grass settings' benders taken in order.
  pub grass_benders: Vec<RenderGrassBender>,
  /// Whether its driving viewport's host covers the picture, as a game's loading view does: the scene then takes in what
  /// it is given at a load's pace, as it does while it opens, so a save put in place loads as fast as a level does.
  pub is_covered: bool,
}
