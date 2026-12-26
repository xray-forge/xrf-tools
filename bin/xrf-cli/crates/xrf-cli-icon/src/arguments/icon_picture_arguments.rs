use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_error::{XrfError, XrfResult};
use xrf_icon_renderer::{IconPreset, IconQuality, IconRenderConfig};

use crate::arguments::given_argument::GivenArgument;

/// Picture flags of any icon: `--density`, `--look` and `--set`.
pub(crate) struct IconPictureArguments;

impl IconPictureArguments {
  const DENSITY: &'static str = "density";
  const LOOK: &'static str = "look";
  const SET: &'static str = "set";

  /// Highest density, in pixels per cell. The largest item is then a few thousand pixels across, as many as a texture
  /// needs.
  const MOST_DENSITY: u32 = 400;

  const LOOKS: &'static [ArgumentChoice<IconPreset>] = &[
    ArgumentChoice::new("neutral", IconPreset::Neutral),
    ArgumentChoice::new("warm", IconPreset::Warm),
    ArgumentChoice::new("dark-metal", IconPreset::DarkMetal),
  ];

  /// Declares the flags, with `density` as the shown default, or without one when it depends on the tree.
  pub(crate) fn declare(command: Command, density: Option<u32>) -> Command {
    command
      .arg(Self::create_density(density))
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

  /// Applies the given flags to `config`: the look first, then each `--set` entry. A flag left at its default changes
  /// nothing.
  ///
  /// # Errors
  ///
  /// Returns an error when `--set` names an unknown key or a value the key does not take.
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

  /// Returns the best quality at the given density, or at `fallback` pixels per cell when there is none.
  pub(crate) fn get_quality(matches: &ArgMatches, fallback: u32) -> IconQuality {
    IconQuality::of_density(matches.get_one::<u32>(Self::DENSITY).copied().unwrap_or(fallback))
  }

  fn create_density(default: Option<u32>) -> Arg {
    let argument: Arg = Arg::new(Self::DENSITY)
      .long(Self::DENSITY)
      .value_parser(value_parser!(u32).range(1..=i64::from(Self::MOST_DENSITY)));

    match default {
      Some(default) => argument
        .help("Pixels an inventory cell is drawn with on each side; the game's own sheet has 50")
        .default_value(default.to_string()),
      None => argument.help(
        "Pixels an inventory cell spans on each side; as many as the configs say by default, and X-Ray engines read \
         only 50",
      ),
    }
  }
}
