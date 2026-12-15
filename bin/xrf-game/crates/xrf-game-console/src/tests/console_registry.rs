use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Instant;

use log::{LevelFilter, Log, Metadata, Record};

use crate::console_answer::ConsoleAnswer;
use crate::console_argument::ConsoleArgument;
use crate::console_choice::ConsoleChoice;
use crate::console_command::ConsoleCommand;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_family::ConsoleFamily;
use crate::console_line::ConsoleLine;
use crate::console_registry::ConsoleRegistry;
use crate::console_reply::ConsoleReply;
use crate::console_value::ConsoleValue;
use crate::console_variable::ConsoleVariable;

/// Process logger keeping log messages for tests.
struct KeptLog(Mutex<Vec<String>>);

impl KeptLog {
  /// Installs the logger if needed, returning the kept messages.
  fn install() -> &'static Self {
    // Another test may have installed it first; either way it is this one.
    let _ = log::set_logger(&KEPT_LOG);
    log::set_max_level(LevelFilter::Info);

    &KEPT_LOG
  }

  /// Counts kept messages containing `part`.
  fn count(&self, part: &str) -> usize {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .iter()
      .filter(|message| message.contains(part))
      .count()
  }
}

impl Log for KeptLog {
  fn enabled(&self, _: &Metadata<'_>) -> bool {
    true
  }

  fn log(&self, record: &Record<'_>) {
    self
      .0
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .push(record.args().to_string());
  }

  fn flush(&self) {}
}

static KEPT_LOG: KeptLog = KeptLog(Mutex::new(Vec::new()));

/// Context with two number variables, a `bump` run counter, the reply channel for `later`, and shade kinds it offers
/// beyond those `shade` lists.
#[derive(Default)]
struct Counter {
  resolution: u32,
  steps: u32,
  bumped: u32,
  asked: Vec<Sender<u32>>,
  kinds: Vec<ConsoleValue>,
}

impl ConsoleContext for Counter {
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

  /// Describes the resolution's bounds, and a group of variables by its count.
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

  /// Offers `bump` the count bumped so far and `shade` the kinds of its own.
  fn list_argument_values(&self, command: &str, place: usize) -> Vec<ConsoleValue> {
    match (command, place) {
      ("bump", 0) => vec![ConsoleValue::new(self.bumped.to_string(), "bumped so far")],
      ("shade", 0) => self.kinds.clone(),
      _ => Vec::new(),
    }
  }
}

/// The counter owns its variables, so it is its own family.
impl ConsoleFamily for Counter {
  type Context<'a> = Self;
}

fn create_registry() -> ConsoleRegistry<Counter> {
  ConsoleRegistry::default()
    .with(ConsoleCommand::new(
      "bump",
      "[times]",
      "counts up",
      |counter: &mut Counter, argument: Option<&str>| {
        counter.bumped += argument.and_then(|times| times.parse().ok()).unwrap_or(1);

        ConsoleAnswer::succeed(vec![format!("bumped {}", counter.bumped)])
      },
    ))
    .with(ConsoleCommand::new(
      "later",
      "",
      "answers once replied to",
      |counter: &mut Counter, _| {
        let (sender, reply) = mpsc::channel::<u32>();

        counter.asked.push(sender);

        ConsoleReply::later(reply, |number: u32| {
          ConsoleAnswer::succeed(vec![format!("{number} came")])
        })
      },
    ))
    .with(
      ConsoleCommand::new(
        "shade",
        "<kind> [on|off]",
        "shades the view",
        |_: &mut Counter, argument: Option<&str>| {
          ConsoleAnswer::succeed(vec![format!("shaded {}", argument.unwrap_or_default())])
        },
      )
      .with_argument(ConsoleArgument::new(
        "kind",
        [
          ConsoleValue::new("soft", "Soft edges"),
          ConsoleValue::new("sharp", "Sharp edges"),
          ConsoleValue::new("smooth", "Smoothed"),
        ],
      ))
      .with_argument(ConsoleArgument::new(
        "switch",
        [ConsoleValue::new("on", ""), ConsoleValue::new("off", "")],
      )),
    )
}

/// Runs `text`; every line except `later` answers at once.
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
  // Kept once taken, so polling again answers the same.
  assert_eq!(first.try_answer(now).map(|answer| answer.lines.len()), Some(1));
  assert_eq!(second.try_answer(now), Some(&ConsoleAnswer::fail(ConsoleReply::LOST)));
  // Listed and completed as any command is.
  assert!(
    run(&registry, &mut counter, "help")
      .lines
      .contains(&String::from("later - answers once replied to"))
  );
  assert_eq!(registry.complete(&counter, "lat").line, "later ");
}

#[test]
fn registers_a_command_that_carries_its_own_state_and_overrides_a_builtin() {
  let mut registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  // What a script's command would hold: something of its own, here how often it ran.
  let calls: Arc<AtomicU32> = Arc::new(AtomicU32::new(0));
  let counted: Arc<AtomicU32> = Arc::clone(&calls);

  registry.register(ConsoleCommand::new(
    "ping",
    "",
    "answers pong",
    move |_: &mut Counter, _| {
      counted.fetch_add(1, Ordering::Relaxed);

      ConsoleAnswer::succeed(vec![String::from("pong")])
    },
  ));

  assert_eq!(run(&registry, &mut counter, "ping").lines, vec!["pong"]);
  assert_eq!(calls.load(Ordering::Relaxed), 1);

  let replaced = registry.register(ConsoleCommand::new("help", "", "a mod's help", |_: &mut Counter, _| {
    ConsoleAnswer::succeed(vec![String::from("the mod's own help")])
  }));

  assert!(replaced.is_none(), "help is no registered command, so none is replaced");
  assert_eq!(run(&registry, &mut counter, "help").lines, vec!["the mod's own help"]);
  assert_eq!(registry.complete(&counter, "he").choices[0].hint, "a mod's help");
}

#[test]
fn replaces_a_command_registered_twice_and_logs_it_once() {
  let log: &KeptLog = KeptLog::install();
  let mut registry: ConsoleRegistry<Counter> = create_registry();
  let mut counter: Counter = Counter::default();
  let first: ConsoleCommand<Counter> = ConsoleCommand::new("twice", "", "the first", |_: &mut Counter, _| {
    ConsoleAnswer::succeed(vec![String::from("first")])
  });
  let second: ConsoleCommand<Counter> = ConsoleCommand::new("twice", "", "the second", |_: &mut Counter, _| {
    ConsoleAnswer::succeed(vec![String::from("second")])
  });

  assert!(registry.register(first).is_none());
  assert_eq!(log.count("'twice'"), 0, "a first registration overrides nothing");

  let replaced: Option<ConsoleCommand<Counter>> = registry.register(second);

  assert_eq!(replaced.map(|command| command.help), Some(String::from("the first")));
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
    vec!["help [name] - the commands; with a command's or a variable's name, what it takes"]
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
  // Past its last listed word, or a word no value starts, the line stays as it is.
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
    bumped: 12,
    kinds: vec![ConsoleValue::new("stippled", "Offered by the state")],
    ..Counter::default()
  };
  let complete = |line: &str| registry.complete(&counter, line);
  let names = |completion: &ConsoleCompletion| -> Vec<String> {
    completion.choices.iter().map(|choice| choice.name.clone()).collect()
  };

  // A command listing no argument completes from the state's values alone.
  assert_eq!(complete("bump 1").line, "bump 12 ");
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
