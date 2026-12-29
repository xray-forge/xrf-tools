use std::sync::Arc;

use xrf_collections::HashSet;
use xrf_game_loop::{LoopModel, LoopSubscription};
use xrf_game_server::GameSimulation;
use xrf_game_state::{GameArrivalModel, GameArrivalModelRead, PlacementDefinitions};
use xrf_renderer_contract::RenderSceneId;
use xrf_world::{WorldObjectLight, WorldObjectModel};

use crate::render::game_view::GameView;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// Reads ahead the models and lights of objects that come online where a jump to a preloaded level arrives.
///
/// It subscribes to the loop's arrival model at the first follow, and reads each model and light into the level's
/// scene once (`World::preload_models`, `World::preload_lights`).
pub(crate) struct GameArrivalPreload {
  /// Name of the preloaded level.
  level: String,
  /// Objects of the level alone.
  placements: Arc<PlacementDefinitions>,
  subscription: Option<LoopSubscription<GameArrivalModel>>,
  /// Arrival model last read, so each is read once.
  read: Option<Arc<LoopModel<GameArrivalModel>>>,
  /// Models already read ahead.
  preloaded: HashSet<WorldObjectModel>,
}

impl GameArrivalPreload {
  /// Creates the preload of level `name`, with `placements` of its own.
  pub(crate) fn new(name: &str, placements: Arc<PlacementDefinitions>) -> Self {
    Self {
      level: name.to_owned(),
      placements,
      subscription: None,
      read: None,
      preloaded: HashSet::default(),
    }
  }

  /// Reads the new models and lights of the loop's latest arrival model into `scene` of `view`, subscribing on the
  /// first call.
  pub(crate) fn follow(
    &mut self,
    view: &GameView,
    scene: RenderSceneId,
    simulation: &GameSimulation,
    visuals: &GameObjectVisuals,
  ) {
    let latest: Option<Arc<LoopModel<GameArrivalModel>>> = self
      .subscription
      .get_or_insert_with(|| {
        simulation.get_loop().subscribe(GameArrivalModelRead {
          level: self.level.clone(),
          placements: Arc::clone(&self.placements),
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
    // The scene reads a light that it has read already no second time.
    let lights: Vec<WorldObjectLight> = latest
      .model
      .objects
      .iter()
      .filter_map(|object| {
        Some(WorldObjectLight {
          light: Arc::clone(object.light.as_ref()?),
          visual: object.visual.clone(),
        })
      })
      .collect();

    self.read = Some(latest);

    if !models.is_empty() {
      view.preload_models(scene, &models);
    }

    if !lights.is_empty() {
      view.preload_lights(scene, &lights);
    }
  }

  /// Forgets the read models and the arrival model once the level shows.
  ///
  /// The shown scene releases models no object uses, so they must be read again after the level is hidden.
  pub(crate) fn forget(&mut self) {
    self.subscription = None;
    self.read = None;
    self.preloaded.clear();
  }
}
