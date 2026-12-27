//! Arguments of a call read as a definition's fields are.

use crate::Definition;
use crate::load::definition_kinds::DefinitionKinds;
use crate::load::definition_loader::DefinitionLoader;
use crate::load::definition_names::DefinitionNames;
use crate::read::definition_arguments::DefinitionArguments;
use crate::read::definition_reference::DefinitionReference;
use crate::tests::fixtures::{BASE, Effect, EffectKind, FireMode, RIFLE, Weapon, layer};

/// Parameters of a function.
#[derive(Clone, Debug, Definition, PartialEq)]
struct Parameters {
  /// An effect.
  effect: DefinitionReference<EffectKind>,
  /// A share.
  #[field(default = 0.5, min = 0, max = 1)]
  share: f32,
  /// A mode.
  mode: Option<FireMode>,
}

fn read(texts: &[&str]) -> Result<Parameters, Vec<String>> {
  let names: DefinitionNames = DefinitionLoader::new(
    DefinitionKinds::default().with::<Weapon>().with::<Effect>(),
    &[layer(&[(BASE, RIFLE)])],
  )
  .collect_names();

  DefinitionArguments { texts }.read(&names).map_err(|issues| {
    issues
      .iter()
      .map(|issue| format!("{}: {}", issue.argument, issue.message))
      .collect()
  })
}

#[test]
fn reads_arguments_in_the_order_of_the_fields_with_defaults_for_those_left_out() {
  let given: Parameters = read(&["bleeding", "1", "single"]).expect("arguments");

  assert_eq!(given.effect.get_name(), "bleeding");
  assert_eq!((given.share, given.mode), (1.0, Some(FireMode::Single)));

  let left_out: Parameters = read(&["burning"]).expect("arguments");

  assert_eq!((left_out.share, left_out.mode), (0.5, None));
}

#[test]
fn refuses_every_argument_out_of_bounds_missing_undeclared_or_too_many_by_its_index() {
  let lines = |texts: &[&str]| -> Vec<String> { read(texts).expect_err("refused") };

  assert_eq!(
    lines(&["bleding", "2", "singel"]),
    [
      "0: argument 'effect': nothing declares [effect.bleding]; did you mean 'bleeding'?",
      "1: argument 'share': is 2, and takes a number from 0 to 1",
      "2: argument 'mode': 'singel' is no choice; did you mean 'single'?",
    ]
  );
  assert_eq!(lines(&[]), ["0: argument 'effect': is missing"]);
  assert_eq!(lines(&["bleeding", "1", "single", "4"]), ["3: takes no more arguments"]);
}
