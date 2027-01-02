use crate::condition::condition::Condition;
use crate::names::expression_field::ExpressionField;
use crate::names::expression_scope::ExpressionScope;
use crate::names::expression_type::ExpressionType;
use crate::operand::expression_object::ExpressionObject;
use crate::syntax::expression_error::ExpressionError;
use crate::tests::fixtures::{Names, Values, scope};

fn refuse(text: &str) -> Vec<String> {
  refuse_in(scope(), text)
}

fn refuse_in(scope: ExpressionScope<'_>, text: &str) -> Vec<String> {
  Condition::read(text, scope)
    .expect_err(text)
    .iter()
    .map(ExpressionError::to_string)
    .collect()
}

#[test]
fn refuses_every_unknown_name_and_wrong_comparison_at_once() {
  assert_eq!(
    refuse(
      "fact.robed and fact.brought and fact.wanted < bread or fact.guide == 7 or fact.robbed == true or fact.brought > 1.5 or fact.wanted == rope"
    ),
    [
      "no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 1)",
      "'fact.brought' is an integer: compare it, as in 'fact.brought > 0' (character 16)",
      "'fact.wanted' has no order: compare it with '==' or '!=' (character 33)",
      "'fact.guide' is an object, whose id belongs to one game: write 'event.subject', 'event.killer', 'actor', a fact as 'fact.<name>' or a placed object as 'object.<name>' or 'none' (character 70)",
      "'fact.robbed' is a boolean: write 'fact.robbed' or 'not fact.robbed' (character 75)",
      "'fact.brought' takes a whole number from -2147483648 to 2147483647, not '1.5' (character 113)",
      "'rope' is no item (character 135)",
    ]
  );
}

