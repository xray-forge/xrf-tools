use clap::{Arg, ArgAction, ArgMatches, Command, value_parser};
use xrf_cli_core::arguments::ArgumentChoice;
use xrf_level_map_renderer::LevelMapLook;
use xrf_level_source::LevelConsoleDefaults;
use xrf_renderer_contract::RenderWaterMode;

/// Flags of what a map shows and what lights it: `--weather`, `--time`, `--console`, `--water`, `--show`
/// and `--hide`.
pub(crate) struct LevelMapLookArguments;

/// Thing that a map leaves out by default.
#[derive(Clone, Copy, Debug, PartialEq)]
enum ShownThing {
  Props,
  Items,
  Weapons,
  Lamps,
  Grass,
}

/// Thing that a map shows by default.
#[derive(Clone, Copy, Debug, PartialEq)]
enum HiddenThing {
  Water,
  Shadows,
  Lights,
  Wallmarks,
}

impl LevelMapLookArguments {
  const WEATHER: &'static str = "weather";
  const TIME: &'static str = "time";
  const CONSOLE: &'static str = "console";
  const WATER: &'static str = "water";
  const SHOW: &'static str = "show";
  const HIDE: &'static str = "hide";

  const WATERS: [ArgumentChoice<RenderWaterMode>; 2] = [
    ArgumentChoice::explained(
      "flat-color",
      RenderWaterMode::FlatColor,
      "The average colour of the water's texture",
    ),
    ArgumentChoice::explained(
      "sky-reflection",
      RenderWaterMode::SkyReflection,
      "The engine's water, which reflects the sky and is nearly black from above",
    ),
  ];

  const SHOWN: [ArgumentChoice<ShownThing>; 5] = [
    ArgumentChoice::explained(
      "props",
      ShownThing::Props,
      "Spawned objects such as doors, crates and cars",
    ),
    ArgumentChoice::explained("items", ShownThing::Items, "Items that lie on the level"),
    ArgumentChoice::explained("weapons", ShownThing::Weapons, "Weapons that lie on the level"),
    ArgumentChoice::explained("lamps", ShownThing::Lamps, "Models of the level's lamps"),
    ArgumentChoice::explained(
      "grass",
      ShownThing::Grass,
      "Grass, which the engine's own maps never have",
    ),
  ];

  const HIDDEN: [ArgumentChoice<HiddenThing>; 4] = [
    ArgumentChoice::explained("water", HiddenThing::Water, "Water, to see the ground beneath it"),
    ArgumentChoice::explained("shadows", HiddenThing::Shadows, "Shadows of the sun and the lamps"),
    ArgumentChoice::explained(
      "lights",
      HiddenThing::Lights,
      "Light of lamps and campfires, which leaves that of the weather",
    ),
    ArgumentChoice::explained(
      "wallmarks",
      HiddenThing::Wallmarks,
      "Marks laid over surfaces, such as road signs",
    ),
  ];

  pub(crate) fn declare(command: Command) -> Command {
    command
      .arg(
        Arg::new(Self::WEATHER)
          .help("Weather cycle that lights the map. By default 'map', or the level's own where the game has none")
          .long(Self::WEATHER)
          .value_parser(value_parser!(String)),
      )
      .arg(
        Arg::new(Self::TIME)
          .help("Time of day, as hours and minutes")
          .long(Self::TIME)
          .value_name("HH:MM")
          .default_value(Self::format_time(LevelMapLook::NOON))
          .value_parser(Self::parse_time),
      )
      .arg(
        Arg::new(Self::CONSOLE)
          .help(
            "Console command of the game that changes the light or the colours, such as 'r__exposure 1.75', over those \
             the game ships. Repeatable. Takes r__exposure, r__gamma, r__saturation, r__color_grading, r2_tonemap, \
             r2_tonemap_amount, r2_tonemap_middlegray, r2_tonemap_lowlum, r2_sun_lumscale, \
             r2_sun_lumscale_hemi and r2_sun_lumscale_amb",
          )
          .long(Self::CONSOLE)
          .value_name("COMMAND")
          .action(ArgAction::Append)
          .value_parser(Self::parse_console),
      )
      .arg(
        Arg::new(Self::WATER)
          .help("How water is drawn")
          .long(Self::WATER)
          .default_value(Self::WATERS[0].name)
          .value_parser(ArgumentChoice::parser(&Self::WATERS)),
      )
      .arg(
        Arg::new(Self::SHOW)
          .help("Thing to draw that a map leaves out. Repeatable")
          .long(Self::SHOW)
          .action(ArgAction::Append)
          .value_parser(ArgumentChoice::parser(&Self::SHOWN)),
      )
      .arg(
        Arg::new(Self::HIDE)
          .help("Thing to leave out that a map draws. Repeatable")
          .long(Self::HIDE)
          .action(ArgAction::Append)
          .value_parser(ArgumentChoice::parser(&Self::HIDDEN)),
      )
  }

