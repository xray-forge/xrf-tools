use crate::condition::condition::Condition;
use crate::syntax::expression_error::ExpressionError;
use crate::tests::fixtures::Names;

fn refuse(text: &str) -> Vec<String> {
  Condition::read(text, &Names)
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
      "'guide' is an object, whose id belongs to one game: compare it with 'none' (character 50)",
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
    (
      "health(actor) and robbed",
      "'health' is no function: a condition calls only 'chance' (character 1)",
    ),
    ("chance(30)", "'chance' takes a number from 0 to 1 (character 8)"),
    ("chance()", "'chance' takes a number from 0 to 1 (character 8)"),
    ("ёж", "no definition declares a fact 'ёж' (character 1)"),
    ("ёж #", "'#' is no part of a condition (character 4)"),
  ] {
    assert_eq!(refuse(text), [refusal], "{text}");
  }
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

  for name in ["and", "or", "not", "true", "false", "12", "-5", "", "two words", "a=b"] {
    assert!(!Condition::is_fact_name(name), "{name}");
  }
}

#[test]
fn refuses_nesting_that_would_exhaust_the_stack() {
  let nested = |depth: usize| -> String { format!("{}robbed{}", "(".repeat(depth), ")".repeat(depth)) };

  assert!(Condition::read(&nested(32), &Names).is_ok());

  for text in [nested(33), nested(100_000), "not ".repeat(100_000)] {
    let refused: Vec<String> = refuse(&text);

    assert_eq!(refused.len(), 1);
    assert!(refused[0].starts_with("more than 32 brackets"), "{refused:?}");
  }
}
