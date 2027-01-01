use std::sync::mpsc::{self, Sender};
use std::time::Instant;

use serde::{Deserialize, Serialize};
use xrf_game_command::{CommandArguments, CommandDeclaration, CommandNoArguments, Development, Release};

use crate::console_answer::ConsoleAnswer;
use crate::console_choice::ConsoleChoice;
use crate::console_command::ConsoleCommand;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_line::ConsoleLine;
use crate::console_registry::ConsoleRegistry;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;
use crate::tests::fixtures::KeptLog;

#[derive(Default)]
struct Counter {
  resolution: u32,
  steps: u32,
  bumped: u32,
  asked: Vec<Sender<u32>>,
  kinds: Vec<ConsoleValue>,
}

impl ConsoleContext for Counter {
  fn is_development(&self) -> bool {
    true
  }

  fn list_variables(&self) -> Vec<ConsoleVariable> {
    vec![
      ConsoleVariable {
        name: String::from("view.shadows.resolution"),
        value: self.resolution.to_string(),
      },
      ConsoleVariable {
        name: String::from("view.shadows.steps"),
        value: self.steps.to_string(),
      },
    ]
  }

  fn set_variable(&mut self, name: &str, value: &str) -> ConsoleAnswer {
    let Ok(number) = value.parse::<u32>() else {
      return ConsoleAnswer::fail(format!("'{value}' is no number"));
    };

    match name {
      "view.shadows.resolution" => self.resolution = number,
      _ => self.steps = number,
    }

    ConsoleAnswer::succeed(vec![format!("{name} = {number}")])
  }

  fn describe_variable(&self, name: &str) -> Option<Vec<String>> {
    if name == "view.shadows.resolution" {
      return Some(vec![String::from("a whole number, held from 256 to 4096")]);
    }

    let group: String = format!("{}.", name.trim_end_matches('.'));
    let count: usize = self
      .list_variables()
      .iter()
      .filter(|variable| variable.name.starts_with(&group))
      .count();

    (count > 0).then(|| vec![format!("{group} holds {count} variables")])
  }

  fn list_supplied(&self, list: &str) -> Option<Vec<ConsoleValue>> {
    let shared: [ConsoleValue; 3] = [
      ConsoleValue::new("soft", "Soft edges"),
      ConsoleValue::new("sharp", "Sharp edges"),
      ConsoleValue::new("smooth", "Smoothed"),
    ];

    (list == Shade::KINDS).then(|| shared.into_iter().chain(self.kinds.iter().cloned()).collect())
  }
}

impl ConsoleFamily for Counter {
  type Context<'a> = Self;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct BumpArguments {
  /// How many times, once unless given
  times: Option<u32>,
}

struct Bump;

impl CommandDeclaration for Bump {
  const NAME: &'static str = "bump";
  const ABOUT: &'static str = "counts up";

  type Availability = Development;
  type Arguments = BumpArguments;
}

impl ConsoleDeclaration<Counter> for Bump {
  fn run(counter: &mut Counter, arguments: BumpArguments) -> ConsoleReply {
    counter.bumped += arguments.times.unwrap_or(1);

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("bumped {}", counter.bumped)]))
  }
}

struct Later;

impl CommandDeclaration for Later {
  const NAME: &'static str = "later";
  const ABOUT: &'static str = "answers once replied to";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Counter> for Later {
  fn run(counter: &mut Counter, _: CommandNoArguments) -> ConsoleReply {
    let (sender, reply) = mpsc::channel::<u32>();

    counter.asked.push(sender);

    ConsoleReply::later(reply, |number: u32| {
      ConsoleAnswer::succeed(vec![format!("{number} came")])
    })
  }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct ShadeArguments {
  /// How to shade it
  #[argument(supplied = Shade::KINDS)]
  kind: String,
  /// Whether it shows
  switch: Option<bool>,
}

struct Shade;

impl Shade {
  const KINDS: &'static str = "kinds";
}

impl CommandDeclaration for Shade {
  const NAME: &'static str = "shade";
  const ABOUT: &'static str = "shades the view";

  type Availability = Development;
  type Arguments = ShadeArguments;
}

impl ConsoleDeclaration<Counter> for Shade {
  fn run(_: &mut Counter, arguments: ShadeArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("shaded {}", arguments.kind)]))
  }
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct ScreenArguments {
  /// How to shade it
  #[argument(supplied = Shade::KINDS)]
  shade: Option<String>,
  /// Whether it shows
  switch: Option<bool>,
  /// How to shade what lies behind
  #[argument(supplied = Shade::KINDS, named)]
  back: Option<String>,
}

