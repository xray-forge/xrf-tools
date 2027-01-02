use xrf_collections::BTreeMap;
use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_config::ConfigFile;
use xrf_game_contract::fixtures::sound_fixtures::sound_names;
use xrf_game_definition::DefinitionLoader;
use xrf_game_expression::Select;
use xrf_game_simulation::{SquadDescription, SquadSize};

use crate::fixtures::combat_fixtures::{RIFLE_DEFINITIONS, RIFLE_HUD};
use crate::fixtures::definition_fixtures::{DAMAGE_TYPES, SOUNDS, read_definitions, read_level_contents};
use crate::fixtures::text_config_source::TextConfigSource;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;

fn read(files: Vec<DefinitionSource>, system: Option<&ConfigFile>) -> (GameDefinitions, Vec<String>) {
  let mut loader: DefinitionLoader = DefinitionLoader::new(GameDefinitions::list_kinds(), &[DefinitionLayer { files }])
    .with_others(sound_names(&SOUNDS));
  let definitions: GameDefinitions = GameDefinitions::read(&mut loader, system);

  (definitions, loader.finish().iter().map(ToString::to_string).collect())
}

/// Returns the text of each issue of `definitions`, in a file `game.ltx`.
fn list_issues(definitions: &str) -> Vec<String> {
  read(
    vec![DefinitionSource {
      path: String::from("game.ltx"),
      bytes: definitions.as_bytes().to_vec(),
    }],
    None,
  )
  .1
}

#[test]
fn warns_of_a_firearm_with_no_weapon_and_of_a_weapon_nobody_holds() {
  let armed: String = format!("{RIFLE_DEFINITIONS}{RIFLE_HUD}{DAMAGE_TYPES}");

  assert_eq!(list_issues(&armed), Vec::<String>::new());
  assert_eq!(
    list_issues(&armed.replace(
      "[entity.wpn_ak74]\nitem = wpn_ak74\nweapon = wpn_ak74\n",
      "[entity.wpn_ak47]\nitem = wpn_ak74\n[entity.wpn_ak74]\nweapon = wpn_ak74\n"
    )),
    [
      "game.ltx:1: warning: [entity.wpn_ak47]: is a firearm and names no weapon, so it does not fire",
      "game.ltx:3: warning: [entity.wpn_ak74]: names a gun and is no item with a magazine, so nobody uses it",
    ]
  );
}

#[test]
fn reads_input_actions_and_refuses_one_without_a_slot_that_goes_in_hand() {
  const SLOTS: &str = "[equip_type.pistol]\n[slot.sidearm]\norder = 1\ntakes = pistol\nis_drawn = true\n\
    [slot.pocket]\norder = 2\ntakes = pistol\n";
  let source = |text: &str| DefinitionSource {
    path: String::from("game.ltx"),
    bytes: format!("{SLOTS}{text}").into_bytes(),
  };
  let (definitions, issues) = read(vec![source("[input_action.draw_pistol]\nslots = sidearm\n")], None);

  assert_eq!(issues, Vec::<String>::new());
  assert_eq!(
    definitions
      .input_actions
      .iter()
      .map(|(name, action)| (name, action.slots[0].get_name()))
      .collect::<Vec<(&str, &str)>>(),
    [("draw_pistol", "sidearm")]
  );

  for name in ["draw-pistol", "1draw"] {
    let issues: Vec<String> = read(vec![source(&format!("[input_action.{name}]\nslots = sidearm\n"))], None).1;

    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(issues[0].contains("takes a name of lowercase letters"), "{issues:?}");
  }

  for (text, issue) in [
    ("", "is missing, so the action does nothing"),
    ("slots = sidearm, sidearm\n", "names 'sidearm' twice"),
    (
      "slots = sidearm, pocket\n",
      "names 'pocket', whose item is never in hand: the slot is not drawn",
    ),
  ] {
    let issues: Vec<String> = read(vec![source(&format!("[input_action.draw_pistol]\n{text}"))], None).1;

    assert_eq!(issues.len(), 1, "{issues:?}");
    assert!(
      issues[0].contains("failure: [input_action.draw_pistol]") && issues[0].ends_with(issue),
      "{issues:?}"
    );
  }
}

