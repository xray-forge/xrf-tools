use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconPreset, IconRenderConfig, IconSettings};

use crate::arguments::given_argument::GivenArgument;

/// `--density`, `--look` and `--set`, which decide an icon's picture whatever it is of.
pub(crate) struct IconPictureArguments;

impl IconPictureArguments {
  const DENSITY: &'static str = "density";
  const LOOK: &'static str = "look";
  const SET: &'static str = "set";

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
      .arg(
        Arg::new(Self::SET)
          .help(
            "One thing the icon is drawn by, named as a render section of the configs names it, such as \
             rim_intensity=3 or key_color=1,0.9,0.8; repeat for each, over every other flag",
          )
          .long(Self::SET)
          .value_name("key=value")
          .action(ArgAction::Append)
          .allow_hyphen_values(true),
      )
  }

  /// Changes `config` as the flags given ask: a look in place of its own, then each thing set. A flag left out changes
  /// nothing, whatever it defaults to.
  ///
  /// # Errors
  ///
  /// Returns an error for a thing set that no icon is drawn by, or to a value it does not take.
  pub(crate) fn apply(matches: &ArgMatches, config: &mut IconRenderConfig) -> XrfResult {
    if let Some(look) = GivenArgument::get::<IconPreset>(matches, Self::LOOK) {
      config.look = look.get_look();
    }

    let entries: Vec<(&str, &str)> = matches
      .get_many::<String>(Self::SET)
      .unwrap_or_default()
      .map(|entry| {
        entry
          .split_once('=')
          .map(|(key, value)| (key.trim(), value.trim()))
          .ok_or_else(|| XrfError::invalid(format!("--set takes a key and its value, as yaw=90, not '{entry}'")))
      })
      .collect::<XrfResult<_>>()?;

    config.apply(entries.into_iter()).map_err(XrfError::invalid)
  }

  /// Pixels a cell is drawn with.
  pub(crate) fn get_density(matches: &ArgMatches) -> u32 {
    *matches
      .get_one::<u32>(Self::DENSITY)
      .expect("Expected the density to default")
  }
}
