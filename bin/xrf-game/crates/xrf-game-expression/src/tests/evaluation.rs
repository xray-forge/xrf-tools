use xrf_game_objects::ObjectId;

use crate::condition::condition_report::ConditionReport;
use crate::condition::condition_term_report::ConditionTermReport;
use crate::select::select::Select;
use crate::select::select_case::SelectCase;
use crate::tests::fixtures::{Values, read};

#[test]
fn binds_not_before_and_before_or_and_groups_by_brackets() {
  let robbed: Values = Values {
    robbed: true,
    ..Values::EMPTY
  };

  assert!(robbed.holds("fact.robbed or fact.robbed and fact.open"));
  assert!(!robbed.holds("(fact.robbed or fact.robbed) and fact.open"));
  assert!(robbed.holds("not fact.open and fact.robbed"));
  assert!(!robbed.holds("not (fact.open or fact.robbed)"));
  assert!(robbed.holds("not not fact.robbed"));
  assert!(robbed.holds("true and not false"));
}

#[test]
fn compares_a_fact_by_its_type_with_a_value_or_none() {
  let values: Values = Values {
    brought: 3,
    ..Values::EMPTY
  };

  for (text, holds) in [
    ("fact.brought == 3", true),
    ("fact.brought != 3", false),
    ("fact.brought < 3", false),
    ("fact.brought <= 3", true),
    ("fact.brought > -1", true),
    ("fact.brought >= 4", false),
    ("fact.wanted == none", true),
    ("fact.wanted == bread", false),
    ("fact.wanted != bread", true),
    ("fact.guide == none", true),
  ] {
    assert_eq!(values.holds(text), holds, "{text}");
  }

  let named: Values = Values {
    wanted: Some("bread"),
    guide: Some(ObjectId::of_index(7)),
    ..values
  };

  assert!(named.holds("fact.wanted == bread and fact.wanted != none and fact.guide != none"));
}

#[test]
fn asks_a_function_of_the_actor_the_subject_or_the_object_a_fact_holds() {
  let guided: Values = Values {
    guide: Some(Values::get_actor_id()),
    ..Values::EMPTY
  };

  for (text, holds) in [
    ("health(actor) <= 0.5 and health(event.subject) == 1", true),
    ("health(actor) > 0.5", false),
    ("health(fact.guide) == 0.5", true),
    (
      "item_count(actor, bread) >= 2 and not item_count( event.subject,bread ) > 0",
      true,
    ),
    ("is_night()", false),
    ("is_open(door)", true),
    ("is_open(actor, door)", true),
    ("is_open(event.subject, door)", false),
    // Nobody is asked of, which is not the same as asking of none.
    ("is_open(event.killer, door)", false),
    ("not (is_night() or health(actor) < 0.25)", true),
  ] {
    assert_eq!(guided.holds(text), holds, "{text}");
  }

  for text in [
    "health(fact.guide) == 0.5",
    "health(fact.guide) != 0.5",
    "health(fact.guide) < 2",
  ] {
    assert!(!Values::EMPTY.holds(text), "{text}: the fact holds no object");
  }
}

#[test]
fn compares_objects_and_takes_two_missing_ones_as_no_match() {
  let killed: Values = Values {
    guide: Some(Values::get_subject_id()),
    killer: Some(Values::get_actor_id()),
    ..Values::EMPTY
  };

  for text in [
    "event.killer == actor and actor == event.killer",
    "event.subject == fact.guide and event.killer != fact.guide",
    "event.killer != none and not event.killer == none",
  ] {
    assert!(killed.holds(text), "{text}");
  }

  for text in [
    "event.killer == none and event.killer != actor",
    "event.killer != fact.guide and not event.killer == fact.guide",
  ] {
    assert!(Values::EMPTY.holds(text), "{text}: neither is there");
  }
}

