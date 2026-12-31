use std::sync::Arc;

use crate::acoustics::steam::simulation::direct_simulation::DirectSimulation;
use crate::acoustics::steam::simulation::reverb_simulation::ReverbSimulation;
use crate::acoustics::steam::simulation::traced_scene::TracedScene;
use crate::acoustics::steam::steam_audio::SteamAudio;
use crate::scene::host::audio_scene_mesh::AudioSceneMesh;

/// Simulations of a level's walls, which share Steam Audio's scene of them and may run on two threads.
pub(crate) struct SimulatedScene {
  pub(crate) direct: DirectSimulation,
  pub(crate) reverb: ReverbSimulation,
  pub(crate) triangles: u32,
}

impl SimulatedScene {
  /// Builds the simulations of `mesh`, traced by the mesh's tracer, with the reverb on `reverb_threads` threads.
  pub(crate) fn build(steam: &SteamAudio, mesh: AudioSceneMesh, reverb_threads: u32) -> Result<Self, String> {
    let triangles: u32 = u32::try_from(mesh.get_wall_count()).unwrap_or(u32::MAX);
    let scene: Arc<TracedScene> = TracedScene::try_new(steam.get_context(), mesh)
      .map(Arc::new)
      .map_err(|error| format!("Steam Audio's scene is not made: {error}"))?;

    Ok(Self {
      direct: DirectSimulation::try_new(steam, Arc::clone(&scene))?,
      reverb: ReverbSimulation::try_new(steam, scene, reverb_threads)?,
      triangles,
    })
  }
}