#[test]
fn warns_of_an_outfit_with_no_armor_and_of_an_armor_nobody_wears() {
  assert_eq!(
    list_issues(
      "[entity.vest]\nitem = vest\n[entity.coat]\narmor = coat\n\
       [item.vest]\ntype = outfit\nweight = 3\ncost = 1\n[armor.coat]\nbullets.hit_fraction = 1\n"
    ),
    [
      "game.ltx:1: warning: [entity.vest]: is an outfit or helmet and names no armor, so it protects from nothing",
      "game.ltx:3: warning: [entity.coat]: names an armor and is worn in no slot, so it protects nobody",
    ]
  );

  let carrier = |slot: &str| {
    format!(
      "[entity.carrier]\nitem = carrier\narmor = plates\n[item.carrier]\ntype = miscellaneous\nweight = 3\ncost = 1\n\
       equip_types = carrier\n[armor.plates]\nbullets.hit_fraction = 1\n[equip_type.carrier]\n[slot.chest]\n\
       order = 1\ntakes = carrier\n{slot}"
    )
  };

  assert_eq!(list_issues(&carrier("worn_share = full\n")), Vec::<String>::new());
  assert_eq!(
    list_issues(&carrier("")),
    ["game.ltx:1: warning: [entity.carrier]: names an armor and is worn in no slot, so it protects nobody"]
  );
}

#[test]
fn warns_of_immunities_with_no_health_and_of_a_creature_no_entity_is() {
  assert_eq!(
    list_issues(
      "[entity.boar]\ncreature = boar\n[hit_immunities.thick]\n[creature.boar]\ntype = monster\nimmunities = thick\n\
       [creature.crow]\ntype = critter\n"
    ),
    [
      "game.ltx:4: warning: [creature.boar]: names immunities and no health, so nothing harms it",
      "game.ltx:7: warning: [creature.crow]: is named by no entity, so nothing in the game is made with it",
    ]
  );
}

#[test]
fn warns_of_an_actor_and_of_a_loadout_without_an_inventory() {
  let actor: &str = "[creature.actor]\ntype = actor\n[creature_inventory.actor]\nmax_weight = 50\n[loadout.rich]\n";

  assert_eq!(
    list_issues(&format!(
      "[entity.actor]\ncreature = actor\n[entity.box]\nloadout = rich\n{actor}"
    )),
    [
      "game.ltx:1: warning: [entity.actor]: is an actor and names no inventory, so the player holds no items",
      "game.ltx:3: warning: [entity.box]: names a loadout and no inventory, so it starts with nothing",
    ]
  );
  assert_eq!(
    list_issues(&format!(
      "[entity.actor]\ncreature = actor\ninventory = actor\nloadout = rich\n{actor}"
    )),
    Vec::<String>::new()
  );
}

#[test]
fn tells_apart_entities_that_differ_by_a_dot_and_names_each_as_written() {
  assert_eq!(
    list_issues("[entity.my.vest]\n[entity.my_vest]\n"),
    Vec::<String>::new()
  );
  assert_eq!(
    list_issues("[entity.my.hero]\ncreature = hero\n[creature.hero]\ntype = actor\n"),
    ["game.ltx:1: warning: [entity.my.hero]: is an actor and names no inventory, so the player holds no items"]
  );
}

#[test]
fn warns_of_a_reward_that_is_no_item() {
  let rewards: &str = "rewards.items.door.item = door";
  let quest = |own: &str, all: &str| -> Vec<String> {
    list_issues(&format!(
      "[entity.door]\nis_solid = true\n[quest.errand]\nstarts.at_once = {{ to = done{own} }}\n{all}\n"
    ))
  };
  let warning: &str =
    "game.ltx:3: warning: [quest.errand]: rewards with 'door', an entity that is no item, so nothing is given";

  assert_eq!(quest("", rewards), [warning]);
  assert_eq!(quest(&format!(", {rewards}"), ""), [warning]);
}

