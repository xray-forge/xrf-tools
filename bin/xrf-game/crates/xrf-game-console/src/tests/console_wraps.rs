use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandNoArguments, Development, Release};

use crate::console_answer::ConsoleAnswer;
use crate::console_command::ConsoleCommand;
use crate::console_command_info::ConsoleCommandInfo;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_registry::ConsoleRegistry;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;
use crate::console_wraps::ConsoleWraps;
use crate::tests::fixtures::KeptLog;

/// What the inner context borrows: a count, the targets `pick` takes, and whether the run is a development one.
#[derive(Default)]
struct InnerState {
  count: u32,
  targets: Vec<ConsoleValue>,
  is_development: bool,
}

/// The innermost context, a borrow of its state for one line.
struct Inner<'a> {
  state: &'a mut InnerState,
}

impl ConsoleContext for Inner<'_> {
  fn is_development(&self) -> bool {
    self.state.is_development
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("no variable {name}"))
  }

  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    (list == Pick::TARGETS).then(|| self.state.targets.clone())
  }
}

struct InnerFamily;

impl ConsoleFamily for InnerFamily {
  type Context<'a> = Inner<'a>;
}

/// The middle context, wrapping the inner one; it lists nothing and is never a development run.
struct Middle<'a> {
  inner: Inner<'a>,
}

impl ConsoleContext for Middle<'_> {
  fn is_development(&self) -> bool {
    false
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("no variable {name}"))
  }
}

struct MiddleFamily;

impl ConsoleFamily for MiddleFamily {
  type Context<'a> = Middle<'a>;
}

impl ConsoleWraps<InnerFamily> for MiddleFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut Middle<'a>) -> &'s mut Inner<'a> {
    &mut context.inner
  }
}

/// The outer context, wrapping the middle one, with its own level and the count its own `count` keeps.
struct Outer<'a> {
  middle: Middle<'a>,
  is_development: bool,
  count: u32,
}

impl<'a> Outer<'a> {
  /// Creates the outer context over `state`, a development run where `is_development`.
  fn over(state: &'a mut InnerState, is_development: bool) -> Self {
    Self {
      middle: Middle { inner: Inner { state } },
      is_development,
      count: 0,
    }
  }
}

impl ConsoleContext for Outer<'_> {
  fn is_development(&self) -> bool {
    self.is_development
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("no variable {name}"))
  }
}

struct OuterFamily;

impl ConsoleFamily for OuterFamily {
  type Context<'a> = Outer<'a>;
}

impl ConsoleWraps<MiddleFamily> for OuterFamily {
  fn get_inner<'s, 'a: 's>(context: &'s mut Outer<'a>) -> &'s mut Middle<'a> {
    &mut context.middle
  }
}

/// `count [times]`: adds to the inner count.
struct Count;

impl CommandDeclaration for Count {
  const NAME: &'static str = "count";
  const ABOUT: &'static str = "counts up";

  type Availability = Release;
  type Arguments = CountArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct CountArguments {
  /// How many, one unless given
  #[argument(min = 1, max = 9)]
  times: Option<u32>,
}

impl ConsoleDeclaration<InnerFamily> for Count {
  fn run(inner: &mut Inner<'_>, arguments: CountArguments) -> ConsoleReply {
    inner.state.count += arguments.times.unwrap_or(1);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!(
      "counted to {}",
      inner.state.count
    )]))
  }
}

/// `cheat`: a development command setting the inner count.
struct Cheat;

impl CommandDeclaration for Cheat {
  const NAME: &'static str = "cheat";
  const ABOUT: &'static str = "sets the count";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<InnerFamily> for Cheat {
  fn run(inner: &mut Inner<'_>, _: CommandNoArguments) -> ConsoleReply {
    inner.state.count = 99;

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("cheated")]))
  }
}

/// `pick <target>`: a word of the list the inner context supplies.
struct Pick;

impl Pick {
  /// The supplied list of what `pick` takes.
  const TARGETS: &'static str = "targets";
}

impl CommandDeclaration for Pick {
  const NAME: &'static str = "pick";
  const ABOUT: &'static str = "picks a target";

