use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_game_loop::{LoopModel, LoopSubscription};
use xrf_game_server::GameSimulation;
use xrf_game_state::{GameArrivalModel, GameArrivalModelRead};
use xrf_world::WorldObjectModel;

use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// The models of the objects that come online where a jump to the level kept loaded arrives, read into its scene ahead
/// of the jump (`World::preload_models`): the loop's arrival model, subscribed while a level is kept, each object's
/// model named as the objects provider will name it and told the view once.
pub(crate) struct GameArrivalPreload {
  /// Level kept loaded beside the one played; `None` while none is.
  level: Option<String>,
  subscription: Option<LoopSubscription<GameArrivalModel>>,
  /// The arrival model last read, so each is read once.
  read: Option<Arc<LoopModel<GameArrivalModel>>>,
  /// Models told the view for the level kept, so a later arrival tells only new ones.
  preloaded: HashSet<WorldObjectModel>,
}

impl GameArrivalPreload {
  pub(crate) fn new() -> Self {
    Self {
      level: None,
      subscription: None,
      read: None,
      preloaded: HashSet::default(),
    }
  }

  /// Follows level `name`, now kept loaded, in place of any before; `None` once none is.
  pub(crate) fn set_level(&mut self, name: Option<&str>) {
    *self = Self {
      level: name.map(str::to_owned),
      ..Self::new()
    };
  }

  /// Tells `view` the models of the latest arrival model of `simulation`'s loop not told yet, subscribing once a level
  /// is kept.
  pub(crate) fn follow(&mut self, view: &GameView, simulation: &GameSimulation, visuals: &GameObjectVisuals) {
    let Some(level) = &self.level else {
      return;
    };
    let latest: Option<Arc<LoopModel<GameArrivalModel>>> = self
      .subscription
      .get_or_insert_with(|| {
        simulation
          .get_loop()
          .subscribe(GameArrivalModelRead { level: level.clone() })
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
      view.preload_models(&models);
    }
  }
}
