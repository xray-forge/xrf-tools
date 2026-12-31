use std::sync::Arc;

use xrf_collections::BTreeMap;
use xrf_game_definition::{DefinitionKind, DefinitionLoader};
use xrf_game_expression::{Condition, ExpressionEntity, ExpressionNames, ExpressionRole, ExpressionScope};
use xrf_game_facts::FactDefinitions;
use xrf_game_script::{GameActionCall, GameExpressionFunctions};
use xrf_text::EditDistance;

use crate::scenario::scenario_definition::ScenarioDefinition;
use crate::scenario::scenario_expectation_definition::ScenarioExpectationDefinition;
use crate::scenario::scenario_kind::ScenarioKind;
use crate::scenario::scenario_step_definition::ScenarioStepDefinition;
use crate::scenario::scenario_timing::ScenarioTiming;
use crate::spawn::game_definitions::GameDefinitions;
use crate::spawn::level::level_contents::LevelContents;

/// Scenarios of the files that a run names, by name. The files of a game hold none.
#[derive(Clone, Debug, Default)]
pub struct ScenarioDefinitions {
  scenarios: BTreeMap<String, Arc<ScenarioDefinition>>,
}

impl ScenarioDefinitions {
  /// Reads every scenario of `loader`, made for [`GameDefinitions::list_kinds`] and files outside the game's tree, for
  /// the game of `game`. Their conditions and actions name what those of its rules do, and the objects of the scenario
  /// by their names. Finish the loader among [`GameDefinitions::get_names`], which the scenarios name.
  ///
  /// It is a failure to define anything else there, to expect nothing, to act or to expect past the last tick, to name
  /// an object of another scenario, or to give an object a name that conditions read as something else.
  pub fn read(loader: &mut DefinitionLoader, game: &GameDefinitions) -> Self {
    loader.refuse_other_kinds(
      |kind| kind == ScenarioKind::NAME,
      "is not read here: the files of scenarios hold only definitions of the kind 'scenario'",
    );

    let facts: &FactDefinitions = &game.facts;
    let functions: GameExpressionFunctions<'_> = GameExpressionFunctions::new(facts.get_definition_names());
    let roles: Vec<ExpressionRole> = loader
      .list_names_under::<ScenarioDefinition>("objects")
      .into_iter()
      // One that is refused below would hide the fact from every scenario.
      .filter(|name| Self::is_object_name(name, facts))
      .map(ExpressionRole::new)
      .collect();
    let scenarios: BTreeMap<String, ScenarioDefinition> = loader.read_in(ExpressionScope {
      facts,
      functions: Some(&functions),
      // Each scenario is then held to its own.
      roles: &roles,
      objects: None,
    });

    for (name, scenario) in &scenarios {
      for (path, problem) in Self::list_problems(scenario, game) {
        loader.push_failure::<ScenarioDefinition>(name, &path, problem);
      }
    }

    let read: Self = Self {
      scenarios: scenarios
        .into_iter()
        .map(|(name, scenario)| (name, Arc::new(scenario)))
        .collect(),
    };

    // After a failure what is missing may be what was refused.
    if !loader.has_failures() {
      GameDefinitions::check_counts::<ScenarioDefinition>(loader, &game.items, read.list_conditions());
    }

    read
  }

  /// Returns the scenario `name`.
  pub fn get(&self, name: &str) -> Option<&Arc<ScenarioDefinition>> {
    self.scenarios.get(name)
  }

  /// Returns the declared name closest to the misspelt `name`, if any is close.
  pub fn find_closest(&self, name: &str) -> Option<&str> {
    EditDistance::find_closest(name, self.list_names())
  }

  /// Returns the name of every scenario, in name order.
  pub fn list_names(&self) -> impl Iterator<Item = &str> {
    self.scenarios.keys().map(String::as_str)
  }

