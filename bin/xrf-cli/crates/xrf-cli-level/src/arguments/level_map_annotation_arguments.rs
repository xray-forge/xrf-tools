use clap::builder::{PossibleValuesParser, TypedValueParser};
use clap::{Arg, ArgAction, ArgMatches, Command};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_level_presentation::{LEVEL_OBJECT_KINDS, LevelObjectKind};

/// Flags of a map's annotations: the kinds of object marked, their names, and where the marks go.
pub(crate) struct LevelMapAnnotationArguments;

/// Place of a map's annotations.
#[derive(Clone, Copy, Debug, PartialEq)]
enum AnnotationPlace {
  /// An SVG beside the map.
  Beside,
  /// The map itself.
  Over,
}

impl LevelMapAnnotationArguments {
  const ANNOTATE: &'static str = "annotate";
  const ANNOTATIONS: &'static str = "annotations";
  const LABEL: &'static str = "label";

  const PLACES: [ArgumentChoice<AnnotationPlace>; 2] = [
    ArgumentChoice::explained(
      "beside",
      AnnotationPlace::Beside,
      "An SVG of the map's name and size, with a group for each kind",
    ),
    ArgumentChoice::explained("over", AnnotationPlace::Over, "Drawn into the map"),
  ];

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::ANNOTATE)
          .help("Kind of the level's objects to mark on the map. Repeatable")
          .long(Self::ANNOTATE)
          .action(ArgAction::Append)
          .value_parser(Self::parse_kind()),
      )
      .arg(
        Arg::new(Self::ANNOTATIONS)
          .help("Where the marks of --annotate go")
          .long(Self::ANNOTATIONS)
          .default_value(Self::PLACES[0].name)
          .requires(Self::ANNOTATE)
          .value_parser(ArgumentChoice::parser(&Self::PLACES)),
      )
      .arg(
        Arg::new(Self::LABEL)
          .help(
            "Name the other marked objects too. Smart terrains always have their names, level changers the level they \
             lead to, and graph points their vertex",
          )
          .long(Self::LABEL)
          .action(ArgAction::SetTrue)
          .requires(Self::ANNOTATE),
      )
  }

  /// Returns the kinds of object to mark; none for a map without annotations.
  pub(crate) fn get_kinds(matches: &ArgMatches) -> Vec<LevelObjectKind> {
    matches
      .get_many::<LevelObjectKind>(Self::ANNOTATE)
      .unwrap_or_default()
      .copied()
      .collect()
  }

  /// Returns whether the annotations are a file of their own, beside the map.
  pub(crate) fn is_beside(matches: &ArgMatches) -> bool {
    matches.contains_id(Self::ANNOTATE)
      && matches.get_one::<AnnotationPlace>(Self::ANNOTATIONS) == Some(&AnnotationPlace::Beside)
  }

  pub(crate) fn is_labelled(matches: &ArgMatches) -> bool {
    matches.get_flag(Self::LABEL)
  }

  /// Returns a parser from the ids of the kind table to their kinds.
  fn parse_kind() -> impl TypedValueParser<Value = LevelObjectKind> {
    PossibleValuesParser::new(LEVEL_OBJECT_KINDS.iter().map(|entry| entry.id)).map(|id: String| {
      LEVEL_OBJECT_KINDS
        .iter()
        .find(|entry| entry.id == id)
        .expect("Expected every possible value to be an id of the table")
        .kind
    })
  }
}
