use clap::ArgMatches;
use clap::error::ErrorKind;
use xrf_cli_core::command::GenericCommand;
use xrf_error::XrfResult;
use xrf_icon_renderer::{IconPreset, IconQuality, IconRenderConfig, IconView};

use crate::arguments::{IconPictureArguments, IconViewArguments};
use crate::render::RenderCommand;

fn read(words: &[&str]) -> Result<ArgMatches, clap::Error> {
  RenderCommand.init().try_get_matches_from(
    [
      ["render", "a.ogf", "-d", "a.png", "--columns", "2", "--rows", "1"].as_slice(),
      words,
    ]
    .concat(),
  )
}

/// What `words` make of an icon drawn as `config` says before them.
fn apply(words: &[&str], mut config: IconRenderConfig) -> XrfResult<IconRenderConfig> {
  let matches: ArgMatches = read(words).expect("the line reads");

  IconViewArguments::apply(&matches, &mut config.view);
  IconPictureArguments::apply(&matches, &mut config)?;

  Ok(config)
}

#[test]
fn changes_only_what_a_flag_is_given_for_whatever_the_rest_default_to() {
  let mut configured: IconRenderConfig = IconRenderConfig::from(IconView::default());

  configured.view.yaw = 12.0;
  configured.view.pitch = 34.0;
  configured.look = IconPreset::Warm.get_look();

  assert_eq!(apply(&[], configured.clone()).unwrap(), configured);

  let turned: IconRenderConfig = apply(&["--yaw", "-90"], configured.clone()).unwrap();

  assert_eq!((turned.view.yaw, turned.view.pitch), (-90.0, 34.0));
  assert_eq!(turned.look, configured.look);

  let neutral: IconRenderConfig = apply(&["--look", "neutral"], configured).unwrap();

  assert_eq!(
    neutral.look,
    IconPreset::Neutral.get_look(),
    "a flag given its own default is given"
  );
  assert_eq!(
    IconPictureArguments::get_quality(&read(&["--density", "200"]).unwrap(), 50),
    IconQuality::of_density(200)
  );
}

#[test]
fn sets_each_thing_named_as_a_section_names_it_over_the_other_flags() {
  let start = || IconRenderConfig::from(IconView::default());
  let set: IconRenderConfig = apply(
    &[
      "--set",
      "rim_intensity=5",
      "--set",
      "yaw=-10",
      "--look",
      "warm",
      "--yaw",
      "40",
    ],
    start(),
  )
  .unwrap();

  assert_eq!(set.look.rim.intensity, 5.0);
  assert_eq!(set.look.rim.color, IconPreset::Warm.get_look().rim.color);
  assert_eq!(set.view.yaw, -10.0);

  for wrong in ["yaw", "yaww=1", "yaw=999"] {
    assert!(apply(&["--set", wrong], start()).is_err(), "{wrong}");
  }
}

#[test]
fn refuses_a_view_past_its_bounds_as_a_usage_error() {
  let refused: clap::Error = read(&["--pitch", "91"]).expect_err("past straight above");

  assert_eq!(refused.kind(), ErrorKind::ValueValidation);
  assert!(refused.to_string().contains("-90 to 90"), "{refused}");
}
