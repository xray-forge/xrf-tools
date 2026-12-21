use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_game_loop::{LoopModel, LoopSubscription};
use xrf_game_server::GameSimulation;
use xrf_game_state::{GameArrivalModel, GameArrivalModelRead};
use xrf_renderer_contract::RenderSceneId;
use xrf_world::WorldObjectModel;

use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The models of the objects that come online where a jump to a level preloaded arrives, read into its scene ahead of
/// the jump (`World::preload_models`): the loop's arrival model, subscribed from the first follow, each object's model
/// named as the objects provider will name it and read once.
pub(crate) struct GameArrivalPreload {
  /// Level preloaded.
  level: String,
  subscription: Option<LoopSubscription<GameArrivalModel>>,
  /// The arrival model last read, so each is read once.
  read: Option<Arc<LoopModel<GameArrivalModel>>>,
  /// Models read ahead, so a later arrival reads only new ones.
  preloaded: HashSet<WorldObjectModel>,
}

impl GameArrivalPreload {
  /// Follows level `name`, just preloaded.
  pub(crate) fn new(name: &str) -> Self {
    Self {
      level: name.to_owned(),
      subscription: None,
      read: None,
      preloaded: HashSet::default(),
    }
  }

  /// Reads into `scene` of `view` the models of the latest arrival model of `simulation`'s loop not read yet,
  /// subscribing on the first call.
  pub(crate) fn follow(
    &mut self,
    view: &GameView,
    scene: RenderSceneId,
    simulation: &GameSimulation,
    visuals: &GameObjectVisuals,
  ) {
    let level: &str = &self.level;
    let latest: Option<Arc<LoopModel<GameArrivalModel>>> = self
      .subscription
      .get_or_insert_with(|| {
        simulation.get_loop().subscribe(GameArrivalModelRead {
          level: level.to_owned(),
        })
      })
      .get_latest();
    let Some(latest) = latest.filter(|latest| !self.read.as_ref().is_some_and(|read| Arc::ptr_eq(read, latest))) else {
      return;
    };
    let models: Vec<WorldObjectModel> = latest
      .model
      .objects
      .iter()
      .filter_map(|object| visuals.name_arrival(object))
      .filter(|model| self.preloaded.insert(model.clone()))
      .collect();

    self.read = Some(latest);

    if !models.is_empty() {
      view.preload_models(scene, &models);
    }
  }

  /// Forgets the models read ahead and the loop's arrival model, as the level shows: its shown scene lets go of those
  /// no object takes, so once hidden again its arrival's models are read afresh.
  pub(crate) fn forget(&mut self) {
    self.subscription = None;
    self.read = None;
    self.preloaded.clear();
  }
}
