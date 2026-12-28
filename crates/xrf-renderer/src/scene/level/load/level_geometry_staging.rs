use std::sync::mpsc::Sender;

use xrf_renderer_core::UploadContext;
use xrf_streaming::{LoadNode, LoadPriority, LoadWorkers, LoaderReceiver};

use crate::scene::static_scene::geometry::static_arena_growth::StaticArenaGrowth;
use crate::scene::static_scene::geometry::static_arena_growth_plan::StaticArenaGrowthPlan;

/// Larger geometry buffers being made on a loader thread and the finished ones waiting to be adopted, so the render
/// thread never waits for the driver to make them.
pub(crate) struct LevelGeometryStaging {
  sender: Sender<StaticArenaGrowth>,
  receiver: LoaderReceiver<StaticArenaGrowth>,
  /// Growths sent and not received yet.
  growths: u32,
}

impl LevelGeometryStaging {
  pub(crate) fn new() -> Self {
    let (sender, receiver) = LoaderReceiver::channel();

    Self {
      sender,
      receiver,
      growths: 0,
    }
  }

  /// Sends planned growths to be made on `workers`, each received as soon as it is made.
  pub(crate) fn submit(&mut self, workers: &LoadWorkers, uploads: &UploadContext, plans: Vec<StaticArenaGrowthPlan>) {
    let (sender, uploads): (Sender<_>, UploadContext) = (self.sender.clone(), uploads.clone());

    self.growths += plans.len() as u32;
    let _: LoadNode<()> = workers.launch(LoadPriority::Normal, "geometry buffers", &[], move || {
      for plan in plans {
        let _ = sender.send(plan.make(&uploads));
      }
    });
  }

  /// Takes the growths made since the last call.
  pub(crate) fn take_grown(&mut self) -> Vec<StaticArenaGrowth> {
    let grown: Vec<StaticArenaGrowth> = self.receiver.try_iter().collect();

    self.growths -= grown.len() as u32;

    grown
  }

  /// Returns whether growths are still being made, so sectors placed now may not find the room meant for them.
  pub(crate) fn is_growing(&self) -> bool {
    self.growths > 0
  }
}
