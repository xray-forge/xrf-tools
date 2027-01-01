use xrf_game_contract::{MovementHeading, ViewState};
use xrf_game_movement::{CharacterBody, Knockdowns, MovementCamera, MovementError, MovementMode, Mover};
use xrf_game_objects::ObjectId;

use crate::state::game_state::GameState;
use crate::state::game_stores::GameStores;

impl GameState {
  /// Returns the player's mover, if it has one.
  pub fn get_player_mover(&self) -> Option<&Mover> {
    self.world.stores.movers.get(self.world.player)
  }

  /// Returns the player's body and eye, if it has one.
  pub fn get_player_body(&self) -> Option<&CharacterBody> {
    self.world.stores.character_bodies.get(self.world.player)
  }

  /// Returns the heading of the player's intent, or the default without an intent.
  pub fn get_player_heading(&self) -> MovementHeading {
    self
      .world
      .stores
      .intents
      .get(self.world.player)
      .map_or_else(MovementHeading::default, |intent| intent.heading)
  }

  /// Places the player's body at `camera`, resets the recoil turn of its view and sets its intent to the camera's
  /// heading.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing when the player has no body, or when the body refuses the pose, such as a
  /// walker outside the physics world.
  pub(crate) fn apply_pose(&mut self, camera: MovementCamera) -> Result<(), MovementError> {
    let tick: u64 = self.progress.time.get_tick();
    let player: ObjectId = self.world.player;

    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    let (Some(mut mover), Some(mut body)) = (movers.get_mut(player, tick), character_bodies.get_mut(player, tick))
    else {
      return Err(MovementError::NoBody { mover: player });
    };
    let mode: MovementMode = match mover.get_mode() {
      MovementMode::Down => MovementMode::Walk,
      mode => mode,
    };

    body.stand(camera, mode, &self.static_data.movement)?;
    Knockdowns::end(knockdowns, &mut mover, player);
    self.reset_view();

    if let Some(mut intent) = self.world.stores.intents.get_mut(player, tick) {
      intent.heading = camera.get_heading();
    }

    Ok(())
  }

  /// Toggles the player's mover between walking and flying.
  ///
  /// # Errors
  ///
  /// Returns an error and changes nothing when the player has no body, or when the mover refuses to walk, as outside
  /// the physics world.
  pub(crate) fn apply_noclip(&mut self) -> Result<(), MovementError> {
    let tick: u64 = self.progress.time.get_tick();

    let player: ObjectId = self.world.player;
    let GameStores {
      movers,
      character_bodies,
      knockdowns,
      ..
    } = &mut self.world.stores;

    let (Some(mut mover), Some(body)) = (movers.get_mut(player, tick), character_bodies.get(player)) else {
      return Err(MovementError::NoBody { mover: player });
    };

    Knockdowns::end(knockdowns, &mut mover, player);

    mover.toggle_mode(body, &self.static_data.movement)
  }

  /// Resets the player's view to the presented heading, for a pose or a level change.
  pub(crate) fn reset_view(&mut self) {
    let tick: u64 = self.progress.time.get_tick();

    if let Some(mut view) = self.world.stores.views.get_mut(self.world.player, tick)
      && *view != ViewState::default()
    {
      *view = ViewState::default();
    }
  }
}