  type Availability = Release;
  type Arguments = PickArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct PickArguments {
  /// What to pick
  #[argument(supplied = Pick::TARGETS)]
  target: String,
}

impl ConsoleDeclaration<InnerFamily> for Pick {
  fn run(_: &mut Inner<'_>, arguments: PickArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("picked {}", arguments.target)]))
  }
}

/// The outer family's own `count`, taking the inner one's name.
struct OuterCount;

impl CommandDeclaration for OuterCount {
  const NAME: &'static str = "count";
  const ABOUT: &'static str = "counts the outer context";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<OuterFamily> for OuterCount {
  fn run(outer: &mut Outer<'_>, _: CommandNoArguments) -> ConsoleReply {
    outer.count += 1;

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!(
      "outer counted to {}",
      outer.count
    )]))
  }
}

fn create_inner_registry() -> ConsoleRegistry<InnerFamily> {
  ConsoleRegistry::default()
    .with(ConsoleCommand::of::<Count>())
    .with(ConsoleCommand::of::<Cheat>())
    .with(ConsoleCommand::of::<Pick>())
}

/// The inner commands wrapped twice: for the middle family, then the outer one.
fn create_outer_registry() -> ConsoleRegistry<OuterFamily> {
  create_inner_registry().wrap::<MiddleFamily>().wrap::<OuterFamily>()
}

/// Runs `text`, which every command here answers at once.
fn run(registry: &ConsoleRegistry<OuterFamily>, outer: &mut Outer<'_>, text: &str) -> ConsoleAnswer {
  match registry.execute(outer, text) {
    ConsoleReply::Now(answer) => answer,
    ConsoleReply::Later(_) => panic!("'{text}' answered later"),
  }
}

#[test]
fn runs_an_inner_command_wrapped_twice_in_the_inner_context() {
  let registry: ConsoleRegistry<OuterFamily> = create_outer_registry();
  let mut state: InnerState = InnerState {
    targets: vec![ConsoleValue::new("far", "")],
    ..InnerState::default()
  };
  let mut outer: Outer<'_> = Outer::over(&mut state, false);

  assert_eq!(run(&registry, &mut outer, "count 3").lines, vec!["counted to 3"]);
  assert_eq!(run(&registry, &mut outer, "pick FAR").lines, vec!["picked far"]);
  assert!(
    run(&registry, &mut outer, "pick near").is_failed,
    "a supplied word is held to the inner context's list"
  );
  assert_eq!(outer.count, 0, "the outer context's own count is untouched");
  assert_eq!(state.count, 3);
}

#[test]
fn gates_a_wrapped_development_command_by_the_inner_context() {
  let registry: ConsoleRegistry<OuterFamily> = create_outer_registry();
  let mut state: InnerState = InnerState::default();
  let mut outer: Outer<'_> = Outer::over(&mut state, true);

  assert_eq!(
    run(&registry, &mut outer, "cheat"),
    ConsoleAnswer::fail("'cheat' is a development command; this run started without --development"),
    "the outer context's level is not the one the gate reads"
  );
  assert_eq!(state.count, 0);

  state.is_development = true;

  let mut outer: Outer<'_> = Outer::over(&mut state, false);

  assert_eq!(run(&registry, &mut outer, "cheat").lines, vec!["cheated"]);
  assert_eq!(state.count, 99);
}

#[test]
fn extends_a_registry_keeping_the_added_command_and_logging_the_override() {
  let log: &KeptLog = KeptLog::install();
  let mut registry: ConsoleRegistry<OuterFamily> = create_outer_registry();
  let mut state: InnerState = InnerState::default();

  registry.extend(ConsoleRegistry::default().with(ConsoleCommand::of::<OuterCount>()));

  let mut outer: Outer<'_> = Outer::over(&mut state, false);

  assert_eq!(run(&registry, &mut outer, "count").lines, vec!["outer counted to 1"]);
  assert_eq!(log.count("'count' replaces"), 1, "the override is logged once");
  assert_eq!(state.count, 0, "the inner count is overridden");
}

#[test]
fn lists_the_same_infos_in_the_same_order_after_wrapping() {
  let inner: Vec<ConsoleCommandInfo> = create_inner_registry().list_infos();
  let outer: Vec<ConsoleCommandInfo> = create_outer_registry().list_infos();
  let names: Vec<String> = outer.iter().map(|info| info.signature.format_name()).collect();

  assert_eq!(outer, inner);
  assert_eq!(names, vec!["cheat", "count", "help", "pick"]);
}
