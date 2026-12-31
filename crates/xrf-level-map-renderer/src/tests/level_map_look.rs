use xrf_renderer_contract::RenderViewOptions;
use xrf_world::WorldToggles;

use crate::renderer::LevelMapLook;

#[test]
fn shows_no_spawned_object_by_default_and_each_group_asked_for() {
  let toggles: WorldToggles = LevelMapLook::default().to_world_toggles();

  assert_eq!(
    [
      toggles.is_spawned_props,
      toggles.is_spawned_items,
      toggles.is_spawned_weapons,
      toggles.is_spawned_lamps,
    ],
    [false; 4]
  );

  let toggles: WorldToggles = LevelMapLook {
    is_spawned_weapons: true,
    ..LevelMapLook::default()
  }
  .to_world_toggles();

  assert!(toggles.is_spawned_weapons && !toggles.is_spawned_props);
}

#[test]
fn hides_what_the_map_leaves_out_of_the_renderers_default_view() {
  assert_eq!(
    LevelMapLook::default().to_view_options(),
    RenderViewOptions::default(),
    "the default map leaves out nothing of the view"
  );

  let options: RenderViewOptions = LevelMapLook {
    is_watered: false,
    is_shadowed: false,
    is_wallmarked: false,
    ..LevelMapLook::default()
  }
  .to_view_options();

  assert!(!options.features.water.is_enabled);
  assert!(!options.features.shadows.is_enabled);
  assert!(!options.show.is_wallmarked);
}
