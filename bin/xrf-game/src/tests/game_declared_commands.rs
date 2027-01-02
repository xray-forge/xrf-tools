use xrf_game_command::CommandAvailability;

use crate::tests::fixtures::console;

const DECLARED: [(&str, CommandAvailability); 126] = [
  ("action add_fact", CommandAvailability::Development),
  ("action apply_effect", CommandAvailability::Development),
  ("action attack", CommandAvailability::Development),
  ("action cancel_event", CommandAvailability::Development),
  ("action clear_effects", CommandAvailability::Development),
  ("action emit_event", CommandAvailability::Development),
  ("action enter_state", CommandAvailability::Development),
  ("action explode", CommandAvailability::Development),
  ("action give_item", CommandAvailability::Development),
  ("action give_loadout", CommandAvailability::Development),
  ("action give_money", CommandAvailability::Development),
  ("action hit", CommandAvailability::Development),
  ("action increment_fact", CommandAvailability::Development),
  ("action knock_down", CommandAvailability::Development),
  ("action launch", CommandAvailability::Development),
  ("action remove_effect", CommandAvailability::Development),
  ("action resurrect", CommandAvailability::Development),
  ("action set_attribute", CommandAvailability::Development),
  ("action set_fact", CommandAvailability::Development),
  ("action set_health", CommandAvailability::Development),
  ("action spawn", CommandAvailability::Development),
  ("action stagger", CommandAvailability::Development),
  ("action start_quest", CommandAvailability::Development),
  ("action start_state_machine", CommandAvailability::Development),
  ("action stop_attack", CommandAvailability::Development),
  ("action stop_patrol", CommandAvailability::Development),
  ("action take_money", CommandAvailability::Development),
  ("action throw", CommandAvailability::Development),
  ("action walk_patrol", CommandAvailability::Development),
  ("alife", CommandAvailability::Development),
  ("alife events", CommandAvailability::Development),
  ("alife status", CommandAvailability::Development),
  ("bind", CommandAvailability::Release),
  ("camera free", CommandAvailability::Development),
  ("camera goto", CommandAvailability::Development),
  ("camera pose", CommandAvailability::Development),
  ("crash", CommandAvailability::Development),
  ("damage events", CommandAvailability::Development),
  ("damage table", CommandAvailability::Development),
  ("draw", CommandAvailability::Development),
  ("effects events", CommandAvailability::Development),
  ("effects status", CommandAvailability::Development),
  ("export_configs", CommandAvailability::Development),
  ("facts list", CommandAvailability::Development),
  ("facts test", CommandAvailability::Development),
  ("find", CommandAvailability::Development),
  ("freeze", CommandAvailability::Development),
  ("handlers", CommandAvailability::Development),
  ("help", CommandAvailability::Release),
  ("hooks", CommandAvailability::Development),
  ("hud", CommandAvailability::Release),
  ("inspect", CommandAvailability::Development),
  ("inventory", CommandAvailability::Development),
  ("inventory drop", CommandAvailability::Development),
  ("inventory drop_active", CommandAvailability::Development),
  ("inventory move", CommandAvailability::Development),
  ("inventory put", CommandAvailability::Development),
  ("inventory quick_slot", CommandAvailability::Development),
  ("inventory quick_use", CommandAvailability::Development),
  ("inventory slots", CommandAvailability::Development),
  ("inventory take", CommandAvailability::Development),
  ("inventory take_all", CommandAvailability::Development),
  ("inventory use", CommandAvailability::Development),
  ("inventory wield", CommandAvailability::Development),
  ("load", CommandAvailability::Release),
  ("log level", CommandAvailability::Development),
  ("logic events", CommandAvailability::Development),
  ("logic quests", CommandAvailability::Development),
  ("logic rule", CommandAvailability::Development),
  ("logic rules", CommandAvailability::Development),
  ("logic state_machine", CommandAvailability::Development),
  ("logic state_machines", CommandAvailability::Development),
  ("logic stats", CommandAvailability::Development),
  ("logic trace", CommandAvailability::Development),
  ("lose_gpu", CommandAvailability::Development),
  ("menu", CommandAvailability::Release),
  ("music", CommandAvailability::Development),
  ("music list", CommandAvailability::Development),
  ("music set", CommandAvailability::Development),
  ("noclip", CommandAvailability::Development),
  ("panel", CommandAvailability::Development),
  ("patrol list", CommandAvailability::Development),
  ("pause", CommandAvailability::Release),
  ("preload", CommandAvailability::Development),
  ("quit", CommandAvailability::Release),
  ("relations faction", CommandAvailability::Development),
  ("relations object", CommandAvailability::Development),
  ("relations species", CommandAvailability::Development),
  ("rules", CommandAvailability::Release),
  ("rules difficulty", CommandAvailability::Release),
  ("save", CommandAvailability::Release),
  ("saves", CommandAvailability::Release),
  ("saves delete", CommandAvailability::Release),
  ("screenshot", CommandAvailability::Release),
  ("settings list", CommandAvailability::Release),
  ("settings save", CommandAvailability::Release),
  ("start", CommandAvailability::Release),
  ("state_check", CommandAvailability::Development),
  ("status", CommandAvailability::Development),
  ("step", CommandAvailability::Development),
  ("stop", CommandAvailability::Release),
  ("time", CommandAvailability::Development),
  ("time factor", CommandAvailability::Development),
  ("timings frame", CommandAvailability::Development),
  ("timings main", CommandAvailability::Development),
  ("timings tick", CommandAvailability::Development),
  ("tools", CommandAvailability::Development),
  ("travel", CommandAvailability::Development),
  ("view debug", CommandAvailability::Development),
  ("weapon", CommandAvailability::Development),
  ("weapon aim", CommandAvailability::Development),
  ("weapon ammo", CommandAvailability::Development),
  ("weapon fire", CommandAvailability::Development),
  ("weapon lower", CommandAvailability::Development),
  ("weapon mode_next", CommandAvailability::Development),
  ("weapon mode_prev", CommandAvailability::Development),
  ("weapon release", CommandAvailability::Development),
  ("weapon reload", CommandAvailability::Development),
  ("weapon switch", CommandAvailability::Development),
  ("weapon zoom_in", CommandAvailability::Development),
  ("weapon zoom_out", CommandAvailability::Development),
  ("weather", CommandAvailability::Development),
  ("weather fx", CommandAvailability::Development),
  ("weather list", CommandAvailability::Development),
  ("weather set", CommandAvailability::Development),
  ("window_input", CommandAvailability::Release),
];

#[test]
fn declares_every_registered_command_with_the_availability_it_states() {
  let registered: Vec<(String, CommandAvailability)> = console()
    .list_infos()
    .into_iter()
    .map(|info| (info.signature.format_name(), info.signature.availability))
    .collect();
  let declared: Vec<(String, CommandAvailability)> = DECLARED
    .into_iter()
    .map(|(name, availability)| (String::from(name), availability))
    .collect();

  assert_eq!(registered, declared);
}

/// The tools expose no command, so the assembled console exposes only `camera pose`.
#[test]
fn registers_each_exposed_command_with_the_call_its_declaration_names_by_its_own_system() {
  let exposed: Vec<String> = console()
    .list_infos()
    .into_iter()
    .filter_map(|info| {
      info
        .signature
        .exposure
        .map(|exposure| format!("{} as {}", info.signature.format_name(), exposure.call))
    })
    .collect();

  assert_eq!(exposed, ["camera pose as pose"]);
}