struct Screen;

impl CommandDeclaration for Screen {
  const NAME: &'static str = "screen";
  const ABOUT: &'static str = "shades a screen";

  type Availability = Development;
  type Arguments = ScreenArguments;
}

impl ConsoleDeclaration<Counter> for Screen {
  fn run(_: &mut Counter, _: ScreenArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(Vec::new()))
  }
}

struct ModHelp;

impl CommandDeclaration for ModHelp {
  const NAME: &'static str = "help";
  const ABOUT: &'static str = "a mod's help";

  type Availability = Release;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Counter> for ModHelp {
  fn run(_: &mut Counter, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("the mod's own help")]))
  }
}

struct TwiceFirst;

impl CommandDeclaration for TwiceFirst {
  const NAME: &'static str = "twice";
  const ABOUT: &'static str = "the first";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Counter> for TwiceFirst {
  fn run(_: &mut Counter, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("first")]))
  }
}

struct TwiceSecond;

impl CommandDeclaration for TwiceSecond {
  const NAME: &'static str = "twice";
  const ABOUT: &'static str = "the second";

  type Availability = Development;
  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Counter> for TwiceSecond {
  fn run(_: &mut Counter, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("second")]))
  }
}

fn create_registry() -> ConsoleRegistry<Counter> {
  ConsoleRegistry::default()
    .with(ConsoleCommand::of::<Bump>())
    .with(ConsoleCommand::of::<Later>())
    .with(ConsoleCommand::of::<Shade>())
}

fn run(registry: &ConsoleRegistry<Counter>, counter: &mut Counter, text: &str) -> ConsoleAnswer {
  match registry.execute(counter, text) {
    ConsoleReply::Now(answer) => answer,
    ConsoleReply::Later(_) => panic!("'{text}' answered later"),
  }
}

#[test]
fn answers_a_command_later_once_replied_to_or_once_nothing_can_reply() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  let mut first: ConsoleReply = registry.execute(&mut counter, "later");
  let mut second: ConsoleReply = registry.execute(&mut counter, "later");

  let now: Instant = Instant::now();

  assert!(first.try_answer(now).is_none());

  let [replied, dropped]: [Sender<u32>; 2] = std::mem::take(&mut counter.asked).try_into().expect("two asks");

  replied.send(5).expect("the ask is awaited");
  drop(dropped);

  assert_eq!(
    first.try_answer(now),
    Some(&ConsoleAnswer::succeed(vec![String::from("5 came")]))
  );
  // Kept once taken, so polling again gives the same answer.
  assert_eq!(first.try_answer(now).map(|answer| answer.lines.len()), Some(1));
  assert_eq!(second.try_answer(now), Some(&ConsoleAnswer::fail(ConsoleReply::LOST)));
  assert!(
    run(&registry, &mut counter, "help")
      .lines
      .contains(&String::from("later - answers once replied to"))
  );
  assert_eq!(registry.complete(&counter, "lat").line, "later ");
}

#[test]
fn registers_a_command_overriding_the_builtin_help() {
  let mut registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  let replaced: Option<ConsoleCommand<Counter>> = registry.register(ConsoleCommand::of::<ModHelp>());

  assert!(replaced.is_none(), "help is no registered command, so none is replaced");
  assert_eq!(run(&registry, &mut counter, "help").lines, vec!["the mod's own help"]);
  assert_eq!(registry.complete(&counter, "he").choices[0].hint, "a mod's help");
}

#[test]
fn replaces_a_command_registered_twice_and_logs_it_once() {
  let log: &KeptLog = KeptLog::install();
  let mut registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  let first: ConsoleCommand<Counter> = ConsoleCommand::of::<TwiceFirst>();
  let second: ConsoleCommand<Counter> = ConsoleCommand::of::<TwiceSecond>();

  assert!(registry.register(first).is_none());
  assert_eq!(log.count("'twice'"), 0, "a first registration overrides nothing");

  let replaced: Option<ConsoleCommand<Counter>> = registry.register(second);

  assert_eq!(replaced.map(|command| command.get_signature().about), Some("the first"));
  assert_eq!(run(&registry, &mut counter, "twice").lines, vec!["second"]);
  assert_eq!(log.count("'twice' replaces"), 1);
}