#[test]
fn compares_two_values_that_are_read() {
  let values: Values = Values {
    brought: 2,
    wanted: Some("bread"),
    ..Values::EMPTY
  };

  for (text, holds) in [
    ("fact.brought == fact.brought", true),
    ("event.strength < fact.brought", true),
    ("fact.brought <= event.strength", false),
    ("fact.wanted == fact.wanted", true),
    ("fact.robbed == event.loud", false),
    ("fact.robbed != event.loud", true),
    ("health(actor) < event.strength", true),
    ("object.zat_guide == event.subject", true),
    ("object.zat_gide == none", true),
  ] {
    assert_eq!(values.holds(text), holds, "{text}");
  }

  assert!(
    Values::EMPTY.holds("fact.wanted != fact.wanted"),
    "two missing names are not the same"
  );
}

#[test]
fn reports_every_term_with_its_text_value_and_answer() {
  let values: Values = Values {
    robbed: true,
    brought: 2,
    ..Values::EMPTY
  };
  let ConditionReport { holds, terms } = read(
    "fact.robbed or not (fact.brought  >= 3) and fact.wanted == none or health( actor ) > 0.75 or health(fact.guide) > 0 \
     or event.subject == fact.guide",
  )
  .report(&values.seeded(0));

  assert!(holds);
  assert_eq!(
    terms
      .iter()
      .map(|term| format!("{}: {}, {}", term.text, term.value, term.holds))
      .collect::<Vec<String>>(),
    [
      "fact.robbed: true, true",
      "fact.brought  >= 3: 2, false",
      "fact.wanted == none: none, true",
      "health( actor ) > 0.75: 0.5, false",
      "health(fact.guide) > 0: none, false",
      "event.subject == fact.guide: 1 and none, false",
    ]
  );
}

#[test]
fn names_a_term_under_a_not_as_what_fails_when_it_holds() {
  let values: Values = Values {
    robbed: true,
    ..Values::EMPTY
  };
  let failing = |text: &str| -> Vec<String> {
    read(text)
      .report(&values.seeded(0))
      .terms
      .iter()
      .filter(|term| term.is_failing())
      .map(ConditionTermReport::describe)
      .collect()
  };

  assert_eq!(failing("not fact.robbed and fact.brought < 3"), ["not fact.robbed"]);
  assert_eq!(failing("not (fact.open or fact.robbed)"), ["not fact.robbed"]);
  assert_eq!(failing("not not fact.robbed and not not fact.open"), ["fact.open"]);
}

#[test]
fn picks_the_first_case_that_holds_and_nothing_when_none_does() {
  let select: Select<&str> = Select {
    cases: vec![
      SelectCase {
        condition: Some(read("fact.robbed")),
        value: "robbed",
      },
      SelectCase {
        condition: Some(read("fact.open")),
        value: "open",
      },
    ],
  };
  let open: Values = Values {
    open: true,
    ..Values::EMPTY
  };

  assert_eq!(select.pick(&open.seeded(0)), Some(&"open"));
  assert_eq!(select.pick(&Values { robbed: true, ..open }.seeded(0)), Some(&"robbed"));
  assert_eq!(select.pick(&Values::EMPTY.seeded(0)), None);
}

#[test]
fn compares_one_draw_with_every_chance_of_an_evaluation() {
  let case = |condition: Option<&str>, value: usize| -> SelectCase<usize> {
    SelectCase {
      condition: condition.map(read),
      value,
    }
  };
  let select: Select<usize> = Select {
    cases: vec![
      case(Some("chance(0.3)"), 0),
      case(Some("chance(0.6)"), 1),
      case(None, 2),
    ],
  };
  let mut counts: [u32; 3] = [0; 3];

  for seed in 0..3_000 {
    if let Some(picked) = select.pick(&Values::EMPTY.seeded(seed)) {
      counts[*picked] += 1;
    }
  }

  // With a draw for each chance, the second case would take 42 of 100 picks.
  for (count, expected) in counts.iter().zip([900, 900, 1_200]) {
    assert!(count.abs_diff(expected) < 130, "{counts:?}");
  }

  assert!(Values::EMPTY.holds("chance(1) and not chance(0)"));
}
