use xrf_game_command::{CommandDeclaration, CommandKind, CommandNoArguments, CommandValues};
use xrf_game_navigation::PatrolRouteType;

use crate::console::commands::alife::game_alife_command::GameAlifeCommand;
use crate::console::commands::alife::game_alife_events_command::{GameAlifeEventsArguments, GameAlifeEventsCommand};
use crate::console::commands::alife::game_alife_status_command::GameAlifeStatusCommand;
use crate::console::commands::alife::game_find_command::{GameFindArguments, GameFindCommand};
use crate::console::commands::alife::game_spawn_command::{GameSpawnArguments, GameSpawnCommand};
use crate::console::commands::damage::game_damage_events_command::{
  GameDamageEventsArguments, GameDamageEventsCommand,
};
use crate::console::commands::damage::game_damage_table_command::{GameDamageTableArguments, GameDamageTableCommand};
use crate::console::commands::damage::game_hit_command::{GameHitArguments, GameHitCommand};
use crate::console::commands::effects::game_attribute_set_command::{
  GameAttributeSetArguments, GameAttributeSetCommand,
};
use crate::console::commands::effects::game_effect_apply_command::{GameEffectApplyArguments, GameEffectApplyCommand};
use crate::console::commands::effects::game_effect_clear_command::{GameEffectClearArguments, GameEffectClearCommand};
use crate::console::commands::effects::game_effect_events_command::{
  GameEffectEventsArguments, GameEffectEventsCommand,
};
use crate::console::commands::effects::game_effect_remove_command::{
  GameEffectRemoveArguments, GameEffectRemoveCommand,
};
use crate::console::commands::inventory::game_inventory_command::{GameInventoryArguments, GameInventoryCommand};
use crate::console::commands::inventory::game_inventory_drop_active_command::{
  GameInventoryDropActiveArguments, GameInventoryDropActiveCommand,
};
use crate::console::commands::inventory::game_inventory_drop_command::{
  GameInventoryDropArguments, GameInventoryDropCommand,
};
use crate::console::commands::inventory::game_inventory_give_command::{
  GameInventoryGiveArguments, GameInventoryGiveCommand,
};
use crate::console::commands::inventory::game_inventory_loadout_command::{
  GameInventoryLoadoutArguments, GameInventoryLoadoutCommand,
};
use crate::console::commands::inventory::game_inventory_move_command::{
  GameInventoryMoveArguments, GameInventoryMoveCommand,
};
use crate::console::commands::inventory::game_inventory_put_command::{
  GameInventoryPutArguments, GameInventoryPutCommand,
};
use crate::console::commands::inventory::game_inventory_quick_slot_command::{
  GameInventoryQuickSlotArguments, GameInventoryQuickSlotCommand,
};
use crate::console::commands::inventory::game_inventory_quick_use_command::{
  GameInventoryQuickUseArguments, GameInventoryQuickUseCommand,
};
use crate::console::commands::inventory::game_inventory_take_all_command::{
  GameInventoryTakeAllArguments, GameInventoryTakeAllCommand,
};
use crate::console::commands::inventory::game_inventory_take_command::{
  GameInventoryTakeArguments, GameInventoryTakeCommand,
};
use crate::console::commands::inventory::game_inventory_use_command::{
  GameInventoryUseArguments, GameInventoryUseCommand,
};
use crate::console::commands::inventory::game_inventory_wield_command::{
  GameInventoryWieldArguments, GameInventoryWieldCommand,
};
use crate::console::commands::log::game_log_level::GameLogLevel;
use crate::console::commands::log::game_log_level_command::{GameLogLevelArguments, GameLogLevelCommand};
use crate::console::commands::movement::game_explode_command::{GameExplodeArguments, GameExplodeCommand};
use crate::console::commands::movement::game_knockdown_command::{GameKnockdownArguments, GameKnockdownCommand};
use crate::console::commands::movement::game_launch_command::{GameLaunchArguments, GameLaunchCommand};
use crate::console::commands::movement::game_noclip_command::GameNoclipCommand;
use crate::console::commands::movement::game_stagger_command::{GameStaggerArguments, GameStaggerCommand};
use crate::console::commands::movement::game_throw_command::{GameThrowArguments, GameThrowCommand};
use crate::console::commands::pace::game_pause_command::{GamePauseArguments, GamePauseCommand};
use crate::console::commands::pace::game_step_command::{GameStepArguments, GameStepCommand};
use crate::console::commands::patrol::game_patrol_list_command::{GamePatrolListArguments, GamePatrolListCommand};
use crate::console::commands::patrol::game_patrol_walk_command::{GamePatrolWalkArguments, GamePatrolWalkCommand};
use crate::console::commands::play::game_hooks_command::GameHooksCommand;
use crate::console::commands::play::game_preload_command::{GamePreloadArguments, GamePreloadCommand};
use crate::console::commands::play::game_quit_command::GameQuitCommand;
use crate::console::commands::play::game_start_command::{GameStartArguments, GameStartCommand};
use crate::console::commands::play::game_status_command::GameStatusCommand;
use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::commands::play::game_travel_command::{GameTravelArguments, GameTravelCommand};
use crate::console::commands::rules::game_rules_difficulty_command::{
  GameRulesDifficultyArguments, GameRulesDifficultyCommand,
};
use crate::console::commands::save::game_load_command::{GameLoadArguments, GameLoadCommand};
use crate::console::commands::save::game_save_command::{GameSaveArguments, GameSaveCommand};
use crate::console::commands::save::game_saves_command::GameSavesCommand;
use crate::console::commands::save::game_saves_delete_command::{GameSavesDeleteArguments, GameSavesDeleteCommand};
use crate::console::commands::state::game_export_configs_command::{
  GameExportConfigsArguments, GameExportConfigsCommand,
};
use crate::console::commands::state::game_state_check_command::GameStateCheckCommand;
use crate::console::commands::time::game_time_factor_command::{GameTimeFactorArguments, GameTimeFactorCommand};
use crate::console::commands::time::game_time_of_day_command::{GameTimeOfDayArguments, GameTimeOfDayCommand};
use crate::console::commands::weapon::game_attack_command::{GameAttackArguments, GameAttackCommand};
use crate::console::commands::weapon::game_weapon_aim_command::GameWeaponAimCommand;
use crate::console::commands::weapon::game_weapon_ammo_command::GameWeaponAmmoCommand;
use crate::console::commands::weapon::game_weapon_command::GameWeaponCommand;
use crate::console::commands::weapon::game_weapon_fire_command::GameWeaponFireCommand;
use crate::console::commands::weapon::game_weapon_lower_command::GameWeaponLowerCommand;
use crate::console::commands::weapon::game_weapon_mode_next_command::GameWeaponModeNextCommand;
use crate::console::commands::weapon::game_weapon_mode_prev_command::GameWeaponModePrevCommand;
use crate::console::commands::weapon::game_weapon_release_command::GameWeaponReleaseCommand;
use crate::console::commands::weapon::game_weapon_reload_command::GameWeaponReloadCommand;
use crate::console::commands::weapon::game_weapon_switch_command::GameWeaponSwitchCommand;
use crate::console::commands::weapon::game_weapon_zoom_in_command::GameWeaponZoomInCommand;
use crate::console::commands::weapon::game_weapon_zoom_out_command::GameWeaponZoomOutCommand;
use crate::console::game_server_pace::GameServerPace;
use crate::fixtures::fixture_server::read_back;
use crate::read::events::game_alife_events_reading::GameAlifeEventsReading;
use crate::read::find::game_find_read::GameFindRead;
use crate::read::patrol::game_patrol_list_read::GamePatrolListRead;