#[test]
fn parses_a_name_and_the_rest_of_the_line() {
  assert_eq!(ConsoleLine::parse("   "), None);
  assert_eq!(
    ConsoleLine::parse(" pose  1 2 3 "),
    Some(ConsoleLine {
      name: "pose",
      argument: Some("1 2 3"),
    })
  );
  assert_eq!(
    ConsoleLine::parse("quit"),
    Some(ConsoleLine {
      name: "quit",
      argument: None,
    })
  );
}

#[test]
fn completes_an_argument_by_name_and_its_value() {
  let registry: ConsoleRegistry<Counter> = ConsoleRegistry::default().with(ConsoleCommand::of::<Screen>());
  let counter: Counter = Counter::default();

  for (typed, line) in [
    ("screen b", "screen back="),
    ("screen back=so", "screen back=soft "),
    ("screen switch=of", "screen switch=off "),
    ("screen back=soft so", "screen back=soft soft "),
    ("screen soft back=soft of", "screen soft back=soft off "),
  ] {
    assert_eq!(registry.complete(&counter, typed).line, line, "{typed}");
  }
}

#[test]
fn runs_a_command_with_what_follows_its_name() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();

  assert_eq!(
    run(&registry, &mut counter, "bump 3"),
    ConsoleAnswer::succeed(vec![String::from("bumped 3")])
  );
  assert_eq!(counter.bumped, 3);
}

#[test]
fn shows_a_variable_alone_and_sets_it_with_a_value() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();

  assert_eq!(
    run(&registry, &mut counter, "view.shadows.resolution 2048").lines,
    vec!["view.shadows.resolution = 2048"]
  );
  assert_eq!(
    run(&registry, &mut counter, "view.shadows.resolution").lines,
    vec!["view.shadows.resolution = 2048"]
  );
  assert!(run(&registry, &mut counter, "view.shadows.resolution high").is_failed);
}

#[test]
fn completes_a_name_as_far_as_it_is_shared_then_a_group_at_a_time() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let counter: Counter = Counter::default();
  let complete = |line: &str| registry.complete(&counter, line);
  let choice = |name: &str, hint: &str, line: &str| ConsoleChoice {
    name: String::from(name),
    hint: String::from(hint),
    line: String::from(line),
  };

  assert_eq!(
    complete("bu"),
    ConsoleCompletion {
      line: String::from("bump "),
      choices: vec![choice("bump", "[times] - counts up", "bump ")],
    }
  );
  assert_eq!(
    complete("v"),
    ConsoleCompletion {
      line: String::from("view.shadows."),
      choices: vec![
        choice("view.shadows.resolution", "= 0", "view.shadows.resolution "),
        choice("view.shadows.steps", "= 0", "view.shadows.steps ")
      ],
    }
  );
  assert_eq!(complete("view.shadows.r").line, "view.shadows.resolution ");
  assert!(complete("").choices.is_empty());
  assert_eq!(
    complete("zzz"),
    ConsoleCompletion {
      line: String::from("zzz"),
      choices: Vec::new(),
    }
  );
  assert_eq!(complete("bump 3").line, "bump 3");
}

#[test]
fn lists_commands_and_suggests_variables_for_an_unknown_name() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();

  assert!(
    run(&registry, &mut counter, "help")
      .lines
      .contains(&String::from("bump [times] - counts up"))
  );

  let unknown: ConsoleAnswer = run(&registry, &mut counter, "shadows");

  assert!(unknown.is_failed);
  assert_eq!(
    unknown.lines,
    vec!["Unknown command or variable 'shadows'; did you mean view.shadows.resolution, view.shadows.steps?"]
  );
  assert_eq!(run(&registry, &mut counter, ""), ConsoleAnswer::default());
}

#[test]
fn helps_with_one_command_listing_the_values_its_words_take() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();

  assert_eq!(
    run(&registry, &mut counter, "help shade"),
    ConsoleAnswer::succeed(vec![
      String::from("shade <kind> [on|off] - shades the view"),
      String::from("kind: soft, sharp, smooth"),
      String::from("switch: on, off"),
    ])
  );
  assert_eq!(
    run(&registry, &mut counter, "help bump").lines,
    vec!["bump [times] - counts up"]
  );
  assert_eq!(
    run(&registry, &mut counter, "help help").lines,
    vec!["help [name] - lists the commands. With the name of a command or variable, describes it"]
  );
  assert!(
    run(&registry, &mut counter, "help")
      .lines
      .contains(&String::from("shade <kind> [on|off] - shades the view"))
  );
}