#[test]
fn warns_of_a_condition_that_counts_an_entity_that_is_no_item() {
  assert_eq!(
    list_issues(
      "[entity.door]\nis_solid = true\n[fact.seen]\n\
       [rule.seen]\nif = item_count(actor, door) > 0\ndo = set_fact(seen)\n\
       [state_machine.quest]\ninitial = open\nautostart = true\n\
       states.open.transitions.done = { if = item_count(actor, door) > 0, to = done }\nstates.done.final = true\n"
    ),
    [
      "game.ltx:4: warning: [rule.seen]: counts 'door', an entity that is no item, so the count stays 0",
      "game.ltx:7: warning: [state_machine.quest]: counts 'door', an entity that is no item, so the count stays 0",
    ]
  );
}

#[test]
fn warns_of_an_action_whose_entity_is_no_such_thing() {
  assert_eq!(
    list_issues(
      "[entity.door]\nis_solid = true\n[fact.seen]\n\
       [rule.seen]\nif = fact.seen\n\
       do = give_item(actor, door), spawn(door), throw(door)\n\
       [state_machine.quest]\ninitial = open\nautostart = true\nstates.open.final = true\n\
       states.open.enter = explode(door, (0, 0, 0))\n"
    ),
    [
      "game.ltx:4: warning: [rule.seen]: gives 'door', an entity that is no item, so nothing is done",
      "game.ltx:4: warning: [rule.seen]: spawns 'door', an entity that is no monster or stalker, so nothing is done",
      "game.ltx:4: warning: [rule.seen]: throws 'door', an entity that is no projectile, so nothing is done",
      "game.ltx:7: warning: [state_machine.quest]: explodes 'door', an entity that has no explosion, so nothing is done",
    ]
  );
}

#[test]
fn fails_a_creature_naming_a_health_nothing_declares() {
  let (definitions, issues) = read(
    vec![DefinitionSource {
      path: String::from("creatures.ltx"),
      bytes: b"[entity.boar]\ncreature = boar\n[creature.boar]\ntype = monster\nhealth = boar\n".to_vec(),
    }],
    None,
  );

  assert!(definitions.creatures.healths.is_empty());
  assert_eq!(issues.len(), 1, "{issues:?}");
  assert!(issues[0].starts_with("creatures.ltx:5: "), "{issues:?}");
}

#[test]
fn tells_of_each_volume_that_no_level_has_with_the_closest_name() {
  let definitions: GameDefinitions = read_definitions(
    "\
[entity.space_restrictor]

[placement.jupiter.jup_yard]
entity = space_restrictor
position = 0, 0, 0
volume.shapes.1.radius = 1

[fact.seen]

[rule.seen]
if = in_volume(actor, Zat_Yard) or in_volume(actor, zat_yrad) or in_volume(actor, jup_yard)
do = set_fact(seen)

[state_machine.quest]
initial = open
autostart = true
states.open.transitions.done = { if = in_volume(actor, qqqqqqqqqqqq), to = done }
states.done.final = true
",
  );
  let (contents, issues): (LevelContents, Vec<String>) = read_level_contents(
    "[placement.zaton.zat_yard]\nentity = space_restrictor\nposition = 0, 0, 0\nvolume.shapes.1.radius = 1\n",
    "zaton",
    &definitions,
  );

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    definitions.list_unknown_volumes([&contents]),
    [
      "[rule.seen] asks for the volume 'zat_yrad', which no level has; did you mean 'zat_yard'?",
      "[state_machine.quest] asks for the volume 'qqqqqqqqqqqq', which no level has",
    ]
  );
}

#[test]
fn tells_of_each_named_object_that_nothing_is_with_the_closest_name() {
  let definitions: GameDefinitions = read_definitions(
    "\
[entity.stalker]

[entity.doctor]
custom_data = doctor.ltx

[fact.seen]

[rule.seen]
on = death
if = event.subject == object.zat_guide or event.killer == object.doctor or is_alive(object.zat_gide)
do = set_fact(seen)

[quest.talk]
starts.at_once = { to = go }

[quest.talk.states]
go.target = object.qqqqqqqqqqqq
go.transitions.seen = { if = fact.seen, to = done }
",
  );
  let (contents, issues): (LevelContents, Vec<String>) = read_level_contents(
    "[placement.zaton.guide]\nentity = stalker\nposition = 0, 0, 0\nstory_id = zat_guide\n",
    "zaton",
    &definitions,
  );
  let configs: TextConfigSource = TextConfigSource::new("", &[("doctor.ltx", "[story_object]\nstory_id = doctor\n")]);

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(
    definitions.list_unknown_objects([&contents], &configs),
    [
      "[quest.talk] names 'object.qqqqqqqqqqqq', which no object is",
      "[rule.seen] names 'object.zat_gide', which no object is; did you mean 'object.zat_guide'?",
    ]
  );
}

