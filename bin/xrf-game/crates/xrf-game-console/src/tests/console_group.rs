use serde::{Deserialize, Serialize};
use serde_json::json;
use xrf_game_command::{CommandArguments, CommandAvailability, CommandDeclaration, CommandNoArguments, CommandValues};

use crate::console_answer::ConsoleAnswer;
use crate::console_command::ConsoleCommand;
use crate::console_completion::ConsoleCompletion;
use crate::console_context::ConsoleContext;
use crate::console_declaration::ConsoleDeclaration;
use crate::console_family::ConsoleFamily;
use crate::console_registry::ConsoleRegistry;
use crate::console_reply::ConsoleReply;
use crate::console_variable::ConsoleVariable;

/// Context holding a tally, with no variables.
#[derive(Default)]
struct Tallied {
  tally: u32,
}

impl ConsoleContext for Tallied {
  fn list_variables(&self) -> Vec<ConsoleVariable> {
    Vec::new()
  }

  fn set_variable(&mut self, name: &str, _value: &str) -> ConsoleAnswer {
    ConsoleAnswer::fail(format!("no variable {name}"))
  }
}

impl ConsoleFamily for Tallied {
  type Context<'a> = Self;
}

/// `tally`, the group's own command: shows the tally.
struct Tally;

impl CommandDeclaration for Tally {
  const NAME: &'static str = "tally";
  const ABOUT: &'static str = "shows the tally";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Shipping;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Tallied> for Tally {
  fn run(tallied: &mut Tallied, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("at {}", tallied.tally)]))
  }
}

/// `tally add <amount>`, a verb of the group.
struct TallyAdd;

impl CommandDeclaration for TallyAdd {
  const NAME: &'static str = "add";
  const GROUP: Option<&'static str> = Some("tally");
  const ABOUT: &'static str = "adds to the tally";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = TallyAddArguments;
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, CommandArguments)]
struct TallyAddArguments {
  /// How much to add
  #[argument(min = 1, max = 9)]
  amount: u32,
}

impl ConsoleDeclaration<Tallied> for TallyAdd {
  fn run(tallied: &mut Tallied, arguments: TallyAddArguments) -> ConsoleReply {
    tallied.tally += arguments.amount;

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![format!("at {}", tallied.tally)]))
  }
}

/// `tally reset`, another verb of the group.
struct TallyReset;

impl CommandDeclaration for TallyReset {
  const NAME: &'static str = "reset";
  const GROUP: Option<&'static str> = Some("tally");
  const ABOUT: &'static str = "sets the tally to nought";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Tallied> for TallyReset {
  fn run(tallied: &mut Tallied, _: CommandNoArguments) -> ConsoleReply {
    tallied.tally = 0;

    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("at 0")]))
  }
}

/// `shelf list`, a verb of a group with no command of its own.
struct ShelfList;

impl CommandDeclaration for ShelfList {
  const NAME: &'static str = "list";
  const GROUP: Option<&'static str> = Some("shelf");
  const ABOUT: &'static str = "lists the shelf";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Tallied> for ShelfList {
  fn run(_: &mut Tallied, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(vec![String::from("empty")]))
  }
}

/// `shelf clear`, the shelf's other verb.
struct ShelfClear;

impl CommandDeclaration for ShelfClear {
  const NAME: &'static str = "clear";
  const GROUP: Option<&'static str> = Some("shelf");
  const ABOUT: &'static str = "clears the shelf";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Development;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Tallied> for ShelfClear {
  fn run(_: &mut Tallied, _: CommandNoArguments) -> ConsoleReply {
    ConsoleReply::Now(ConsoleAnswer::succeed(Vec::new()))
  }
}

/// `bump`, a lone command.
struct Bump;

impl CommandDeclaration for Bump {
  const NAME: &'static str = "bump";
  const ABOUT: &'static str = "counts up";
  const AVAILABILITY: CommandAvailability = CommandAvailability::Cheat;

  type Arguments = CommandNoArguments;
}

