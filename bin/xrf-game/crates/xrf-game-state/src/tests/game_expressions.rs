//! Conditions that call the game's functions.

use std::sync::Arc;

use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{DefinitionKinds, DefinitionLoader};
use xrf_game_expression::{
  Condition, ConditionReport, ConditionTermValue, ExpressionContext, ExpressionError, ExpressionField,
  ExpressionFieldEntry, ExpressionFieldValue, ExpressionScope,
};
use xrf_game_facts::{FactDefinition, FactDefinitions};
use xrf_game_objects::{ObjectId, StoryId};
use xrf_game_script::{GameAction, GameExpressionFunctions, GameObjectApi, SetHealthAction};
use xrf_random::RandomAddress;

use crate::fixtures::combat_fixtures::{add_shooter, arm, armed_state};
use crate::fixtures::fixture_states::static_data_mut;
use crate::spawn::entity::entity_definition::EntityDefinition;
use crate::state::game_state::GameState;

/// A stalker that holds one rifle, in a game with the fact `guide` that holds an object.
fn game() -> (GameState, ObjectId) {
  let mut game: GameState = armed_state();
  let stalker: ObjectId = add_shooter(&mut game);
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default()
      .with::<EntityDefinition>()
      .with::<FactDefinition>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("definitions.ltx"),
        bytes: b"[entity.wpn_ak74]\n[entity.medkit]\n[fact.guide]\ntype = object\n".to_vec(),
      }],
    }],
  );

  arm(&mut game, (stalker, 30));
  static_data_mut(&mut game).facts = Arc::new(FactDefinitions::read(&mut loader));

  (game, stalker)
}

fn read(game: &GameState, text: &str) -> Result<Condition, Vec<ExpressionError>> {
  let facts: &FactDefinitions = &game.static_data.facts;

  Condition::read(
    text,
    ExpressionScope {
      facts,
      functions: Some(&GameExpressionFunctions::new(facts.get_definition_names())),
      events: None,
      fields: &[],
      has_subject: true,
      objects: None,
    },
  )
}

fn report(game: &GameState, subject: ObjectId, text: &str) -> ConditionReport {
  read(game, text).expect(text).report(&ExpressionContext {
    values: &game.get_query_context(),
    fields: [ExpressionFieldEntry {
      field: Arc::from(ExpressionField::SUBJECT),
      value: ExpressionFieldValue::Object(subject),
    }]
    .into_iter()
    .collect(),
    seed: 0,
    address: RandomAddress::default(),
  })
}

#[test]
fn evaluates_functions_over_the_game_as_it_is_now() {
  let (mut game, stalker): (GameState, ObjectId) = game();

  for (text, holds) in [
    (
      "is_alive(actor) and is_alive(param.subject) and health(param.subject) == 1",
      true,
    ),
    ("item_count(param.subject, wpn_ak74) == 1", true),
    ("item_count(param.subject, medkit) > 0", false),
    ("is_alive(fact.guide)", false),
  ] {
    assert_eq!(report(&game, stalker, text).holds, holds, "{text}");
  }

  let mut api: GameObjectApi<'_> = game.open_scripts(0);

  assert_eq!(SetHealthAction { health: 0.25 }.run(&mut api, stalker), Ok(()));
  api.close();
  game
    .progress
    .facts
    .set_object(&game.static_data.facts, "guide", stalker)
    .expect("set");

  let placed: &str = "object.zat_guide == param.subject and is_alive(object.zat_guide)";

  assert!(!report(&game, stalker, placed).holds, "nothing has the name yet");
  assert!(game.world.objects.set_story_id(stalker, StoryId::new("zat_guide")));
  assert!(report(&game, stalker, placed).holds);

  let changed: ConditionReport = report(&game, stalker, "health(fact.guide) < 0.5 and is_alive(fact.guide)");

  assert!(changed.holds);
  assert_eq!(changed.terms[0].value, ConditionTermValue::Number(0.25));
}

#[test]
fn refuses_an_action_a_value_no_condition_compares_and_an_item_nothing_declares() {
  let (game, _): (GameState, ObjectId) = game();

  for (text, refusal) in [
    (
      "set_health(actor, 1)",
      "'set_health' changes the game, which a condition only reads (character 1)",
    ),
    (
      "entity(actor) == wpn_ak74",
      "'entity' answers what no condition compares (character 1)",
    ),
    (
      "is_alve(actor)",
      "'is_alve' is no function; did you mean 'is_alive'? (character 1)",
    ),
    (
      "item_count(actor, medkt) > 0",
      "'item_count' argument 'item': nothing declares [entity.medkt]; did you mean 'medkit'? (character 19)",
    ),
    (
      "item_count(actor) > 0",
      "'item_count' argument 'item': is missing (character 17)",
    ),
    (
      "is_alive(actor, 1)",
      "'is_alive' takes no more arguments (character 17)",
    ),
  ] {
    let errors: Vec<String> = read(&game, text)
      .expect_err(text)
      .iter()
      .map(ToString::to_string)
      .collect();

    assert_eq!(errors, [refusal], "{text}");
  }
}
