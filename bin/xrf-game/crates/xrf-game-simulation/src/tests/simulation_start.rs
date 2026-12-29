use std::sync::LazyLock;

use xray_spawn::ClsId;
use xrf_character::Characters;
use xrf_engine_target::XrayEngine;
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_facts::{FactDefinitions, FactValues, WorldFacts};
use xrf_game_graph::{GamePatrols, GraphVertexId, LevelId, WorldGraph};
use xrf_game_objects::{ObjectId, ObjectRecord, ObjectRegistry, ObjectScheduleKind, ObjectSwitching};
use xrf_math::glam::Vec3;

use crate::character::character_hooks::CharacterHooks;
use crate::character::simulation_characters::SimulationCharacters;
use crate::config::simulation_config::SimulationConfig;
use crate::config::simulation_config_parts::SimulationConfigParts;
use crate::smart::smart_spawn::SmartSpawn;
use crate::start::ring_formation::RingFormation;
use crate::start::simulation_start::SimulationStart;
use crate::start::simulation_start_report::SimulationStartReport;
use crate::tests::config_source::TextSource;

static CREATURE_TYPES: LazyLock<CreatureTypes> = LazyLock::new(|| {
  CreatureTypes::new(["sim_a", "sim_b", "boss"].map(|section| (String::from(section), CreatureType::Stalker)))
});

const SYSTEM: &str = concat!(
  "[stalker_novice]\nclass = ON_OFF_S\nfaction = stalker\nnpc_random = sim_a, sim_b, sim_b\nnpc_in_squad = 2, 3\n",
  "[story_squad]\nclass = ON_OFF_S\nfaction = bandit\nnpc = boss, sim_a\nspawn_point = absent_patrol\n",
  "[sim_a]\nclass = AI_STL_S\n[sim_b]\nclass = AI_STL_S\n[boss]\nclass = AI_STL_S\n",
  "[dog_squad]\nclass = ON_OFF_S\nfaction = monster\nnpc = dog_weak\n",
  "[dog_weak]\nclass = SM_P_DOG\nvisual = monsters\\dog\\dog_weak.ogf\n",
);

fn smart(name: &str, x: f32) -> ObjectRecord {
  ObjectRecord {
    section: String::from("smart_terrain"),
    name: String::from(name),
    class: ClsId::SmrtTrrn,
    position: Vec3::new(x, 0.0, 0.0),
    direction: Vec3::Z,
    game_vertex: Some(GraphVertexId::of_index(3)),
    placement: None,
    story_id: None,
    switching: ObjectSwitching::AlwaysOnline,
  }
}

fn config(start: &str) -> SimulationConfig {
  let smarts: Vec<SmartSpawn> = ["zat_base", "zat_sim_1"]
    .iter()
    .map(|name| SmartSpawn {
      name: String::from(*name),
      custom_data: String::from("[smart_terrain]\n"),
    })
    .collect();

  SimulationConfig::read(SimulationConfigParts {
    configs: &TextSource::new(
      SYSTEM,
      &[
        ("misc\\simulation.ltx", start),
        ("misc\\squad_behaviours.ltx", ""),
        ("misc\\simulation_objects_props.ltx", ""),
      ],
    ),
    facts: &FactDefinitions::default(),
    levels: &[String::from("shore")],
    smarts: &smarts,
  })
}

fn no_characters<'a>(characters: &'a Characters, hooks: &'a CharacterHooks) -> SimulationCharacters<'a> {
  SimulationCharacters {
    characters,
    hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 0,
  }
}

struct Started {
  objects: ObjectRegistry,
  report: SimulationStartReport,
}

fn start(config: &SimulationConfig, seed: u64) -> Started {
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  objects.create(smart("zat_base", 10.0), Some(LevelId::new(0, "shore")));
  objects.create(smart("zat_sim_1", 50.0), Some(LevelId::new(0, "shore")));

  let hooks: CharacterHooks = CharacterHooks::default();
  let characters: Characters = Characters::default();
  let report: SimulationStartReport = SimulationStart {
    config,
    graph: &WorldGraph::default(),
    patrols: &GamePatrols::default(),
    facts: FactValues::new(&FactDefinitions::default(), &WorldFacts::default()),
    characters: &no_characters(&characters, &hooks),
    seed,
  }
  .create(&mut objects, &mut |_, _| Vec::new());

  Started { objects, report }
}