impl ConsoleDeclaration<Tallied> for Bump {
  fn run(tallied: &mut Tallied, _: CommandNoArguments) -> ConsoleReply {
    tallied.tally += 1;

    ConsoleReply::Now(ConsoleAnswer::succeed(Vec::new()))
  }
}

/// The tally's group with its own command, `shelf`'s with none, and a lone command.
fn create_registry() -> ConsoleRegistry<Tallied> {
  ConsoleRegistry::default()
    .with(ConsoleCommand::of::<TallyReset>())
    .with(ConsoleCommand::of::<Tally>())
    .with(ConsoleCommand::of::<TallyAdd>())
    .with(ConsoleCommand::of::<ShelfList>())
    .with(ConsoleCommand::of::<ShelfClear>())
    .with(ConsoleCommand::of::<Bump>())
}

/// The answer to `text`, which every command here gives at once.
fn run(registry: &ConsoleRegistry<Tallied>, tallied: &mut Tallied, text: &str) -> ConsoleAnswer {
  match registry.execute(tallied, text) {
    ConsoleReply::Now(answer) => answer,
    ConsoleReply::Later(_) => panic!("'{text}' answered later"),
  }
}

/// The names `completion` offers.
fn names(completion: &ConsoleCompletion) -> Vec<&str> {
  completion.choices.iter().map(|choice| choice.name.as_str()).collect()
}

#[test]
fn runs_a_groups_verb_by_its_second_word_and_the_groups_own_command_by_its_name_alone() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let mut tallied: Tallied = Tallied::default();

  assert_eq!(run(&registry, &mut tallied, "tally  add 3").lines, ["at 3"]);
  assert_eq!(run(&registry, &mut tallied, "tally").lines, ["at 3"]);
  assert_eq!(run(&registry, &mut tallied, "tally reset").lines, ["at 0"]);
  assert_eq!(run(&registry, &mut tallied, "shelf list").lines, ["empty"]);
  assert_eq!(
    run(&registry, &mut tallied, "tally add 10"),
    ConsoleAnswer::fail("amount is 10, past its bounds 1 to 9")
  );
}

#[test]
fn suggests_the_nearest_verb_where_a_groups_own_command_refuses_a_mistyped_one() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let mut tallied: Tallied = Tallied::default();

  // A mistyped verb goes to the group's own command, which refuses it in the model's words, the nearest verb after.
  assert_eq!(
    run(&registry, &mut tallied, "tally ad 3"),
    ConsoleAnswer::fail("'ad' is past what tally takes; did you mean 'tally add'?")
  );
  assert_eq!(
    run(&registry, &mut tallied, "tally rest"),
    ConsoleAnswer::fail("'rest' is past what tally takes; did you mean 'tally reset'?")
  );
  assert_eq!(
    run(&registry, &mut tallied, "tally dad 3"),
    ConsoleAnswer::fail("'dad' is past what tally takes; did you mean 'tally add'?"),
    "two neighbouring letters swapped are one edit, in reach of a short verb"
  );
  assert_eq!(
    run(&registry, &mut tallied, "tally zzzz"),
    ConsoleAnswer::fail("'zzzz' is past what tally takes"),
    "a word far from every verb is refused alone"
  );
  assert_eq!(
    run(&registry, &mut tallied, "tally add 0"),
    ConsoleAnswer::fail("amount is 0, past its bounds 1 to 9"),
    "a verb's own refusal suggests none"
  );
  assert_eq!(
    run(&registry, &mut tallied, "bump twice"),
    ConsoleAnswer::fail("'twice' is past what bump takes"),
    "a lone command's words are its own, near no verb"
  );
}