#[test]
fn helps_with_a_variable_by_its_value_and_what_the_context_knows_of_it() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter {
    resolution: 2048,
    ..Counter::default()
  };

  assert_eq!(
    run(&registry, &mut counter, "help view.shadows.resolution").lines,
    vec![
      "view.shadows.resolution = 2048",
      "a whole number, held from 256 to 4096"
    ]
  );
  assert_eq!(
    run(&registry, &mut counter, "help view.shadows.steps").lines,
    vec!["view.shadows.steps = 0"]
  );
  assert_eq!(
    run(&registry, &mut counter, "help view.shadows").lines,
    vec!["view.shadows. holds 2 variables"],
    "a group of variables is the context's to describe"
  );
}

#[test]
fn refuses_help_for_a_name_that_is_none_offering_the_nearest_and_a_second_word() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  let unknown: ConsoleAnswer = run(&registry, &mut counter, "help shdae");

  assert!(unknown.is_failed);
  assert_eq!(
    unknown.lines,
    vec!["No command or variable is named 'shdae'; the nearest are shade, help, bump"]
  );

  let extra: ConsoleAnswer = run(&registry, &mut counter, "help shade kind");

  assert!(extra.is_failed);
  assert_eq!(
    extra.lines,
    vec!["'kind' is past what help takes: one command or variable"]
  );
}

#[test]
fn completes_a_word_past_the_name_from_the_list_its_place_takes() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let counter: Counter = Counter::default();
  let complete = |line: &str| registry.complete(&counter, line);
  let names = |completion: &ConsoleCompletion| -> Vec<String> {
    completion.choices.iter().map(|choice| choice.name.clone()).collect()
  };

  let started: ConsoleCompletion = complete("shade s");

  assert_eq!(started.line, "shade s");
  assert_eq!(names(&started), ["soft", "sharp", "smooth"]);
  assert_eq!(
    started.choices[1],
    ConsoleChoice {
      name: String::from("sharp"),
      hint: String::from("Sharp edges"),
      line: String::from("shade sharp "),
    }
  );
  assert_eq!(complete("shade sh").line, "shade sharp ");
  assert_eq!(complete("shade SM").line, "shade smooth ");
  assert_eq!(names(&complete("shade ")), ["soft", "sharp", "smooth"]);
  assert_eq!(complete("shade sharp o").line, "shade sharp o");
  assert_eq!(names(&complete("shade sharp o")), ["on", "off"]);
  assert_eq!(complete("shade  sharp  of").line, "shade  sharp  off ");
  assert_eq!(complete("shade sharp on ").choices, Vec::new());
  assert_eq!(
    complete("shade z"),
    ConsoleCompletion {
      line: String::from("shade z"),
      choices: Vec::new(),
    }
  );
  assert_eq!(complete("bump 3").choices, Vec::new());
}

#[test]
fn completes_a_word_from_the_values_the_state_offers_after_those_listed() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let counter: Counter = Counter {
    kinds: vec![ConsoleValue::new("stippled", "Offered by the state")],
    ..Counter::default()
  };
  let complete = |line: &str| registry.complete(&counter, line);
  let names = |completion: &ConsoleCompletion| -> Vec<String> {
    completion.choices.iter().map(|choice| choice.name.clone()).collect()
  };

  assert_eq!(names(&complete("shade s")), ["soft", "sharp", "smooth", "stippled"]);
  assert_eq!(complete("shade st").line, "shade stippled ");
  assert_eq!(
    complete("shade sharp o").choices.len(),
    2,
    "no value offered at the second place"
  );
}

#[test]
fn completes_the_name_help_takes_as_a_first_word_completes() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let counter: Counter = Counter::default();

  assert_eq!(registry.complete(&counter, "help sh").line, "help shade ");
  assert_eq!(registry.complete(&counter, "help v").line, "help view.shadows.");
  assert_eq!(
    registry.complete(&counter, "help view.shadows.").choices[0].line,
    "help view.shadows.resolution "
  );
  assert!(registry.complete(&counter, "help shade s").choices.is_empty());
}

#[test]
fn every_value_completion_offers_is_one_the_command_takes() {
  let registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();

  for kind in registry.complete(&counter, "shade ").choices {
    for switch in registry.complete(&counter, &kind.line).choices {
      assert!(
        !run(&registry, &mut counter, &switch.line).is_failed,
        "'{}' was refused",
        switch.line
      );
    }
  }
}