#[test]
fn tells_of_each_squad_without_an_entity_and_of_each_member_that_is_no_creature() {
  let definitions: GameDefinitions = read_definitions(
    "[entity.patrol_1_5]\n[entity.crate]\n[entity.bandit_1_5]\ncreature = bandit\n[creature.bandit]\ntype = stalker\n",
  );
  let squad = |section: &str, members: [&str; 2], random: &str| -> (String, SquadDescription) {
    (
      String::from(section),
      SquadDescription {
        section: String::from(section),
        faction: String::from("bandit"),
        members: members.map(String::from).to_vec(),
        random_members: vec![String::from(random)],
        size: SquadSize::default(),
        spawn_point: Select { cases: Vec::new() },
        target: None,
        behaviour: String::from("bandit"),
        always_walk: false,
        always_arrived: false,
      },
    )
  };
  let squads: BTreeMap<String, SquadDescription> = BTreeMap::from([
    squad("patrol_1.5", ["bandit_1.5", "crate"], "lost"),
    squad("raid", ["bandit_1.5", "crate"], "bandit_1.5"),
  ]);

  assert_eq!(
    definitions.list_idle_squads(&squads),
    [
      "squad [raid] has no entity, so it is never updated offline",
      "squad member [crate] has no entity that is a creature, so it does nothing",
      "squad member [lost] has no entity that is a creature, so it does nothing",
    ]
  );
}

#[test]
fn warns_of_a_weapon_on_another_item_and_of_ammo_with_only_its_item_or_its_rounds() {
  let armed: String = format!("{RIFLE_DEFINITIONS}{RIFLE_HUD}{DAMAGE_TYPES}");
  let bread: &str = "[item.bread]\ntype = consumable\nweight = 0.3\ncost = 1\n";

  assert_eq!(
    list_issues(&format!(
      "[entity.club]\nitem = bread\nweapon = wpn_ak74\n{armed}{bread}"
    )),
    ["game.ltx:1: warning: [entity.club]: names a gun and is no item with a magazine, so nobody uses it"]
  );
  assert_eq!(
    list_issues(
      "[entity.shells]\nitem = shells\n[entity.powder]\nammo = shells\n\
       [item.shells]\ntype = ammo\nweight = 1\ncost = 1\nbox_size = 10\n[ammo.shells]\n"
    ),
    [
      "game.ltx:1: warning: [entity.shells]: is ammo and names no rounds, so no weapon takes it",
      "game.ltx:3: warning: [entity.powder]: names rounds and is no ammo, so nobody carries a box of them",
      "game.ltx:10: warning: [ammo.shells]: names no damage type, so its bullets hurt nobody",
    ]
  );
}

#[test]
fn refuses_the_definitions_of_models_outside_their_directory() {
  assert_eq!(
    list_issues("[model.plank]\nsource = models\\plank.glb\n"),
    ["game.ltx:1: failure: [model.plank]: is read with the models: put it in a file under definitions\\models\\"]
  );
}

#[test]
fn refuses_the_settings_of_sounds_outside_their_directory() {
  assert_eq!(
    list_issues("[sound_rule.ak74]\ndirectory = weapons\\ak74\n\n[sound_preset.gunshot]\n"),
    [
      "game.ltx:1: failure: [sound_rule.ak74]: is read with the sounds: put it in a file under definitions\\sounds\\",
      "game.ltx:4: failure: [sound_preset.gunshot]: is read with the sounds: put it in a file under definitions\\sounds\\",
    ]
  );
}