  pub(crate) fn of(matches: &ArgMatches) -> LevelMapLook {
    let is_hidden = |thing: HiddenThing| -> bool {
      matches
        .get_many::<HiddenThing>(Self::HIDE)
        .unwrap_or_default()
        .any(|it| *it == thing)
    };

    LevelMapLook {
      weather: matches.get_one::<String>(Self::WEATHER).cloned(),
      time: *matches.get_one::<f32>(Self::TIME).expect("Expected a time"),
      console: matches
        .get_many::<LevelConsoleDefaults>(Self::CONSOLE)
        .unwrap_or_default()
        .fold(LevelConsoleDefaults::default(), |console, command| {
          command.clone().over(console)
        }),
      is_watered: !is_hidden(HiddenThing::Water),
      water_mode: *matches
        .get_one::<RenderWaterMode>(Self::WATER)
        .expect("Expected a water"),
      is_shadowed: !is_hidden(HiddenThing::Shadows),
      is_lit: !is_hidden(HiddenThing::Lights),
      is_wallmarked: !is_hidden(HiddenThing::Wallmarks),
      is_spawned_props: Self::is_shown(matches, ShownThing::Props),
      is_spawned_items: Self::is_shown(matches, ShownThing::Items),
      is_spawned_weapons: Self::is_shown(matches, ShownThing::Weapons),
      is_spawned_lamps: Self::is_shown(matches, ShownThing::Lamps),
    }
  }

  /// Returns whether grass is shown, which the request of a map says rather than its look.
  pub(crate) fn is_grassed(matches: &ArgMatches) -> bool {
    Self::is_shown(matches, ShownThing::Grass)
  }

  fn is_shown(matches: &ArgMatches, thing: ShownThing) -> bool {
    matches
      .get_many::<ShownThing>(Self::SHOW)
      .unwrap_or_default()
      .any(|it| *it == thing)
  }

  /// Parses a console command that changes a map.
  fn parse_console(text: &str) -> Result<LevelConsoleDefaults, String> {
    let command: LevelConsoleDefaults = LevelConsoleDefaults::parse_command(text).map_err(|error| error.to_string())?;
    let is_bloom: bool =
      command.bloom_threshold.is_some() || command.bloom_radius.is_some() || command.bloom_strength.is_some();

    if is_bloom {
      return Err(String::from("a map has no bloom"));
    }

    if command.tonemap_adaptation.is_some() {
      return Err(String::from("a map holds one exposure, so its adaptation has no speed"));
    }

    Ok(command)
  }

  /// Writes seconds since midnight as [`Self::parse_time`] reads them.
  fn format_time(seconds: f32) -> String {
    let minutes: u32 = (seconds / 60.0) as u32;

    format!("{:02}:{:02}", minutes / 60, minutes % 60)
  }

  /// Parses a time of day such as `06:30` to seconds since midnight.
  fn parse_time(text: &str) -> Result<f32, String> {
    text
      .split_once(':')
      .and_then(|(hours, minutes)| Some((hours.parse::<u8>().ok()?, minutes.parse::<u8>().ok()?)))
      .filter(|(hours, minutes)| *hours < 24 && *minutes < 60)
      .map(|(hours, minutes)| (f32::from(hours) * 60.0 + f32::from(minutes)) * 60.0)
      .ok_or_else(|| String::from("expected hours and minutes, from 00:00 to 23:59"))
  }
}
