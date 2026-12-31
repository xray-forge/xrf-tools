use xrf_game_definition::DefinitionKind;

/// Definition kind of scenarios, named by `run-scenarios`.
#[derive(Clone, Copy, Debug)]
pub struct ScenarioKind;

impl DefinitionKind for ScenarioKind {
  const NAME: &'static str = "scenario";
}
