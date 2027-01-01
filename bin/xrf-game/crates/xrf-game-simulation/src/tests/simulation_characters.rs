//! Choice of traders' characters, on both engines.

use std::sync::{Arc, LazyLock};

use xrf_character::{CharacterFileKind, CharacterFinding, Characters};
use xrf_collections::BTreeSet;
use xrf_engine_target::XrayEngine;
use xrf_error::{XrfError, XrfResult};
use xrf_game_contract::{CreatureType, CreatureTypes};
use xrf_game_objects::{EntityName, ObjectId, ObjectRecord, ObjectRegistry, ObjectSwitching, ObjectTrader};
use xrf_math::glam::Vec3;
use xrf_random::RandomStream;

use crate::character::character_hooks::{CharacterChooser, CharacterHooks};
use crate::character::character_pick::CharacterPick;
use crate::character::simulation_characters::SimulationCharacters;

static CREATURE_TYPES: LazyLock<CreatureTypes> =
  LazyLock::new(|| CreatureTypes::new([(EntityName::new("sim_stalker"), CreatureType::Stalker)]));

const CHARACTERS: &str = r#"<xml>
  <specific_character id="story" no_random="1">
    <class>novice</class><visual>actors\story</visual><rank>100</rank><reputation>0</reputation>
  </specific_character>
  <specific_character id="novice_a">
    <class>novice</class><visual>actors\novice_a</visual><rank min="10" max="20"/><reputation>5</reputation>
  </specific_character>
  <specific_character id="novice_b"><class>novice</class><rank>10</rank><reputation>5</reputation></specific_character>
  <specific_character id="novice_default" team_default="1">
    <class>novice</class><rank>10</rank><reputation>5</reputation>
  </specific_character>
  <specific_character id="loner_a"><class>loner</class><rank>10</rank><reputation>0</reputation></specific_character>
</xml>"#;

const PROFILES: &str = r#"<xml>
  <character id="pinned"><specific_character>story</specific_character></character>
  <character id="novice"><class>novice</class></character>
  <character id="loner"><class>loner</class></character>
  <character id="ranked"><class>novice</class><rank>10</rank></character>
</xml>"#;

fn characters() -> Characters {
  let mut characters: Characters = Characters::default();
  let mut no_include = |path: &str| -> XrfResult<Vec<u8>> { Err(XrfError::not_found(path)) };
  let findings: Vec<CharacterFinding> = [
    ("character_desc.xml", CHARACTERS, CharacterFileKind::Characters),
    ("npc_profile.xml", PROFILES, CharacterFileKind::Profiles),
  ]
  .into_iter()
  .flat_map(|(path, source, kind)| characters.read_bytes(path, source.as_bytes(), kind, &mut no_include))
  .collect();

  assert!(findings.is_empty(), "{findings:?}");

  characters
}

fn create_trader(objects: &mut ObjectRegistry, profile: &str, rank: Option<i32>) -> ObjectId {
  let id: ObjectId = objects
    .create(
      ObjectRecord {
        entity: EntityName::new("sim_stalker"),
        name: String::new(),
        position: Vec3::ZERO,
        direction: Vec3::ZERO,
        game_vertex: None,
        placement: None,
        story_id: None,
        switching: ObjectSwitching::ByDistance,
        is_level_scoped: false,
      },
      None,
    )
    .expect("an id");

  objects.set_trader(
    id,
    ObjectTrader {
      profile: String::from(profile),
      character: None,
      rank,
      reputation: None,
      is_infinite_ammo: false,
    },
  );

  id
}

fn hooks() -> CharacterHooks {
  CharacterHooks::default()
}

fn pick(profile: &str, count: usize, engine: XrayEngine, seed: u64) -> Vec<Option<String>> {
  let characters: Characters = characters();
  let hooks: CharacterHooks = hooks();
  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine,
    seed,
  };
  let mut objects: ObjectRegistry = ObjectRegistry::default();

  (0..count)
    .map(|_| {
      let id: ObjectId = create_trader(&mut objects, profile, None);
      let _ = picker.pick(&mut objects, id);

      objects
        .get_traders()
        .get(id)
        .and_then(|trader| trader.character.clone())
    })
    .collect()
}

fn some(id: &str) -> Option<String> {
  Some(String::from(id))
}

#[test]
fn gives_a_pinned_profile_its_character_with_its_rank_and_counts_it_used() {
  let characters: Characters = characters();
  let hooks: CharacterHooks = hooks();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = create_trader(&mut objects, "pinned", None);
  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 7,
  };

  assert_eq!(picker.pick(&mut objects, id), Ok(()));

  let trader: &ObjectTrader = objects.get_traders().get(id).expect("the row");

  assert_eq!(trader.character.as_deref(), Some("story"));
  assert_eq!(trader.rank, Some(100));
  assert_eq!(trader.reputation, Some(0));
  assert_eq!(objects.get_used_characters(), &BTreeSet::from([String::from("story")]));
}

#[test]
fn tells_of_a_trader_whose_spawn_names_an_undeclared_character() {
  let characters: Characters = characters();
  let hooks: CharacterHooks = hooks();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = create_trader(&mut objects, "pinned", None);
  let trader: ObjectTrader = objects.get_traders().get(id).expect("the row").clone();

  assert!(objects.set_trader(
    id,
    ObjectTrader {
      character: some("stroy"),
      ..trader
    }
  ));

  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 7,
  };

  assert_eq!(
    picker.pick_all(&mut objects),
    [format!(
      "Trader {id} names character 'stroy', which no character file declares"
    )]
  );
}

