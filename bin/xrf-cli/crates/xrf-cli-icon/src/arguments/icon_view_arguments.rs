use clap::{Arg, ArgMatches, Command};
use xrf_icon_renderer::IconView;
use xrf_setting_schema::{SettingKind, SettingNumber, SettingSchema};

use crate::arguments::given_argument::GivenArgument;

/// `--yaw`, `--pitch`, `--roll`, `--fov` and `--margin`: how a model is turned, each held to the bounds the view's own
/// settings declare.
pub(crate) struct IconViewArguments;

impl IconViewArguments {
  const YAW: &'static str = "yaw";
  const PITCH: &'static str = "pitch";
  const ROLL: &'static str = "roll";
  const FIELD_OF_VIEW: &'static str = "fov";
  const MARGIN: &'static str = "margin";

  /// Declares the flags, each shown at `defaults`, or at none where what it stands for differs by item.
  pub(crate) fn declare(command: Command, defaults: Option<IconView>) -> Command {
    let read = |get: fn(&IconView) -> f32| -> Option<f32> { defaults.as_ref().map(get) };

    command
      .arg(Self::create(
        Self::YAW,
        "yaw",
        read(|view| view.yaw),
        "Degrees the viewer stands around the model",
      ))
      .arg(Self::create(
        Self::PITCH,
        "pitch",
        read(|view| view.pitch),
        "Degrees the viewer stands above the model",
      ))
      .arg(Self::create(
        Self::ROLL,
        "roll",
        read(|view| view.roll),
        "Degrees the model is turned counter-clockwise on the picture",
      ))
      .arg(Self::create(
        Self::FIELD_OF_VIEW,
        "fieldOfView",
        read(|view| view.field_of_view),
        "Degrees of the lens, zero for parallel rays",
      ))
      .arg(Self::create(
        Self::MARGIN,
        "margin",
        read(|view| view.margin),
        "Share of the picture kept empty along each edge",
      ))
  }

  /// Changes `view` as the flags given ask; one left out changes nothing, whatever it defaults to.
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

  /// The flag `name`, shown at `default`, taking what the view's setting `key` takes.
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