#[test]
fn creates_each_start_squad_then_its_members_at_its_smart_and_assigns_it() {
  let config: SimulationConfig = config("[start_position_shore]\nstalker_novice = zat_sim_1\n");
  let Started { objects, report } = start(&config, 7);
  let members: Vec<ObjectId> = objects.get_group_members(ObjectId::of_index(2)).to_vec();

  assert_eq!(report.squads, 1);
  assert!((2..=3).contains(&members.len()), "{members:?}");
  assert_eq!(report.members, members.len());
  // The squad takes the next id, and its members the ones after it.
  assert_eq!(members[0], ObjectId::of_index(3));

  let squad: &ObjectRecord = objects.get_records().get(ObjectId::of_index(2)).expect("the squad");

  assert_eq!(squad.name, "stalker_novice0002");
  assert_eq!(squad.class, ClsId::OnOffS);
  assert_eq!(squad.switching, ObjectSwitching::Group);
  assert_eq!(squad.position, Vec3::new(50.0, 0.0, 0.0));
  assert_eq!(squad.game_vertex, Some(GraphVertexId::of_index(3)));
  assert_eq!(
    objects
      .get_groups()
      .get(ObjectId::of_index(2))
      .and_then(|group| group.smart),
    Some(ObjectId::of_index(1))
  );
  assert_eq!(
    objects.get_schedules().get(ObjectId::of_index(2)).map(|row| row.kind),
    Some(ObjectScheduleKind::Group)
  );

  let ring: RingFormation = RingFormation { count: members.len() };

  for (index, member) in members.into_iter().enumerate() {
    let record: &ObjectRecord = objects.get_records().get(member).expect("the member");

    assert!(record.section == "sim_a" || record.section == "sim_b");
    assert_eq!(record.switching, ObjectSwitching::ByDistance);
    // Members stand around the squad's point, on its game vertex and level node.
    assert_eq!(record.position, squad.position + ring.get_offset(index));
    assert_eq!(record.game_vertex, squad.game_vertex);
    assert_eq!(objects.get_creatures().get(member).map(|row| row.health), Some(1.0));
    assert_eq!(
      objects.get_members().get(member).map(|row| row.group),
      Some(ObjectId::of_index(2))
    );
    assert!(!objects.needs_update(member));
  }
}

#[test]
fn reads_the_start_from_xrf_engines_place_where_misc_holds_none() {
  let smarts: Vec<SmartSpawn> = vec![SmartSpawn {
    name: String::from("zat_sim_1"),
    custom_data: String::from("[smart_terrain]\n"),
  }];
  let config: SimulationConfig = SimulationConfig::read(SimulationConfigParts {
    configs: &TextSource::new(
      SYSTEM,
      &[
        (
          "managers\\simulation\\simulation.ltx",
          "[start_position_shore]\nstalker_novice = zat_sim_1\n",
        ),
        (
          "managers\\simulation\\squad_behaviours.ltx",
          "[stalker]\nresource = 2\n",
        ),
        ("managers\\simulation\\simulation_objects_props.ltx", ""),
      ],
    ),
    facts: &FactDefinitions::default(),
    levels: &[String::from("shore")],
    smarts: &smarts,
  });

  assert_eq!(config.get_start().len(), 1);
  assert_eq!(config.count_behaviours(), 1);
  assert!(config.get_issues().is_empty(), "{:?}", config.get_issues());
}

#[test]
fn draws_the_same_members_for_the_same_seed_and_others_for_another() {
  let config: SimulationConfig = config("[start_position_shore]\nstalker_novice = zat_base, zat_sim_1\n");
  let sections = |objects: &ObjectRegistry| -> Vec<String> {
    objects
      .get_records()
      .iter()
      .map(|(_, record)| record.section.clone())
      .collect()
  };
  let first: Vec<String> = sections(&start(&config, 11).objects);

  assert_eq!(first, sections(&start(&config, 11).objects));
  assert!((0..20).any(|seed| sections(&start(&config, seed).objects) != first));
}