#[test]
fn answers_a_groups_name_alone_with_its_verbs_where_no_command_is_its_own() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let mut tallied: Tallied = Tallied::default();
  let shelf: Vec<&str> = vec![
    "shelf - lists its commands: clear, list",
    "  shelf clear - clears the shelf",
    "  shelf list - lists the shelf",
  ];

  assert_eq!(
    run(&registry, &mut tallied, "shelf"),
    ConsoleAnswer::succeed(shelf.iter().map(|line| String::from(*line)).collect())
  );
  assert_eq!(run(&registry, &mut tallied, "help shelf").lines, shelf);
  assert_eq!(
    run(&registry, &mut tallied, "shelf dust"),
    ConsoleAnswer::fail("'dust' is no command of shelf; it has clear, list")
  );
}

#[test]
fn lists_a_group_once_with_its_verbs_under_it_and_helps_with_each_verb() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let mut tallied: Tallied = Tallied::default();

  assert_eq!(
    run(&registry, &mut tallied, "help").lines,
    [
      "help [name] - the commands; with a command's or a variable's name, what it takes",
      "bump - counts up",
      "shelf - lists its commands: clear, list",
      "  shelf clear - clears the shelf",
      "  shelf list - lists the shelf",
      "tally - shows the tally",
      "  tally add <amount> - adds to the tally",
      "  tally reset - sets the tally to nought",
      "<variable> shows it, <variable> <value> sets it",
    ]
  );
  assert_eq!(
    run(&registry, &mut tallied, "help tally").lines,
    [
      "tally - shows the tally",
      "  tally add <amount> - adds to the tally",
      "  tally reset - sets the tally to nought",
    ]
  );
  assert_eq!(
    run(&registry, &mut tallied, "help  tally add").lines,
    ["tally add <amount> - adds to the tally"]
  );
  assert_eq!(
    run(&registry, &mut tallied, "help tally boo"),
    ConsoleAnswer::fail("'boo' is no command of tally; it has add, reset")
  );
  assert_eq!(
    run(&registry, &mut tallied, "help bump twice"),
    ConsoleAnswer::fail("'twice' is past what help takes: one command or variable")
  );
}

#[test]
fn completes_a_groups_name_then_its_verb_then_the_verbs_words() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let tallied: Tallied = Tallied::default();
  let complete = |line: &str| registry.complete(&tallied, line);

  assert_eq!(names(&complete("t")), ["tally"], "a group is offered once");
  assert_eq!(complete("t").choices[0].hint, "shows the tally");
  assert_eq!(complete("sh").choices[0].hint, "lists its commands: clear, list");
  assert_eq!(names(&complete("tally ")), ["add", "reset"]);
  assert_eq!(complete("tally ").choices[0].hint, "<amount> - adds to the tally");
  assert_eq!(complete("tally a").line, "tally add ");
  assert_eq!(complete("shelf c").line, "shelf clear ");
  assert_eq!(complete("tally add 3").choices, Vec::new());
  assert_eq!(complete("help ta").line, "help tally ");
  assert_eq!(complete("help tally r").line, "help tally reset ");
  assert_eq!(complete("help tally reset ").choices, Vec::new());
}

#[test]
fn runs_a_groups_verb_from_values_by_its_whole_name_and_finds_what_builds_hold_a_line() {
  let registry: ConsoleRegistry<Tallied> = create_registry();
  let mut tallied: Tallied = Tallied::default();
  let values: CommandValues =
    CommandValues::read_json(&TallyAdd::signature(), &json!({ "amount": 4 })).expect("values");

  assert_eq!(
    registry
      .execute_values(&mut tallied, "tally add", &values)
      .try_answer(std::time::Instant::now()),
    Some(&ConsoleAnswer::succeed(vec![String::from("at 4")]))
  );
  assert_eq!(
    registry.find_availability("tally add 4"),
    Some(CommandAvailability::Cheat)
  );
  assert_eq!(registry.find_availability("tally"), Some(CommandAvailability::Shipping));
  assert_eq!(
    registry.find_availability("help tally add"),
    Some(CommandAvailability::Shipping)
  );
  assert_eq!(
    registry.find_availability("shelf list"),
    Some(CommandAvailability::Development)
  );
  assert_eq!(
    registry.find_availability("shelf"),
    None,
    "a group's name alone is no command"
  );
}
