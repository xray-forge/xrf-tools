#![expect(
  unsafe_code,
  reason = "makes and releases a Steam Audio custom scene through its C API, which audionimbus offers without materials"
)]

use std::ffi::c_void;

use audionimbus::{
  AnyHitCallback, BatchedAnyHitCallback, BatchedClosestHitCallback, ClosestHitCallback, Context, CustomRayTracer,
  CustomRayTracingCallbacks, Scene, Simulator,
};
use audionimbus_sys::{IPLScene, IPLSceneSettings, IPLSceneType, IPLerror};

use crate::acoustics::steam::simulation::scene_rays::SceneRays;
use crate::scene::host::audio_scene_mesh::AudioSceneMesh;

/// Steam Audio scene whose rays the scene mesh's own tracer answers, so Steam Audio builds no hierarchy of its own.
///
/// audionimbus gives a custom scene's hits no material, which Steam Audio reads, so this scene is made through Steam
/// Audio's C API. Each simulator still holds an audionimbus custom scene that traces nothing, only to pass the check
/// audionimbus makes before it runs reflections.
///
/// A simulator keeps the scene alive, and the scene calls into this value's rays, so every simulator given it must be
/// dropped first. Simulators that share it may run on several threads at once.
pub(crate) struct TracedScene {
  scene: IPLScene,
  stand_in: Scene<CustomRayTracer>,
  /// Rays the callbacks read through the scene's user data, boxed so their address stays fixed.
  _rays: Box<SceneRays>,
}

impl TracedScene {
  /// Rays a simulator hands the callbacks at once.
  pub(crate) const RAY_BATCH: u32 = 256;

  /// Creates the scene of `mesh`, refusing one that fails [`AudioSceneMesh::is_valid`], since the callbacks index by
  /// its faces.
  pub(crate) fn try_new(context: &Context, mesh: AudioSceneMesh) -> Result<Self, String> {
    if !mesh.is_valid() {
      return Err(String::from(
        "the geometry names materials it does not hold, or not one for each face",
      ));
    }

    let stand_in: Scene<CustomRayTracer> = Scene::try_with_custom(
      context,
      CustomRayTracingCallbacks::new(
        ClosestHitCallback::new(|_, _, _| None),
        AnyHitCallback::new(|_, _, _| false),
        BatchedClosestHitCallback::new(|rays, _, _| vec![None; rays.len()]),
        BatchedAnyHitCallback::new(|rays, _, _| vec![false; rays.len()]),
      ),
    )
    .map_err(|error| error.to_string())?;
    let rays: Box<SceneRays> = Box::new(SceneRays::new(mesh));
    let mut settings: IPLSceneSettings = IPLSceneSettings {
      type_: IPLSceneType::IPL_SCENETYPE_CUSTOM,
      closestHitCallback: Some(SceneRays::closest_hit),
      anyHitCallback: Some(SceneRays::any_hit),
      batchedClosestHitCallback: Some(SceneRays::batched_closest_hit),
      batchedAnyHitCallback: Some(SceneRays::batched_any_hit),
      userData: (&raw const *rays).cast_mut().cast::<c_void>(),
      embreeDevice: std::ptr::null_mut(),
      radeonRaysDevice: std::ptr::null_mut(),
    };
    let mut scene: IPLScene = std::ptr::null_mut();
    // SAFETY: the context is live, the settings name callbacks of the right signatures, and their user data outlives
    // the scene, released in `drop` before the box.
    let status: IPLerror =
      unsafe { audionimbus_sys::iplSceneCreate(context.raw_ptr(), &raw mut settings, &raw mut scene) };

    if status != IPLerror::IPL_STATUS_SUCCESS {
      return Err(format!("{status:?}"));
    }

    // SAFETY: the scene was just made.
    unsafe { audionimbus_sys::iplSceneCommit(scene) };

    Ok(Self {
      scene,
      stand_in,
      _rays: rays,
    })
  }

  /// Makes `simulator` trace this scene from its next commit.
  pub(crate) fn attach<D: 'static, R: 'static, P: 'static, RE: 'static>(
    &self,
    simulator: &mut Simulator<CustomRayTracer, D, R, P, RE>,
  ) {
    simulator.set_scene(&self.stand_in);
    // SAFETY: both are live; Steam Audio's simulator takes its own reference to the scene, and is dropped before this
    // value as the type asks.
    unsafe { audionimbus_sys::iplSimulatorSetScene(simulator.raw_ptr(), self.scene) };
  }
}

impl Drop for TracedScene {
  fn drop(&mut self) {
    // SAFETY: the scene is this value's own reference, released once; the simulators holding theirs are gone.
    unsafe { audionimbus_sys::iplSceneRelease(&raw mut self.scene) };
  }
}

// SAFETY: Steam Audio's scene handle may be used and released from any thread, and the rays its callbacks read from
// Steam Audio's threads are immutable data, `Send` and `Sync` as the assertion below holds.
unsafe impl Send for TracedScene {}

// SAFETY: a shared reference only gives the handle to simulators, whose references Steam Audio counts atomically, and
// tracing reads immutable data.
unsafe impl Sync for TracedScene {}

// Steam Audio's reverb threads call into the rays at once.
const _: () = {
  const fn require_send_sync<T: Send + Sync>() {}

  require_send_sync::<SceneRays>();
};
