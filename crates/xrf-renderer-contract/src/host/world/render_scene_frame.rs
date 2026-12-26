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

/// State that the world gives a scene each frame.
pub struct RenderSceneFrame {
  pub source: Arc<dyn RenderLevelSource>,
  /// Workers of the level's load handle, used to stage its sectors and load its textures.
  ///
  /// These loads run at the level's priority, and a released level drops the queued ones.
  pub workers: LoadWorkers,
  /// Time of the first frame the world played the level on, shown or preloaded.
  ///
  /// The level's clock (`LevelScene::get_time`), effects, sound and sequence times all count from it.
  pub opened: Instant,
  /// Playing time of the level at this frame, without its pauses; its picture, effects and sound run on it.
  pub level_time: Duration,
  /// Engine time (`Device.dwTimeGlobal`), the sum of the frame steps, which never runs back.
  ///
  /// Particles step by it, so a sequence's jump of the level clock is only a short step to them.
  pub engine_time: Duration,
  /// Viewport whose camera stands for the actor: the first one that shows the scene.
  pub driver: Option<RenderViewportId>,
  /// Whether the world keeps the scene only in case its level opens again.
  ///
  /// The renderer may then evict it to keep its streaming budgets (`RenderSceneFeedback::is_evicted`).
  pub is_released: bool,
  pub updates: Vec<RenderSceneUpdate>,
  pub streaming: RenderStreamingProgress,
  /// Bones of every skinned object as segments in renderer space, child then parent, for the skeleton overlay.
  ///
  /// Empty while no viewport draws it (`RenderSceneFeedback::is_skeleton_drawn`).
  pub skeleton_segments: Arc<[(Vec3, Vec3)]>,
  /// Wind of the ambient effects this frame, which moves the grass, the rain and the campfires.
  pub gust: AmbientGust,
  /// Visible share of each campfire's idle light this frame, by the id of its spawned object.
  pub campfire_shares: HashMap<u16, f32>,
  /// Zones in slow mode this frame (`o_switch_2_slow`), by the ids of their spawned objects; the idle lights of torrid
  /// ones are off.
  pub slow_zones: HashSet<u16>,
  /// Whether the lights of artefacts that a detector must reveal are on, as their models are drawn.
  pub is_detector_hidden_lit: bool,
  /// Pose of each object motion this frame, by motion name.
  pub motions: HashMap<String, RenderMotionPose>,
  /// Smoothed sky hemisphere at the driving camera, a measure of how far outdoors it is, or `None` when not estimated.
  pub camera_hemi: Option<f32>,
  /// Ids of the level objects whose sounds play this frame, ascending; their helpers are drawn lit.
  pub sounding: Vec<u32>,
  /// Grass benders of this frame besides the camera, applied in order up to [`RenderGrassBender::LIMIT`].
  pub grass_benders: Vec<RenderGrassBender>,
  /// Whether the driving viewport's host covers the picture, as a loading view does.
  ///
  /// The scene then takes content in as fast as while a level opens.
  pub is_covered: bool,
}