#[test]
fn reads_every_server_commands_built_line_back_to_its_arguments() {
  for switch in [Some(true), Some(false), None] {
    read_back::<GamePauseCommand>(&GamePauseArguments { switch });
  }

  for ticks in [Some(1), Some(100), Some(GameServerPace::MOST_TICKS), None] {
    read_back::<GameStepCommand>(&GameStepArguments { ticks });
  }

  for factor in [
    Some(0.1),
    Some(6.0),
    Some(1_000.0),
    Some(f32::MIN_POSITIVE),
    Some(f32::MAX),
    None,
  ] {
    read_back::<GameTimeFactorCommand>(&GameTimeFactorArguments { factor });
  }

  for time in [Some("22:00"), Some("9:05"), None] {
    read_back::<GameTimeOfDayCommand>(&GameTimeOfDayArguments {
      time: time.map(String::from),
    });
  }

  for (target, level) in [
    (Some("xrf_world"), Some(GameLogLevel::Trace)),
    (Some("xrf_world::alife"), Some(GameLogLevel::Default)),
    (Some("xrf_world"), None),
    (None, None),
  ] {
    read_back::<GameLogLevelCommand>(&GameLogLevelArguments {
      target: target.map(String::from),
      level,
    });
  }

  // A lone level is written by its name, and typed as a single word it reads as the target first.
  let every: GameLogLevelArguments = GameLogLevelArguments {
    target: None,
    level: Some(GameLogLevel::Off),
  };
  let line: String = GameLogLevelCommand::create_line(&every).expect("a log line in its bounds");
  let values: CommandValues =
    CommandValues::read_words(&GameLogLevelCommand::signature(), "off").expect("a lone level read");

  assert_eq!(line, "log level level=off");
  assert_eq!(
    GameLogLevelCommand::read_arguments(&values).map(GameLogLevelCommand::settle),
    Ok(every)
  );

  for count in [Some(1), Some(GameFindRead::MOST_ROWS), None] {
    read_back::<GameFindCommand>(&GameFindArguments {
      text: String::from("medusa"),
      count,
    });
  }

  for seed in [Some(0), Some(7), Some(CommandKind::MOST_WHOLE.unsigned_abs()), None] {
    for difficulties in [vec!["gameplay:veteran", "my_mod.survival:hard"], Vec::new()] {
      for actor in [Some("bandit"), None] {
        read_back::<GameStartCommand>(&GameStartArguments {
          seed,
          difficulties: difficulties.iter().copied().map(String::from).collect(),
          actor: actor.map(String::from),
          facts: vec![String::from("hired"), String::from("level:3")],
          ..GameStartArguments::default()
        });
      }
    }
  }

  for (difficulty, preset, value) in [
    (Some("my_mod.survival"), Some("damage_dealt"), Some("0.9")),
    (Some("my_mod.survival"), Some("hard"), None),
    (Some("gameplay"), None, None),
    (None, None, None),
  ] {
    read_back::<GameRulesDifficultyCommand>(&GameRulesDifficultyArguments {
      difficulty: difficulty.map(String::from),
      preset: preset.map(String::from),
      value: value.map(String::from),
    });
  }

  for name in [Some("first light"), Some("quicksave_1"), None] {
    read_back::<GameSaveCommand>(&GameSaveArguments {
      name: name.map(String::from),
    });
    read_back::<GameLoadCommand>(&GameLoadArguments {
      name: name.map(String::from),
    });
  }

  read_back::<GameSavesDeleteCommand>(&GameSavesDeleteArguments {
    name: String::from("first light"),
  });

  for count in [Some(0), Some(50), Some(GameAlifeEventsReading::MOST_ROWS), None] {
    read_back::<GameAlifeEventsCommand>(&GameAlifeEventsArguments { count });
  }

  for count in [Some(1), Some(GamePatrolListRead::MAX_ROWS), None] {
    read_back::<GamePatrolListCommand>(&GamePatrolListArguments { count });
  }

  for (patrol, route) in [
    (Some("walk"), Some(PatrolRouteType::Stop)),
    (Some("walk"), Some(PatrolRouteType::Continue)),
    (Some("walk"), None),
    (None, None),
  ] {
    read_back::<GamePatrolWalkCommand>(&GamePatrolWalkArguments {
      id: 12,
      patrol: patrol.map(String::from),
      route,
    });
  }

  for owner in [Some(40), Some(CommandKind::MOST_WHOLE.unsigned_abs()), None] {
    read_back::<GameInventoryCommand>(&GameInventoryArguments { owner });
    read_back::<GameInventoryGiveCommand>(&GameInventoryGiveArguments {
      entity: String::from("wpn_ak74"),
      owner,
    });

    for replace in [false, true] {
      read_back::<GameInventoryLoadoutCommand>(&GameInventoryLoadoutArguments {
        loadout: String::from("rich"),
        owner,
        replace,
      });
    }

    read_back::<GameInventoryTakeCommand>(&GameInventoryTakeArguments { item: 12, owner });
    read_back::<GameInventoryTakeAllCommand>(&GameInventoryTakeAllArguments { holder: 30, owner });
    read_back::<GameInventoryPutCommand>(&GameInventoryPutArguments {
      holder: 30,
      item: 12,
      owner,
    });
    read_back::<GameInventoryDropCommand>(&GameInventoryDropArguments { item: 12, owner });
    read_back::<GameInventoryDropActiveCommand>(&GameInventoryDropActiveArguments { owner });
    read_back::<GameInventoryUseCommand>(&GameInventoryUseArguments { item: 12, owner });

    for place in ["primary", "pack"] {
      read_back::<GameInventoryMoveCommand>(&GameInventoryMoveArguments {
        item: 12,
        place: String::from(place),
        owner,
      });
    }

    for slot in ["primary", "none"] {
      read_back::<GameInventoryWieldCommand>(&GameInventoryWieldArguments {
        slot: String::from(slot),
        owner,
      });
    }

    for slot in [1, 4] {
      read_back::<GameInventoryQuickUseCommand>(&GameInventoryQuickUseArguments { slot, owner });

      for entity in ["bread", "none"] {
        read_back::<GameInventoryQuickSlotCommand>(&GameInventoryQuickSlotArguments {
          slot,
          entity: String::from(entity),
          owner,
        });
      }
    }
  }

  for target in [Some("7"), Some("off"), None] {
    read_back::<GameAttackCommand>(&GameAttackArguments {
      creature: 12,
      target: target.map(String::from),
    });
  }

  read_back::<GameSpawnCommand>(&GameSpawnArguments {
    entity: String::from("bloodsucker_normal"),
  });
  read_back::<GameTravelCommand>(&GameTravelArguments {
    level: String::from("hilltop"),
  });
  read_back::<GamePreloadCommand>(&GamePreloadArguments {
    level: String::from("hilltop"),
  });
  read_back::<GameWeaponCommand>(&CommandNoArguments {});
  read_back::<GameWeaponFireCommand>(&CommandNoArguments {});
  read_back::<GameWeaponReleaseCommand>(&CommandNoArguments {});
  read_back::<GameWeaponAimCommand>(&CommandNoArguments {});
  read_back::<GameWeaponLowerCommand>(&CommandNoArguments {});
  read_back::<GameWeaponReloadCommand>(&CommandNoArguments {});
  read_back::<GameWeaponSwitchCommand>(&CommandNoArguments {});
  read_back::<GameWeaponZoomInCommand>(&CommandNoArguments {});
  read_back::<GameWeaponZoomOutCommand>(&CommandNoArguments {});
  read_back::<GameWeaponAmmoCommand>(&CommandNoArguments {});
  read_back::<GameWeaponModeNextCommand>(&CommandNoArguments {});
  read_back::<GameWeaponModePrevCommand>(&CommandNoArguments {});
  read_back::<GameAlifeCommand>(&CommandNoArguments {});
  read_back::<GameAlifeStatusCommand>(&CommandNoArguments {});
  read_back::<GameQuitCommand>(&CommandNoArguments {});
  read_back::<GameStopCommand>(&CommandNoArguments {});
  read_back::<GameSavesCommand>(&CommandNoArguments {});
  read_back::<GameNoclipCommand>(&CommandNoArguments {});

  for forward in [Some(-3.5), None] {
    read_back::<GameLaunchCommand>(&GameLaunchArguments {
      creature: 12,
      up: 6.0,
      forward,
    });
  }

  for (forward, up) in [(Some(-3.5), Some(1.0)), (Some(2.0), None), (None, None)] {
    read_back::<GameKnockdownCommand>(&GameKnockdownArguments {
      creature: 12,
      forward,
      up,
    });
  }

  for creature in [Some(12), None] {
    read_back::<GameEffectApplyCommand>(&GameEffectApplyArguments {
      effect: String::from("medkit_health"),
      creature,
    });
    read_back::<GameEffectRemoveCommand>(&GameEffectRemoveArguments {
      effect: String::from("medkit_health"),
      creature,
    });
    read_back::<GameEffectClearCommand>(&GameEffectClearArguments { creature });
    read_back::<GameEffectEventsCommand>(&GameEffectEventsArguments {
      count: creature,
      creature,
    });
    read_back::<GameDamageEventsCommand>(&GameDamageEventsArguments {
      count: creature,
      creature,
    });
    read_back::<GameAttributeSetCommand>(&GameAttributeSetArguments {
      attribute: String::from("satiety"),
      value: 0.25,
      creature,
    });
  }

  read_back::<GameDamageTableCommand>(&GameDamageTableArguments {
    creature: Some(12),
    bone: Some(String::from("bip01_head")),
    power: Some(0.5),
    armor_piercing: Some(0.25),
  });
  read_back::<GameDamageTableCommand>(&GameDamageTableArguments::default());
  read_back::<GameHitCommand>(&GameHitArguments {
    creature: 12,
    damage_type: String::from("burn"),
    power: Some(0.5),
    bone: Some(String::from("bip01_head")),
    armor_piercing: Some(0.25),
    attacker: Some(7),
  });
  read_back::<GameStaggerCommand>(&GameStaggerArguments { creature: 12 });
  read_back::<GameExplodeCommand>(&GameExplodeArguments {
    entity: String::from("grenade_f1"),
    x: -3.5,
    y: 0.25,
    z: 12.0,
  });
  read_back::<GameThrowCommand>(&GameThrowArguments {
    entity: String::from("grenade_f1"),
    speed: Some(12.5),
  });
  read_back::<GameStatusCommand>(&CommandNoArguments {});
  read_back::<GameStateCheckCommand>(&CommandNoArguments {});
  read_back::<GameExportConfigsCommand>(&GameExportConfigsArguments {
    file: String::from("a folder/values.txt"),
  });
  read_back::<GameHooksCommand>(&CommandNoArguments {});
}
