use xrf_renderer_contract::RenderViewOptions;
use xrf_world::WorldToggles;

/// Choices of what a level map shows and of the weather that lights it. The default is the engine's own map at noon.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelMapLook {
  /// Weather cycle; `None` for the engine's map weather, or the level's own where the game has none.
  pub weather: Option<String>,
  /// Time of day, in seconds since midnight.
  pub time: f32,
  pub is_watered: bool,
  pub is_shadowed: bool,
  pub is_wallmarked: bool,
  /// Whether each group of the level's spawned objects is drawn.
  pub is_spawned_props: bool,
  pub is_spawned_items: bool,
  pub is_spawned_weapons: bool,
  pub is_spawned_lamps: bool,
}

impl LevelMapLook {
  /// Noon, in seconds since midnight.
  pub const NOON: f32 = 12.0 * 60.0 * 60.0;

  /// Returns the view's options: the renderer's defaults, whatever its user has set, less what the map leaves out.
  pub(crate) fn to_view_options(&self) -> RenderViewOptions {
    let mut options: RenderViewOptions = RenderViewOptions::default();

    options.show.is_wallmarked = self.is_wallmarked;
    options.features.water.is_enabled = self.is_watered;
    options.features.shadows.is_enabled = self.is_shadowed;

    options
  }

  /// Returns what plays in the world: no rain, lightning, wind or ambient effects, and the spawned objects the map
  /// shows. Campfires stay lit, since they light the ground around them.
  pub(crate) fn to_world_toggles(&self) -> WorldToggles {
    WorldToggles {
      is_rainy: false,
      is_thundering: false,
      is_windy: false,
      is_ambient_effect_played: false,
      is_spawned_props: self.is_spawned_props,
      is_spawned_items: self.is_spawned_items,
      is_spawned_weapons: self.is_spawned_weapons,
      is_spawned_lamps: self.is_spawned_lamps,
      ..WorldToggles::default()
    }
  }
}

impl Default for LevelMapLook {
  fn default() -> Self {
    Self {
      weather: None,
      time: Self::NOON,
      is_watered: true,
      is_shadowed: true,
      is_wallmarked: true,
      is_spawned_props: false,
      is_spawned_items: false,
      is_spawned_weapons: false,
      is_spawned_lamps: false,
    }
  }
}
