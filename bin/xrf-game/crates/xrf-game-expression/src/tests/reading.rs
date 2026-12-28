use crate::condition::condition::Condition;
use crate::names::expression_scope::ExpressionScope;
use crate::operand::expression_role::ExpressionRole;
use crate::syntax::expression_error::ExpressionError;
use crate::tests::fixtures::{Names, scope};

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
    refuse("robed and brought and wanted < bread or guide == 7 or robbed == true or brought > 1.5 or wanted == rope"),
    [
      "no definition declares a fact 'robed'; did you mean 'robbed'? (character 1)",
      "'brought' is an integer: compare it, as in 'brought > 0' (character 11)",
      "'wanted' has no order: compare it with '==' or '!=' (character 23)",
      "'guide' is an object, whose id belongs to one game: compare it with 'subject', 'killer', 'actor', a fact that \
       holds one or 'none' (character 50)",
      "'robbed' is a boolean: write 'robbed' or 'not robbed' (character 55)",
      "'brought' takes a whole number from -2147483648 to 2147483647, not '1.5' (character 83)",
      "'rope' is no item (character 100)",
    ]
  );
}

#[test]
fn refuses_what_is_no_condition_with_the_place_and_the_way_to_write_it() {
  for (text, refusal) in [
    ("", "a condition is missing (character 1)"),
    ("robbed and", "a condition is missing (character 11)"),
    (
      "robbed open",
      "'open' follows a whole condition: join two with 'and' or 'or' (character 8)",
    ),
    (
      "(robbed or open",
      "this bracket is never closed, or something in it is not joined (character 1)",
    ),
    (
      "robbed)",
      "')' follows a whole condition: join two with 'and' or 'or' (character 7)",
    ),
    ("or robbed", "'or' stands where a condition starts (character 1)"),
    (
      "brought >",
      "the comparison has no value after it: write a number or a name (character 9)",
    ),
    ("brought = 1", "'=' compares nothing: write '==' (character 9)"),
    (
      "robbed && open",
      "'&' is no part of a condition: write 'and' (character 8)",
    ),
    ("!robbed", "'!' is no part of a condition: write 'not' (character 1)"),
    ("chance(30)", "'chance' takes a number from 0 to 1 (character 8)"),
    ("chance()", "'chance' takes a number from 0 to 1 (character 8)"),
    (
      "robbed, open",
      "',' follows a whole condition: join two with 'and' or 'or' (character 7)",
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
    ("ёж", "no definition declares a fact 'ёж' (character 1)"),
    ("ёж #", "'#' is no part of a condition (character 4)"),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}

#[test]
fn refuses_a_call_by_its_function_its_entity_its_arguments_and_the_type_of_its_answer() {
  for (text, refusal) in [
    ("helth(actor) > 1", "'helth' is no function (character 1)"),
    (
      "health() > 1",
      "'health' is asked of an entity: write 'actor', a role such as 'subject', or a fact that holds one (character 8)",
    ),
    (
      "health(7) > 1",
      "'7' is no entity: write 'actor', a role such as 'subject', or a fact that holds one (character 8)",
    ),
    (
      "health(robbed) > 1",
      "the fact 'robbed' holds no entity: write 'actor', a role such as 'subject', or a fact that holds one (character \
       8)",
    ),
    (
      "health(gide) > 1",
      "'gide' is no entity: write 'actor', a role such as 'subject', or a fact that holds one; did you mean 'guide'? \
       (character 8)",
    ),
    (
      "health(robed) > 1",
      "'robed' is no entity: write 'actor', a role such as 'subject', or a fact that holds one (character 8)",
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

  assert_eq!(refuse("item_count(robbed, rope) > 0 or robed").len(), 3);
}

#[test]
fn refuses_a_subject_where_there_is_none_and_every_function_where_only_facts_are_read() {
  let without_subject: ExpressionScope<'_> = ExpressionScope { roles: &[], ..scope() };

  assert_eq!(
    refuse_in(without_subject, "health(subject) > 0"),
    ["'subject' is no entity: write 'actor' or a fact that holds one (character 8)"]
  );
  assert_eq!(
    refuse_in(without_subject, "guide == killer or killer == actor"),
    [
      "'killer' is no entity: write 'actor' or a fact that holds one (character 10)",
      "no definition declares a fact 'killer' (character 20)",
    ]
  );
  assert_eq!(
    refuse_in(ExpressionScope::of_facts(&Names), "health(actor) > 0 or chance(1)"),
    ["'health' is not called here: only 'chance' is (character 1)"]
  );
}

#[test]
fn refuses_an_entity_that_is_not_compared_with_another() {
  for (text, refusal) in [
    (
      "killer",
      "'killer' is no boolean: compare it, as in 'killer != none' (character 1)",
    ),
    (
      "killer > actor",
      "'killer' has no order: compare it with '==' or '!=' (character 1)",
    ),
    (
      "subject == gide",
      "'gide' is no entity: write 'actor', a role such as 'subject', or a fact that holds one; did you mean 'guide'? \
       (character 12)",
    ),
    (
      "subject == attacker",
      "'attacker' is no entity: write 'actor', a role such as 'subject', or a fact that holds one (character 12)",
    ),
    ("wanted == actor", "'actor' is no item (character 11)"),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
}

#[test]
fn lists_the_facts_and_the_roles_it_names_on_either_side() {
  let condition: Condition =
    Condition::read("subject == guide or robbed or health(killer) > 0", scope()).expect("read");

  assert_eq!(condition.list_facts().into_iter().collect::<Vec<u32>>(), [0, 4]);
  assert_eq!(
    condition
      .list_roles()
      .into_iter()
      .map(ExpressionRole::get_name)
      .collect::<Vec<&str>>(),
    ["killer", "subject"]
  );
}

#[test]
fn keeps_the_problems_found_before_a_syntax_mistake() {
  assert_eq!(
    refuse("robed and and"),
    [
      "no definition declares a fact 'robed'; did you mean 'robbed'? (character 1)",
      "'and' stands where a condition starts (character 11)",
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
  let nested = |depth: usize| -> String { format!("{}robbed{}", "(".repeat(depth), ")".repeat(depth)) };

  assert!(Condition::read(&nested(32), scope()).is_ok());

  for text in [nested(33), nested(100_000), "not ".repeat(100_000)] {
    let refused: Vec<String> = refuse(&text);

    assert_eq!(refused.len(), 1);
    assert!(refused[0].starts_with("more than 32 brackets"), "{refused:?}");
  }
}
