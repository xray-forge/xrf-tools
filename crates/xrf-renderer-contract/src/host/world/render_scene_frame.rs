use std::sync::Arc;
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_math::glam::Vec3;
use xrf_renderer_core::ProxyHandle;
use xrf_streaming::LoadWorkers;

use crate::host::level::render_level_source::RenderLevelSource;
use crate::host::world::feedback::render_streaming_progress::RenderStreamingProgress;
use crate::host::world::handle::render_placed_light::RenderPlacedLight;
use crate::host::world::render_grass_bender::RenderGrassBender;
use crate::host::world::render_motion_pose::RenderMotionPose;
use crate::host::world::render_scene_update::RenderSceneUpdate;
use crate::lighting::lamp::render_light_state::RenderLightState;
use crate::lighting::wind::render_foliage_sway::RenderFoliageSway;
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
  /// Time the level's particles are moved to ([`RenderParticleStep::time`](crate::RenderParticleStep::time)), the sum
  /// of the frames' steps, which never runs back.
  ///
  /// A sequence's jump of the level clock is therefore only a short step to them.
  pub particle_time: Duration,
  /// Viewport whose camera stands for the actor: the first one that shows the scene.
  pub driver: Option<RenderViewportId>,
  /// Whether the world keeps the scene only in case its level opens again.
  ///
  /// The renderer may then evict it to free its memory (`RenderSceneFeedback::is_evicted`).
  pub is_released: bool,
  pub updates: Vec<RenderSceneUpdate>,
  pub streaming: RenderStreamingProgress,
  /// Bones of every skinned object as segments in renderer space, child then parent, for the skeleton overlay.
  ///
  /// Empty while no viewport draws it (`RenderSceneFeedback::is_skeleton_drawn`).
  pub skeleton_segments: Arc<[(Vec3, Vec3)]>,
  /// Sways of the grass this frame; each tuft takes one of the two.
  pub grass_sway: [RenderFoliageSway; 2],
  /// Metres a second that gusts add to the wind that tilts the rain, negative in a lull.
  pub rain_gust: f32,
  /// Lights that this frame draws otherwise than they are placed; one left out is drawn as placed.
  pub light_states: HashMap<ProxyHandle<RenderPlacedLight>, RenderLightState>,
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
