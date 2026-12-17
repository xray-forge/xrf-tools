use clap::{Arg, ArgMatches, Command};
use xrf_icon_renderer::IconView;
use xrf_setting_schema::{SettingKind, SettingNumber, SettingSchema};

/// `--yaw`, `--pitch`, `--roll`, `--fov` and `--margin`: how a model is turned, each held to the bounds the view's own
/// settings declare.
pub(crate) struct IconViewArguments;

impl IconViewArguments {
  const YAW: &'static str = "yaw";
  const PITCH: &'static str = "pitch";
  const ROLL: &'static str = "roll";
  const FIELD_OF_VIEW: &'static str = "fov";
  const MARGIN: &'static str = "margin";

  pub(crate) fn declare(command: Command) -> Command {
    let view: IconView = IconView::default();

    command
      .arg(Self::create(
        Self::YAW,
        "yaw",
        view.yaw,
        "Degrees the viewer stands around the model",
      ))
      .arg(Self::create(
        Self::PITCH,
        "pitch",
        view.pitch,
        "Degrees the viewer stands above the model",
      ))
      .arg(Self::create(
        Self::ROLL,
        "roll",
        view.roll,
        "Degrees the model is turned counter-clockwise on the picture",
      ))
      .arg(Self::create(
        Self::FIELD_OF_VIEW,
        "fieldOfView",
        view.field_of_view,
        "Degrees of the lens, zero for parallel rays",
      ))
      .arg(Self::create(
        Self::MARGIN,
        "margin",
        view.margin,
        "Share of the picture kept empty along each edge",
      ))
  }

  /// The view asked for.
  pub(crate) fn of(matches: &ArgMatches) -> IconView {
    let read = |name: &str| -> f32 { *matches.get_one::<f32>(name).expect("Expected the view to default") };

    IconView {
      yaw: read(Self::YAW),
      pitch: read(Self::PITCH),
      roll: read(Self::ROLL),
      field_of_view: read(Self::FIELD_OF_VIEW),
      margin: read(Self::MARGIN),
    }
  }

  /// The flag `name`, `default` unless given, taking what the view's setting `key` takes.
  fn create(name: &'static str, key: &str, default: f32, help: &str) -> Arg {
    let SettingNumber { min, max, .. } = Self::find_bounds(key);

    Arg::new(name)
      .help(format!("{help}, {min} to {max}"))
      .long(name)
      .default_value(default.to_string())
      .allow_negative_numbers(true)
      .value_parser(move |text: &str| -> Result<f32, String> {
        text
          .parse::<f32>()
          .ok()
          .filter(|value| (min..=max).contains(value))
          .ok_or_else(|| format!("expected a number from {min} to {max}"))
      })
  }

  fn find_bounds(key: &str) -> SettingNumber {
    match IconView::describe().find_field([key]).map(|field| field.kind.clone()) {
      Some(SettingKind::Number(number)) => number,
      _ => unreachable!("a view's '{key}' is a number"),
    }
  }
}