  /// Returns a line for each volume that the scenario `name` asks for and that neither the whole world of `game` nor
  /// any of `levels`, the contents of them all, places.
  pub fn list_unknown_volumes<'a>(
    &'a self,
    name: &str,
    game: &'a GameDefinitions,
    levels: impl IntoIterator<Item = &'a LevelContents>,
  ) -> Vec<String> {
    let conditions = self
      .list_conditions()
      .filter(|(scenario, _)| *scenario == name)
      .map(|(name, condition)| (format!("scenario.{name}"), condition));

    game.find_unknown_volumes(conditions, levels)
  }

  /// Returns the condition of every expectation, with the name of its scenario.
  fn list_conditions(&self) -> impl Iterator<Item = (&str, &Condition)> {
    self.scenarios.iter().flat_map(|(name, scenario)| {
      scenario
        .expect
        .values()
        .map(move |expectation| (name.as_str(), &expectation.r#if))
    })
  }

  /// Lists what is wrong with `scenario` beyond its fields, each with the path of the field.
  fn list_problems(scenario: &ScenarioDefinition, game: &GameDefinitions) -> Vec<(String, String)> {
    let mut problems: Vec<(String, String)> = Vec::new();

    for name in scenario.objects.0.keys() {
      if !Self::is_object_name(name, &game.facts) {
        problems.push((
          format!("objects.{name}"),
          String::from("has a name that conditions read as a fact or a word of their own: name it otherwise"),
        ));
      }
    }

    for (name, step) in &scenario.script {
      problems.extend(
        Self::list_step_problems(scenario, step, game)
          .into_iter()
          .map(|problem| (format!("script.{name}"), problem)),
      );
    }

    if scenario.expect.is_empty() {
      problems.push((
        String::from("expect"),
        String::from("is missing, so nothing is checked"),
      ));
    }

    for (name, expectation) in &scenario.expect {
      problems.extend(
        Self::find_expectation_problem(scenario, expectation)
          .into_iter()
          .chain(game.state_machines.list_read_problems([&expectation.r#if].into_iter()))
          .map(|problem| (format!("expect.{name}"), problem)),
      );
    }

    problems
  }

  /// Lists the reasons `step` cannot run in `scenario`, the actions' own among them.
  fn list_step_problems(
    scenario: &ScenarioDefinition,
    step: &ScenarioStepDefinition,
    game: &GameDefinitions,
  ) -> Vec<String> {
    Self::find_step_problem(scenario, step)
      .into_iter()
      .chain(
        step
          .r#do
          .iter()
          .filter_map(GameActionCall::get_emitted)
          .filter_map(|emitted| game.events.find_emit_problem(emitted)),
      )
      .chain(game.state_machines.list_start_problems(&step.r#do))
      .collect()
  }

  /// Returns whether a condition can read `name` as an object, as it is no word of its own and none of `facts`.
  fn is_object_name(name: &str, facts: &FactDefinitions) -> bool {
    Condition::is_fact_name(name) && facts.find_fact(name).is_none()
  }

  /// Returns the reason `step` cannot run in `scenario`, if any.
  fn find_step_problem(scenario: &ScenarioDefinition, step: &ScenarioStepDefinition) -> Option<String> {
    if step.r#do.is_empty() {
      return Some(String::from("does nothing: write its actions under 'do'"));
    }

    if step.tick >= scenario.ticks {
      return Some(format!(
        "is at tick {}, and the scenario ends at {}",
        step.tick, scenario.ticks
      ));
    }

    // The runner asks before the tick, when it knows the placed objects and not yet what facts will hold.
    if step
      .r#do
      .iter()
      .any(|action| matches!(action.get_entity(), Some(ExpressionEntity::Fact(_))))
    {
      return Some(String::from(
        "asks an action of the entity that a fact holds: name one of the scenario's objects",
      ));
    }

    step
      .r#do
      .iter()
      .flat_map(GameActionCall::list_roles)
      .find_map(|role| Self::find_role_problem(scenario, role))
  }

  /// Returns the reason `expectation` cannot be asked in `scenario`, if any.
  fn find_expectation_problem(
    scenario: &ScenarioDefinition,
    expectation: &ScenarioExpectationDefinition,
  ) -> Option<String> {
    let last: u32 = expectation.tick.unwrap_or(scenario.ticks);

    if last > scenario.ticks {
      return Some(format!(
        "is at tick {last}, and the scenario ends at {}",
        scenario.ticks
      ));
    }

    if expectation.from > last {
      return Some(format!("is asked from tick {} to {last}", expectation.from));
    }

    if expectation.when == ScenarioTiming::At && expectation.from != 1 {
      return Some(String::from("holds at one tick, so it takes no 'from'"));
    }

    expectation
      .r#if
      .list_roles()
      .into_iter()
      .find_map(|role| Self::find_role_problem(scenario, role))
  }

  fn find_role_problem(scenario: &ScenarioDefinition, role: &ExpressionRole) -> Option<String> {
    let name: &str = role.get_name();

    (!scenario.objects.0.contains_key(name))
      .then(|| format!("names '{name}', an object of another scenario: declare it under 'objects'"))
  }
}