#[test]
fn picks_by_class_among_the_unused_then_falls_back_to_a_team_default_one() {
  let picked: Vec<Option<String>> = pick("novice", 4, XrayEngine::Extended, 3);
  let first: BTreeSet<Option<String>> = picked[..3].iter().cloned().collect();

  // `no_random` excludes `story`, the class excludes `loner_a`, and each choice skips the ones already used.
  assert_eq!(
    first,
    BTreeSet::from([some("novice_a"), some("novice_b"), some("novice_default")])
  );
  // When the class has no unused character left, the `team_default` one is assigned again.
  assert_eq!(picked[3], some("novice_default"));
}

#[test]
fn picks_the_same_under_the_same_seed_and_otherwise_under_another() {
  let first: Vec<Option<String>> = pick("novice", 3, XrayEngine::Extended, 11);

  assert_eq!(first, pick("novice", 3, XrayEngine::Extended, 11));
  assert!((0..20).any(|seed| pick("novice", 3, XrayEngine::Extended, seed) != first));
}

#[test]
fn spends_a_class_without_a_fallback_by_each_engines_rule() {
  // Both engines draw from the matches while there are any: the extended engine because this class has no
  // `team_default` character, and vanilla because it takes matches first.
  assert_eq!(pick("loner", 2, XrayEngine::Extended, 1), [some("loner_a"), None]);
  assert_eq!(pick("loner", 2, XrayEngine::Vanilla, 1), [some("loner_a"), None]);
}

#[test]
fn matches_a_profiles_rank_only_on_vanilla() {
  // The extended engine never sets the rank that is compared, so only the fallback is left.
  for seed in 0..10 {
    assert_eq!(pick("ranked", 1, XrayEngine::Extended, seed), [some("novice_default")]);
  }

  // Vanilla compares single ranks only: the range of `novice_a` counts as no rank.
  let picked: BTreeSet<Option<String>> = (0..20)
    .flat_map(|seed| pick("ranked", 1, XrayEngine::Vanilla, seed))
    .collect();

  assert_eq!(picked, BTreeSet::from([some("novice_b"), some("novice_default")]));
}

#[test]
fn draws_the_rank_from_the_characters_range_unless_the_spawn_gives_one() {
  let characters: Characters = characters();
  let mut hooks: CharacterHooks = hooks();

  hooks
    .choose_character
    .replace(Arc::new(|_: &CharacterPick<'_>, _: &mut RandomStream| some("novice_a")) as Arc<CharacterChooser>);

  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let drawn: Vec<ObjectId> = (0..20).map(|_| create_trader(&mut objects, "novice", None)).collect();
  let given: ObjectId = create_trader(&mut objects, "novice", Some(42));
  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 5,
  };

  assert!(picker.pick_all(&mut objects).is_empty());

  let ranks: BTreeSet<i32> = drawn
    .iter()
    .filter_map(|id| objects.get_traders().get(*id).and_then(|trader| trader.rank))
    .collect();

  // From 10 to 19, as `CRandom::randI(min, max)` excludes the greatest.
  assert!(ranks.iter().all(|rank| (10..20).contains(rank)), "{ranks:?}");
  assert!(ranks.len() > 1, "{ranks:?}");
  assert_eq!(
    objects.get_traders().get(given).and_then(|trader| trader.rank),
    Some(42)
  );
  // The replaced chooser gives every trader `novice_a`.
  assert_eq!(objects.get_used_characters().len(), 1);
}

#[test]
fn keeps_a_character_the_spawn_names_without_counting_it() {
  let characters: Characters = characters();
  let hooks: CharacterHooks = hooks();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = create_trader(&mut objects, "novice", None);

  objects.set_trader(
    id,
    ObjectTrader {
      profile: String::from("novice"),
      character: some("novice_b"),
      rank: None,
      reputation: None,
      is_infinite_ammo: false,
    },
  );

  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 0,
  };

  assert!(picker.pick_all(&mut objects).is_empty());
  assert_eq!(
    objects
      .get_traders()
      .get(id)
      .and_then(|trader| trader.character.as_deref()),
    Some("novice_b")
  );
  assert!(objects.get_used_characters().is_empty());
}

#[test]
fn says_why_a_trader_picks_nothing() {
  let characters: Characters = characters();
  let hooks: CharacterHooks = hooks();
  let mut objects: ObjectRegistry = ObjectRegistry::default();
  let id: ObjectId = create_trader(&mut objects, "nobody", None);
  let picker: SimulationCharacters<'_> = SimulationCharacters {
    characters: &characters,
    hooks: &hooks,
    creature_types: &CREATURE_TYPES,
    engine: XrayEngine::Extended,
    seed: 0,
  };
  let issues: Vec<String> = picker.pick_all(&mut objects);

  assert_eq!(issues.len(), 1);
  assert!(issues[0].contains("'nobody'"), "{issues:?}");
  assert_eq!(
    objects
      .get_traders()
      .get(id)
      .and_then(|trader| trader.character.clone()),
    None
  );
}
