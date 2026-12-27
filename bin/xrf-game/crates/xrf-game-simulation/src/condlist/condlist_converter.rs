use xrf_collections::BTreeSet;
use xrf_game_config::{Condlist, CondlistBranch, CondlistCondition, ConfigIssues, ConfigReader};
use xrf_game_expression::{Condition, ExpressionError, ExpressionNames, ExpressionType, Select, SelectCase};
use xrf_game_facts::FactDefinitions;

/// Converter of condlists into values picked by conditions over facts, as `xr_logic.pick_section_from_condlist` picks
/// them.
///
/// It notes what the game cannot answer yet, and [`CondlistConverter::report`] names it all at once.
#[derive(Debug)]
pub(crate) struct CondlistConverter<'a> {
  facts: &'a FactDefinitions,
  /// Info portions that no boolean fact declares.
  undeclared: BTreeSet<String>,
  /// Condition functions, none of which the game implements.
  functions: BTreeSet<String>,
}

impl<'a> CondlistConverter<'a> {
  /// Location in issues about every condlist.
  const CONDLISTS: &'static str = "the simulation's condlists";

  /// Creates a converter for conditions over `facts`.
  pub(crate) fn new(facts: &'a FactDefinitions) -> Self {
    Self {
      facts,
      undeclared: BTreeSet::new(),
      functions: BTreeSet::new(),
    }
  }

  /// Converts `condlist`, read from `key` of `section`. A branch without a result picks `None`, and its effects are
  /// dropped.
  ///
  /// Returns `None` with an issue when a probability is no number.
  pub(crate) fn convert(
    &mut self,
    section: &mut ConfigReader<'_, '_>,
    key: &str,
    condlist: &Condlist,
  ) -> Option<Select<Option<String>>> {
    let cases: Result<Vec<SelectCase<Option<String>>>, Vec<ExpressionError>> = condlist
      .branches
      .iter()
      .map(|branch| {
        Ok(SelectCase {
          condition: self.convert_conditions(branch)?,
          value: branch.result.clone(),
        })
      })
      .collect();

    match cases {
      Ok(cases) => Some(Select { cases }),
      Err(errors) => {
        for error in errors {
          // Its column is one of the converted text, which nobody wrote.
          section.push_key(key, error.message);
        }

        None
      }
    }
  }

  /// Adds one issue that names the undeclared info portions and one that names the condition functions met so far.
  pub(crate) fn report(&self, issues: &mut ConfigIssues) {
    if !self.undeclared.is_empty() {
      issues.push_file(
        Self::CONDLISTS,
        format!(
          "read {} info portions that no boolean fact declares, which the actor never has: {}",
          self.undeclared.len(),
          Self::list(&self.undeclared)
        ),
      );
    }

    if !self.functions.is_empty() {
      issues.push_file(
        Self::CONDLISTS,
        format!(
          "call {} condition functions the game does not implement yet, which answer false: {}",
          self.functions.len(),
          Self::list(&self.functions)
        ),
      );
    }
  }

  /// Converts the conditions of `branch`, all of which must hold, or returns `None` when it has none.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Condition::read`].
  fn convert_conditions(&mut self, branch: &CondlistBranch) -> Result<Option<Condition>, Vec<ExpressionError>> {
    if branch.conditions.is_empty() {
      return Ok(None);
    }

    let terms: Vec<String> = branch
      .conditions
      .iter()
      .map(|condition| self.write_condition(condition))
      .collect();

    Condition::read(&terms.join(" and "), self.facts).map(Some)
  }

  /// Returns the text of `condition` as a term.
  fn write_condition(&mut self, condition: &CondlistCondition) -> String {
    match condition {
      CondlistCondition::InfoPortion { name, required, .. } => {
        if self
          .facts
          .find_fact(name)
          .is_some_and(|fact| fact.r#type == ExpressionType::Boolean)
        {
          return Self::write_expected(name, *required);
        }

        self.undeclared.insert(name.clone());

        Self::write_expected("false", *required)
      }
      // X-Ray compares it with a whole number from 1 to 100, so a fraction changes nothing.
      CondlistCondition::Probability { value, .. } => format!("chance({})", (value.floor() / 100.0).clamp(0.0, 1.0)),
      CondlistCondition::Function { expected, name, .. } => {
        self.functions.insert(name.clone());

        Self::write_expected("false", *expected)
      }
    }
  }

  /// Returns `term` when it is expected to hold, or its opposite.
  fn write_expected(term: &str, expected: bool) -> String {
    if expected {
      String::from(term)
    } else {
      format!("not {term}")
    }
  }

  fn list(names: &BTreeSet<String>) -> String {
    names.iter().map(String::as_str).collect::<Vec<_>>().join(", ")
  }
}