#[test]
fn refuses_what_is_no_condition_with_the_place_and_the_way_to_write_it() {
  for (text, refusal) in [
    ("", "a condition is missing (character 1)"),
    ("fact.robbed and", "a condition is missing (character 16)"),
    (
      "fact.robbed fact.open",
      "'fact.open' follows a whole condition: join two with 'and' or 'or' (character 13)",
    ),
    (
      "(fact.robbed or fact.open",
      "this bracket is never closed, or something in it is not joined (character 1)",
    ),
    (
      "fact.robbed)",
      "')' follows a whole condition: join two with 'and' or 'or' (character 12)",
    ),
    ("or fact.robbed", "'or' stands where a condition starts (character 1)"),
    (
      "fact.brought >",
      "the comparison has no value after it: write a number or a name (character 14)",
    ),
    ("fact.brought = 1", "'=' compares nothing: write '==' (character 14)"),
    (
      "fact.robbed && fact.open",
      "'&' is no part of a condition: write 'and' (character 13)",
    ),
    (
      "!fact.robbed",
      "'!' is no part of a condition: write 'not' (character 1)",
    ),
    ("chance(30)", "'chance' takes a number from 0 to 1 (character 8)"),
    ("chance()", "'chance' takes a number from 0 to 1 (character 8)"),
    (
      "fact.robbed, fact.open",
      "',' follows a whole condition: join two with 'and' or 'or' (character 12)",
    ),
    (
      "health(actor > 1",
      "this bracket is never closed, or something in it is not joined (character 7)",
    ),
    ("health(actor,", "an argument is missing (character 14)"),
    (
      "health(not actor)",
      "'not' is no argument: write a name or a number (character 8)",
    ),
    (
      "ёж",
      "'ёж' is a name, which reads nothing: a value starts with 'fact.', 'event.', 'param.' or 'object.' (character 1)",
    ),
    ("ёж #", "'#' is no part of a condition (character 4)"),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}

#[test]
fn refuses_a_call_by_its_function_its_object_its_arguments_and_the_type_of_its_answer() {
  for (text, refusal) in [
    ("helth(actor) > 1", "'helth' is no function (character 1)"),
    (
      "health() > 1",
      "'health' is asked of an object: write 'event.subject', 'event.killer', 'actor', a fact as 'fact.<name>' or a placed object as 'object.<name>' (character 8)",
    ),
    (
      "health(7) > 1",
      "'7' is no object: write 'event.subject', 'event.killer', 'actor', a fact as 'fact.<name>' or a placed object as 'object.<name>' (character 8)",
    ),
    (
      "health(fact.robbed) > 1",
      "'fact.robbed' is a boolean, no object: write 'event.subject', 'event.killer', 'actor', a fact as 'fact.<name>' or a placed object as 'object.<name>' (character 8)",
    ),
    (
      "health(fact.gide) > 1",
      "no definition declares a fact 'gide'; did you mean 'fact.guide'? (character 8)",
    ),
    (
      "health(fact.robed) > 1",
      "no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 8)",
    ),
    ("item_count(actor, rope) > 1", "'item_count' refused (character 19)"),
    ("item_count(actor) > 1", "'item_count' refused (character 17)"),
    (
      "health(actor)",
      "'health(actor)' is a number: compare it, as in 'health(actor) > 0.5' (character 1)",
    ),
    (
      "health(actor) > nan",
      "'health(actor)' takes a number, not 'nan' (character 17)",
    ),
    (
      "item_count(actor, bread) > 0.5",
      "'item_count(actor, bread)' takes a whole number from -2147483648 to 2147483647, not '0.5' (character 28)",
    ),
    (
      "is_night() == true",
      "'is_night()' is a boolean: write 'is_night()' or 'not is_night()' (character 1)",
    ),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }

  assert_eq!(refuse("item_count(fact.robbed, rope) > 0 or fact.robed").len(), 3);
}

#[test]
fn refuses_a_subject_where_there_is_none_and_every_function_where_only_facts_are_read() {
  let without_subject: ExpressionScope<'_> = ExpressionScope { fields: &[], ..scope() };

  assert_eq!(
    refuse_in(without_subject, "health(event.subject) > 0"),
    ["'event.subject' is known only to what waits for an event that has one (character 8)"]
  );
  assert_eq!(
    refuse_in(without_subject, "fact.guide == event.killer or event.killer == actor"),
    [
      "'event.killer' is known only to what waits for 'death' (character 15)",
      "'event.killer' is known only to what waits for 'death' (character 31)",
    ]
  );
  assert_eq!(
    refuse_in(ExpressionScope::of_facts(&Names), "health(actor) > 0 or chance(1)"),
    ["'health' is not called here: only 'chance' is (character 1)"]
  );
}

#[test]
fn refuses_an_object_that_is_not_compared_with_another() {
  for (text, refusal) in [
    (
      "event.killer",
      "'event.killer' is no boolean: compare it, as in 'event.killer != none' (character 1)",
    ),
    (
      "event.killer > actor",
      "'event.killer' has no order: compare it with '==' or '!=' (character 1)",
    ),
    (
      "event.subject == fact.gide",
      "no definition declares a fact 'gide'; did you mean 'fact.guide'? (character 18)",
    ),
    (
      "event.subject == event.attacker",
      "the event waited for does not tell 'attacker': it has 'event.subject', 'event.killer', 'event.strength', 'event.loud', 'event.bone' (character 18)",
    ),
    ("fact.wanted == actor", "'actor' is no item (character 16)"),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}

#[test]
fn lists_the_facts_and_the_fields_it_names_on_either_side() {
  let condition: Condition = Condition::read(
    "event.subject == fact.guide or fact.robbed or health(event.killer) > 0 or event.strength > 0.5",
    scope(),
  )
  .expect("read");

  assert_eq!(condition.list_facts().into_iter().collect::<Vec<u32>>(), [0, 4]);
  assert_eq!(
    condition.list_fields().into_iter().collect::<Vec<&str>>(),
    ["killer", "strength", "subject"]
  );
}

#[test]
fn keeps_the_problems_found_before_a_syntax_mistake() {
  assert_eq!(
    refuse("fact.robed and and"),
    [
      "no definition declares a fact 'robed'; did you mean 'fact.robbed'? (character 1)",
      "'and' stands where a condition starts (character 16)",
    ]
  );
}

#[test]
fn takes_as_a_facts_name_only_what_it_reads_as_one() {
  for name in ["robbed", "zat_b30-loose", "none", "chance", "1e5"] {
    assert!(Condition::is_fact_name(name), "{name}");
  }

  for name in [
    "and",
    "or",
    "not",
    "true",
    "false",
    "12",
    "-5",
    "",
    "two words",
    "a=b",
    "actor",
  ] {
    assert!(!Condition::is_fact_name(name), "{name}");
  }
}

#[test]
fn refuses_nesting_that_would_exhaust_the_stack() {
  let nested = |depth: usize| -> String { format!("{}fact.robbed{}", "(".repeat(depth), ")".repeat(depth)) };

  assert!(Condition::read(&nested(32), scope()).is_ok());

  for text in [nested(33), nested(100_000), "not ".repeat(100_000)] {
    let refused: Vec<String> = refuse(&text);

    assert_eq!(refused.len(), 1);
    assert!(refused[0].starts_with("more than 32 brackets"), "{refused:?}");
  }
}

#[test]
fn reads_the_numbers_and_booleans_of_what_it_is_evaluated_for_and_no_text() {
  let values: Values = Values::EMPTY;

  assert!(values.holds("event.strength > 0.5 and event.loud"));
  assert!(!values.holds("event.strength > 0.8 or not event.loud"));

  for (text, refusal) in [
    (
      "event.strength",
      "'event.strength' is a number: compare it, as in 'event.strength > 0.5' (character 1)",
    ),
    (
      "event.bone == head",
      "'event.bone' is a text, which only a script reads (character 1)",
    ),
    (
      "event.subject == event.strength",
      "'event.subject' is an object, and 'event.strength' a number: compare values of one type (character 18)",
    ),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}

#[test]
fn reads_a_fact_a_field_and_a_subject_of_one_name_apart() {
  let fields: [ExpressionField; 1] = [ExpressionField::new("robbed", ExpressionType::Number)];
  let scope: ExpressionScope<'_> = ExpressionScope {
    fields: &fields,
    has_subject: true,
    ..scope()
  };
  let condition: Condition =
    Condition::read("fact.robbed and event.robbed > 1 and param.subject == actor", scope).expect("read");

  assert_eq!(condition.list_facts().into_iter().collect::<Vec<u32>>(), [0]);
  assert_eq!(condition.list_fields().into_iter().collect::<Vec<&str>>(), ["robbed"]);
  assert!(condition.list_objects().any(ExpressionObject::is_subject));
}

#[test]
fn refuses_a_bare_name_where_a_value_stands_and_a_value_where_a_name_does() {
  for (text, refusal) in [
    (
      "robbed",
      "'robbed' is a name here: write 'fact.robbed' to read the fact (character 1)",
    ),
    (
      "event.killer == killer",
      "'killer' is a name here: write 'event.killer' to read what the event tells (character 17)",
    ),
    (
      "health(zat_guide) > 1",
      "'zat_guide' is a name, which reads nothing: a value starts with 'fact.', 'event.', 'param.' or 'object.' (character 8)",
    ),
    (
      "param.robbed",
      "nothing here is started with 'param.robbed': a quest declares what it is under 'parameters', and only a state machine with 'subject = true' has 'param.subject' (character 1)",
    ),
    (
      "fact.wanted == fact.brought",
      "'fact.wanted' is a definition, and 'fact.brought' an integer: compare values of one type (character 16)",
    ),
    (
      "item_count(actor, fact.wanted) > 1",
      "'fact.wanted' is read while the game plays, and 'item_count' takes a name or a number here (character 19)",
    ),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}
