use xrf_game_config::{ConfigFile, ConfigIssues, ConfigValue};
use xrf_game_expression::{ExpressionContext, ExpressionFields, Select};
use xrf_game_facts::{FactDefinitions, FactValues, WorldFacts};
use xrf_random::RandomAddress;

use crate::condlist::condlist_converter::CondlistConverter;
use crate::tests::fixtures::declare_facts;

/// Facts of three info portions, with none given.
struct Facts {
  definitions: FactDefinitions,
  world: WorldFacts,
}

impl Facts {
  fn new() -> Self {
    Self {
      definitions: declare_facts(
        "[fact.jup_gathering]\n[fact.zat_heli_2_searched]\n[fact.zat_heli_3_searched]\n[fact.count]\ntype = integer\n",
      ),
      world: WorldFacts::default(),
    }
  }

  fn give(&mut self, name: &str) {
    self.world.set(&self.definitions, name, None).expect("a declared fact");
  }

  /// Reads `condlist` as a pick of text, with the issues of it and of the report.
  fn convert(&self, condlist: &str) -> (Option<Select<Option<String>>>, Vec<String>) {
    self.convert_as(condlist)
  }

  fn convert_as<T: ConfigValue>(&self, condlist: &str) -> (Option<Select<Option<T>>>, Vec<String>) {
    let file: ConfigFile = ConfigFile::parse("test.ltx", &format!("[section]\nkey = {condlist}\n")).expect("reads");
    let mut converter: CondlistConverter<'_> = CondlistConverter::new(&self.definitions);
    let mut issues: ConfigIssues = ConfigIssues::default();
    let select: Option<Select<Option<T>>> = file
      .read_section("section", &mut issues)
      .and_then(|mut section| converter.require(&mut section, "key"));

    converter.report(&mut issues);

    (select, issues.iter().map(ToString::to_string).collect())
  }

  fn pick(&self, condlist: &str) -> Option<String> {
    self
      .convert(condlist)
      .0
      .expect("converts")
      .pick(&ExpressionContext {
        values: &FactValues::new(&self.definitions, &self.world),
        fields: ExpressionFields::default(),
        seed: 1,
        address: RandomAddress::default(),
      })?
      .clone()
  }
}

#[test]
fn picks_the_first_branch_whose_info_portions_hold() {
  let mut facts: Facts = Facts::new();
  let spawn_num: &str = "{+jup_gathering} 0, {+zat_heli_3_searched -zat_heli_2_searched} 2, 1";

  assert_eq!(facts.pick(spawn_num).as_deref(), Some("1"));

  facts.give("zat_heli_3_searched");
  assert_eq!(facts.pick(spawn_num).as_deref(), Some("2"));

  facts.give("jup_gathering");
  assert_eq!(facts.pick(spawn_num).as_deref(), Some("0"));
}

#[test]
fn ends_the_pick_at_a_branch_that_holds_without_a_result() {
  let facts: Facts = Facts::new();

  assert_eq!(facts.pick("{-jup_gathering} %=effect%, later").as_deref(), None);
  assert_eq!(facts.pick("{+jup_gathering} one").as_deref(), None);
}

#[test]
fn answers_false_for_what_the_game_cannot_answer_and_names_it() {
  let facts: Facts = Facts::new();

  for (condlist, picked) in [
    ("{=surge_started} surge, calm", Some("calm")),
    ("{!surge_started} calm, surge", Some("calm")),
    ("{+absent} one", None),
    ("{-absent} one", Some("one")),
    ("{+count} one, two", Some("two")),
  ] {
    assert_eq!(facts.pick(condlist).as_deref(), picked, "{condlist}");
  }

  assert_eq!(
    facts
      .convert("{+jup_gathering =surge_started !is_night(a:b)} 1, {+count -absent !is_night} 2")
      .1,
    [
      "the simulation's condlists: read 2 info portions that no boolean fact declares, which the actor never has: \
       absent, count",
      "the simulation's condlists: call 2 condition functions the game does not implement yet, which answer false: \
       is_night, surge_started",
    ]
  );
}

#[test]
fn picks_nothing_for_a_result_of_another_type_and_reports_it() {
  let (select, issues) = Facts::new().convert_as::<u32>("{+jup_gathering} ten, {~50} %=effect%, 2");
  let values: Vec<Option<u32>> = select
    .expect("keeps the other results")
    .cases
    .into_iter()
    .map(|case| case.value)
    .collect();

  assert_eq!(values, [None, None, Some(2)]);
  assert_eq!(issues, ["test.ltx [section] key: 'ten' is no number"]);
}

#[test]
fn compares_probabilities_as_whole_percents() {
  let facts: Facts = Facts::new();
  let (select, issues) = facts.convert("{~33.9} low, {~100} high, never");

  assert!(issues.is_empty(), "{issues:?}");
  assert_eq!(select, facts.convert("{~33} low, {~250} high, never").0);

  let (select, issues) = facts.convert("{~nan} low, high");

  assert!(select.is_none());
  assert_eq!(issues, ["test.ltx [section] key: 'chance' takes a number from 0 to 1"]);
}
