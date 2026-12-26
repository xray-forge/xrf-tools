use clap::{Arg, ArgMatches, Command};
use xrf_icon_renderer::IconView;
use xrf_setting_schema::{SettingKind, SettingNumber, SettingSchema};

use crate::arguments::given_argument::GivenArgument;

/// View flags of a model: `--yaw`, `--pitch`, `--roll`, `--fov` and `--margin`, bounded as the settings of [`IconView`]
/// declare.
pub(crate) struct IconViewArguments;

impl IconViewArguments {
  const YAW: &'static str = "yaw";
  const PITCH: &'static str = "pitch";
  const ROLL: &'static str = "roll";
  const FIELD_OF_VIEW: &'static str = "fov";
  const MARGIN: &'static str = "margin";

  /// Declares the flags, with `defaults` as the shown defaults, or without them when they differ by item.
  pub(crate) fn declare(command: Command, defaults: Option<IconView>) -> Command {
    let read = |get: fn(&IconView) -> f32| -> Option<f32> { defaults.as_ref().map(get) };

    command
      .arg(Self::create(
        Self::YAW,
        "yaw",
        read(|view| view.yaw),
        "Angle of the viewer around the model in degrees",
      ))
      .arg(Self::create(
        Self::PITCH,
        "pitch",
        read(|view| view.pitch),
        "Angle of the viewer above the model in degrees",
      ))
      .arg(Self::create(
        Self::ROLL,
        "roll",
        read(|view| view.roll),
        "Counter-clockwise turn of the model on the picture in degrees",
      ))
      .arg(Self::create(
        Self::FIELD_OF_VIEW,
        "fieldOfView",
        read(|view| view.field_of_view),
        "Field of view in degrees, with 0 for a parallel projection",
      ))
      .arg(Self::create(
        Self::MARGIN,
        "margin",
        read(|view| view.margin),
        "Share of the picture left empty along each edge",
      ))
  }

  /// Applies the given flags to `view`; a flag left at its default changes nothing.
  pub(crate) fn apply(matches: &ArgMatches, view: &mut IconView) {
    for (name, value) in [
      (Self::YAW, &mut view.yaw),
      (Self::PITCH, &mut view.pitch),
      (Self::ROLL, &mut view.roll),
      (Self::FIELD_OF_VIEW, &mut view.field_of_view),
      (Self::MARGIN, &mut view.margin),
    ] {
      if let Some(given) = GivenArgument::get::<f32>(matches, name) {
        *value = given;
      }
    }
  }

  /// Creates the flag `name` with the bounds of the view setting `key`.
  fn create(name: &'static str, key: &str, default: Option<f32>, help: &str) -> Arg {
    let SettingNumber { min, max, .. } = Self::find_bounds(key);

    let argument: Arg = Arg::new(name)
      .help(format!("{help}, {min} to {max}"))
      .long(name)
      .allow_negative_numbers(true)
      .value_parser(move |text: &str| -> Result<f32, String> {
        text
          .parse::<f32>()
          .ok()
          .filter(|value| (min..=max).contains(value))
          .ok_or_else(|| format!("expected a number from {min} to {max}"))
      });

    match default {
      Some(default) => argument.default_value(default.to_string()),
      None => argument,
    }
  }

  fn find_bounds(key: &str) -> SettingNumber {
    match IconView::describe().find_field([key]).map(|field| field.kind.clone()) {
      Some(SettingKind::Number(number)) => number,
      _ => unreachable!("a view's '{key}' is a number"),
    }
  }
}
