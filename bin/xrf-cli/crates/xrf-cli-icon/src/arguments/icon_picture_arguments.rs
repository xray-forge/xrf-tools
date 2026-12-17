use clap::{Arg, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_icon_renderer::{IconPreset, IconSettings, IconView};

/// `--density` and `--look`, which decide an icon's picture whatever it is of.
pub(crate) struct IconPictureArguments;

impl IconPictureArguments {
  const DENSITY: &'static str = "density";
  const LOOK: &'static str = "look";

  /// The densest a cell is drawn: the largest item is then a few thousand pixels across, as many as a texture needs.
  const MOST_DENSITY: u32 = 400;

  const LOOKS: &'static [ArgumentChoice<IconPreset>] = &[
    ArgumentChoice::new("neutral", IconPreset::Neutral),
    ArgumentChoice::new("warm", IconPreset::Warm),
    ArgumentChoice::new("dark-metal", IconPreset::DarkMetal),
  ];

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::DENSITY)
          .help("Pixels an inventory cell is drawn with on each side; the game's own sheet has 50")
          .long(Self::DENSITY)
          .default_value(IconSettings::DEFAULT_DENSITY.to_string())
          .value_parser(value_parser!(u32).range(1..=i64::from(Self::MOST_DENSITY))),
      )
      .arg(
        Arg::new(Self::LOOK)
          .help(
            "How it is lit: neutral keeps a texture's own colours, warm adds an orange edge, dark-metal suits \
             blackened guns",
          )
          .long(Self::LOOK)
          .default_value("neutral")
          .value_parser(ArgumentChoice::parser(Self::LOOKS)),
      )
  }

  /// The settings asked for, of an icon seen as `view`.
  pub(crate) fn of(matches: &ArgMatches, view: IconView) -> IconSettings {
    IconSettings {
      view,
      look: matches
        .get_one::<IconPreset>(Self::LOOK)
        .expect("Expected the look to default")
        .get_look(),
      density: *matches
        .get_one::<u32>(Self::DENSITY)
        .expect("Expected the density to default"),
    }
  }
}
