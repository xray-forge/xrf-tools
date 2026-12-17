use clap::ArgMatches;
use clap::error::ErrorKind;
use xrf_cli_core::command::GenericCommand;
use xrf_icon_renderer::{IconPreset, IconSettings, IconView};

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

#[test]
fn draws_by_the_default_view_and_look_unless_told_otherwise() {
  let settings = |words: &[&str]| -> IconSettings {
    let matches: ArgMatches = read(words).expect("the line reads");

    IconPictureArguments::of(&matches, IconViewArguments::of(&matches))
  };

  assert_eq!(
    settings(&[]),
    IconSettings {
      view: IconView::default(),
      look: IconPreset::Neutral.get_look(),
      density: IconSettings::DEFAULT_DENSITY,
    }
  );

  let asked: IconSettings = settings(&["--yaw", "-90", "--look", "dark-metal", "--density", "200"]);

  assert_eq!(asked.view.yaw, -90.0);
  assert_eq!(asked.look, IconPreset::DarkMetal.get_look());
  assert_eq!(asked.density, 200);
}

#[test]
fn refuses_a_view_past_its_bounds_as_a_usage_error() {
  let refused: clap::Error = read(&["--pitch", "91"]).expect_err("past straight above");

  assert_eq!(refused.kind(), ErrorKind::ValueValidation);
  assert!(refused.to_string().contains("-90 to 90"), "{refused}");
}