#[test]
fn creates_fixed_members_once_and_puts_a_squad_spawning_at_a_missing_patrol_at_its_smart() {
  let config: SimulationConfig = config("[start_position_shore]\nstory_squad = zat_base\n");
  let Started { objects, report } = start(&config, 1);
  let members: Vec<String> = objects
    .get_group_members(ObjectId::of_index(2))
    .iter()
    .filter_map(|id| objects.get_records().get(*id).map(|record| record.section.clone()))
    .collect();

  assert_eq!(members, vec!["boss", "sim_a"]);
  assert_eq!(
    objects
      .get_records()
      .get(ObjectId::of_index(3))
      .map(|record| record.position),
    Some(Vec3::new(10.0, 0.0, 0.0) + RingFormation { count: 2 }.get_offset(0))
  );
  assert!(
    report.issues.iter().any(|issue| issue.contains("absent_patrol")),
    "{:?}",
    report.issues
  );
}

#[test]
fn dresses_a_created_member_in_its_sections_visual() {
  let config: SimulationConfig = config("[start_position_shore]\ndog_squad = zat_base\n");
  let Started { objects, .. } = start(&config, 1);
  let worn: Vec<(String, String)> = objects
    .get_visuals()
    .iter()
    .filter_map(|(id, visual)| Some((objects.get_records().get(id)?.section.clone(), visual.name.to_string())))
    .collect();

  assert_eq!(
    worn,
    vec![(String::from("dog_weak"), String::from("monsters\\dog\\dog_weak"))]
  );
}

#[test]
fn makes_each_member_as_it_is_created_before_the_next_takes_an_id() {
  let config: SimulationConfig = config("[start_position_shore]\nstory_squad = zat_base\n");
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  objects.create(smart("zat_base", 10.0), Some(LevelId::new(0, "shore")));
  objects.create(smart("zat_sim_1", 50.0), Some(LevelId::new(0, "shore")));

  let hooks: CharacterHooks = CharacterHooks::default();
  let characters: Characters = Characters::default();
  let mut made: Vec<ObjectId> = Vec::new();
  // Like the game's supplies, it creates an object that takes the next id, and returns an issue.
  let mut supply = |objects: &mut ObjectRegistry, member: ObjectId| -> Vec<String> {
    made.push(member);
    objects.create(smart("supply", 0.0), Some(LevelId::new(0, "shore")));

    vec![String::from("is made with no PDA")]
  };
  let report: SimulationStartReport = SimulationStart {
    config: &config,
    graph: &WorldGraph::default(),
    patrols: &GamePatrols::default(),
    facts: FactValues::new(&FactDefinitions::default(), &WorldFacts::default()),
    characters: &no_characters(&characters, &hooks),
    seed: 0,
  }
  .create(&mut objects, &mut supply);

  // Squad 2, then each member followed by the object created for it: boss 3 and its 4, `sim_a` 5 and its 6.
  assert_eq!(made, [ObjectId::of_index(3), ObjectId::of_index(5)]);
  assert_eq!(
    objects.get_group_members(ObjectId::of_index(2)),
    [ObjectId::of_index(3), ObjectId::of_index(5)]
  );
  assert!(
    report
      .issues
      .iter()
      .any(|issue| issue == "Squad [story_squad]'s member [boss]: is made with no PDA"),
    "{:?}",
    report.issues
  );
}

#[test]
fn reports_a_start_squad_whose_smart_the_spawn_lacks() {
  let config: SimulationConfig = config("[start_position_shore]\nstalker_novice = zat_base\n");
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let hooks: CharacterHooks = CharacterHooks::default();
  let characters: Characters = Characters::default();
  let report: SimulationStartReport = SimulationStart {
    config: &config,
    graph: &WorldGraph::default(),
    patrols: &GamePatrols::default(),
    facts: FactValues::new(&FactDefinitions::default(), &WorldFacts::default()),
    characters: &no_characters(&characters, &hooks),
    seed: 0,
  }
  .create(&mut objects, &mut |_, _| Vec::new());

  assert_eq!(report.squads, 0);
  assert!(objects.get_records().is_empty());
  assert!(report.issues[0].contains("'zat_base'"), "{:?}", report.issues);
}
