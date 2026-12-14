use std::sync::Arc;

use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_game_alife::AlifeConfig;
use xrf_game_animation::{CreatureDeathMotions, CreatureGaits};
use xrf_game_attributes::AttributeRegistry;
use xrf_game_ballistics::BallisticsConfig;
use xrf_game_collision::CreatureShapes;
use xrf_game_death::{BodyReleaseConfig, DeathLootConfig};
use xrf_game_effects::EffectDefinitions;
use xrf_game_health::HealthConfigs;
use xrf_game_inventory::{InventoryConfig, InventoryStores, ItemConfigs};
use xrf_game_navigation::LocomotionConfig;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_game_sound::MaterialSoundsConfig;

use crate::host::game_player_config::GamePlayerConfig;
use crate::hud::game_crosshair_config::GameCrosshairConfig;
use crate::input::game_controls::GameControls;
use crate::script::resolved_hooks::ResolvedHooks;
use crate::sound::game_sound_cues::GameSoundCues;
use crate::spawn::game_custom_data::GameCustomData;
use crate::spawn::game_ladders::GameLadders;
use crate::time::game_clock::GameClock;
use crate::view::camera_effects::game_head_bob_config::GameHeadBobConfig;
use crate::visual::game_object_visuals::GameObjectVisuals;

/// New game start read from the tree spawn and the run's configs while the level opens: spawn objects and the player,
/// A-Life, resolved hooks, start graph level, every level's ladders, and player, sound, bullet, creature, attribute and
/// effect configs.
pub(crate) struct GameStart {
  pub(crate) objects: ObjectRegistry,
  pub(crate) player: ObjectId,
  pub(crate) alife: AlifeConfig,
  /// Day clock from `[alife]`.
  pub(crate) clock: GameClock,
  pub(crate) hooks: ResolvedHooks,
  pub(crate) graph_level: Option<u8>,
  pub(crate) ladders: GameLadders,
  pub(crate) player_config: GamePlayerConfig,
  /// Plays the sounds the loop chose at the first-person volumes from `[hud_sound]`.
  pub(crate) sound_cues: GameSoundCues,
  /// The head bob over the actor's drawn view, from `[bobbing_effector]`.
  pub(crate) head_bob: GameHeadBobConfig,
  /// The HUD's crosshair, from `[hud_cursor]`.
  pub(crate) crosshair: GameCrosshairConfig,
  /// Collide sound volumes from `[sound]`.
  pub(crate) material_sounds: MaterialSoundsConfig,
  /// What bullets fly by, from `[bullet_manager]`.
  pub(crate) ballistics: BallisticsConfig,
  /// What every creature section gives its hits.
  pub(crate) health: HealthConfigs,
  /// The form each creature section stands in for the player to collide with.
  pub(crate) creature_shapes: CreatureShapes,
  /// The attributes creatures have, which the effects are checked against.
  pub(crate) attributes: AttributeRegistry,
  /// What using each eatable item puts on its user.
  pub(crate) effects: EffectDefinitions,
  /// Creatures' speeds and turning rates by section.
  pub(crate) locomotion: LocomotionConfig,
  /// The speeds each walking creature section's cycles are chosen by, from `locomotion`.
  pub(crate) gaits: CreatureGaits,
  /// The death motions each walking creature section draws from.
  pub(crate) death_motions: CreatureDeathMotions,
  /// How owners carry, from `[inventory]`.
  pub(crate) inventory: InventoryConfig,
  /// Every item section as the inventory reads it.
  pub(crate) items: Arc<ItemConfigs>,
  /// Every owner's inventory, empty of places until owners come online, with the supplies stalkers and traders are
  /// made with.
  pub(crate) inventory_stores: InventoryStores,
  /// Tree controls, under the player bindings.
  pub(crate) controls: GameControls,
  /// Looks of spawn objects when online, owned by presentation outside the state.
  pub(crate) object_visuals: GameObjectVisuals,
  /// Death loot's rules from `managers\drop_manager.ltx`.
  pub(crate) death_loot: DeathLootConfig,
  /// Body release's rules from `managers\release_body_manager.ltx`.
  pub(crate) body_release: BodyReleaseConfig,
  /// Every object's custom data, for rules reading it after the start.
  pub(crate) custom_data: GameCustomData,
  /// Every specific character and profile, for creatures made in play and dead stalkers' communities.
  pub(crate) characters: Arc<Characters>,
  /// The engine whose rules characters are picked by.
  pub(crate) engine: XrayEngine,
}
