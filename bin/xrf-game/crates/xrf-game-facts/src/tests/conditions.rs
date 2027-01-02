use xrf_definition::{DefinitionLayer, DefinitionSource};
use xrf_game_definition::{Definition, DefinitionKind, DefinitionKinds, DefinitionLoader};
use xrf_game_expression::{Condition, ExpressionContext, ExpressionError, ExpressionFields, ExpressionScope};
use xrf_game_objects::ObjectId;
use xrf_random::RandomAddress;

use crate::definition::fact_definitions::FactDefinitions;
use crate::tests::fixtures::{FACTS, declare};
use crate::world::fact_values::FactValues;
use crate::world::world_facts::WorldFacts;

fn holds(definitions: &FactDefinitions, facts: &WorldFacts, text: &str) -> bool {
  Condition::read(text, ExpressionScope::of_facts(definitions))
    .expect(text)
    .holds(&ExpressionContext {
      values: &FactValues::new(definitions, facts),
      fields: ExpressionFields::default(),
      seed: 0,
      address: RandomAddress::default(),
    })
}

#[test]
fn evaluates_a_condition_over_the_defaults_and_then_over_the_values_set() {
  let definitions: FactDefinitions = declare(FACTS);
  let mut facts: WorldFacts = WorldFacts::default();

  for text in [
    "fact.open and not fact.robbed",
    "fact.brought == -2",
    "fact.wanted == bread and fact.wanted != medkit and fact.wanted != none",
    "fact.guide == none",
  ] {
    assert!(holds(&definitions, &facts, text), "{text}");
  }

  for (name, value) in [("robbed", "true"), ("brought", "3"), ("wanted", "none")] {
    facts.set(&definitions, name, Some(value)).expect("set");
  }

  facts
    .set_object(&definitions, "guide", ObjectId::of_index(7))
    .expect("set");

  for text in [
    "fact.robbed",
    "fact.brought >= 3",
    "fact.wanted == none",
    "fact.guide != none",
  ] {
    assert!(holds(&definitions, &facts, text), "{text}");
  }
}

struct RuleKind;

impl DefinitionKind for RuleKind {
  const NAME: &'static str = "rule";
}

/// A rule.
#[derive(Clone, Debug, Definition)]
#[definition(kind = RuleKind)]
struct Rule {
  /// Condition as written.
  condition: String,
}

#[test]
fn reads_a_condition_written_unquoted_as_a_definitions_field() {
  let text: &str = "fact.open and not (fact.robbed or fact.brought >= 3) and chance(1)";
  let mut loader: DefinitionLoader = DefinitionLoader::new(
    DefinitionKinds::default().with::<Rule>(),
    &[DefinitionLayer {
      files: vec![DefinitionSource {
        path: String::from("rules.ltx"),
        bytes: format!("[rule.reward]\ncondition = {text} ; a comment\n").into_bytes(),
      }],
    }],
  );
  let read: Vec<String> = loader.read::<Rule>().into_values().map(|rule| rule.condition).collect();

  assert_eq!(read, [text]);
  assert!(holds(&declare(FACTS), &WorldFacts::default(), text));
}

#[test]
fn refuses_a_fact_nothing_declares_and_a_definition_of_another_kind() {
  let definitions: FactDefinitions = declare(FACTS);
  let errors: Vec<String> = Condition::read(
    "fact.robed or fact.wanted == vodka",
    ExpressionScope::of_facts(&definitions),
  )
  .expect_err("two problems")
  .iter()
  .map(ExpressionError::to_string)
  .collect();

  assert_eq!(
    errors,
    [
      "no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 1)",
      "nothing declares [item.vodka] (character 30)",
    ]
  );
}
