use std::path::PathBuf;

use clap::ArgMatches;
use clap::error::ErrorKind;
use xrf_cli_core::command::GenericCommand;
use xrf_error::XrfResult;
use xrf_level_map_renderer::{LevelMapLook, LevelMapRequest, LevelMapVolume};
use xrf_level_source::{
  LevelConsoleDefaults, LevelEntry, LevelMapArea, LevelMapDescription, LevelMapPart, LevelSource,
};
use xrf_renderer_contract::RenderWaterMode;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::arguments::{LevelMapLookArguments, LevelMapRequestArguments};
use crate::render_map::RenderMapCommand;

const VOLUME: LevelMapVolume = LevelMapVolume {
  area: new_area(-900.0, 900.0),
  bottom: -50.0,
  top: 150.0,
};

const PLACED: LevelMapArea = new_area(-600.0, 600.0);

const fn new_area(min: f32, max: f32) -> LevelMapArea {
  LevelMapArea {
    min_x: min,
    min_z: min,
    max_x: max,
    max_z: max,
  }
}

fn read(words: &[&str]) -> Result<ArgMatches, clap::Error> {
  RenderMapCommand
    .init()
    .try_get_matches_from([["render-map", "tree", "-l", "zaton", "-d", "maps"].as_slice(), words].concat())
}

fn request(words: &[&str], placed: Option<LevelMapArea>) -> LevelMapRequest {
  let matches: ArgMatches = read(words).expect("the line reads");
  let area: Option<LevelMapArea> =
    LevelMapRequestArguments::choose_area(&matches, placed).expect("the level has the area");

  LevelMapRequestArguments::of(&matches, area, &VOLUME)
}

#[test]
fn covers_the_levels_own_map_or_everything_where_it_has_none() {
  assert_eq!(request(&[], Some(PLACED)).area, PLACED);
  assert_eq!(request(&[], None).area, VOLUME.area);
  assert_eq!(request(&["--area", "level-geometry"], Some(PLACED)).area, VOLUME.area);
  assert_eq!(
    request(&["--rect", "-1,-2,3,4"], Some(PLACED)).area,
    LevelMapArea {
      min_x: -1.0,
      min_z: -2.0,
      max_x: 3.0,
      max_z: 4.0,
    }
  );

  let asked: ArgMatches = read(&["--area", "level-map"]).unwrap();

  assert!(
    LevelMapRequestArguments::choose_area(&asked, None).is_err(),
    "a map asked for by name is not replaced by another area"
  );
}

#[test]
fn draws_every_height_unless_one_is_given() {
  let whole: LevelMapRequest = request(&[], None);
  let cut: LevelMapRequest = request(&["--bottom", "-4.5"], None);

  assert_eq!((whole.bottom, whole.top), (-50.0, 150.0));
  assert_eq!((cut.bottom, cut.top), (-4.5, 150.0));
}

#[test]
fn refuses_a_size_and_heights_that_no_level_has_a_map_of() {
  let check = |words: &[&str]| LevelMapRequestArguments::check(&read(words).expect("the line reads"));

  assert!(check(&[]).is_ok());
  assert!(check(&["--size", "1920", "--supersampling", "4"]).is_ok());
  assert!(check(&["--size", "2048", "--supersampling", "4"]).is_err());
  assert!(check(&["--top", "-9"]).is_ok());
  assert!(check(&["--bottom", "3", "--top", "3"]).is_err());
}

#[test]
fn finds_a_level_whatever_its_case_and_else_lists_those_there_are() -> XrfResult {
  let root: PathBuf = GeneratedResources::create_dir("xrf_cli_level/find_level")?;

  for level in ["jupiter", "zaton"] {
    let directory: PathBuf = root.join("levels").join(level);

    xrf_fs::create_dir_all(&directory)?;
    xrf_fs::write(directory.join("level"), [])?;
  }

  xrf_fs::write(
    root.join("levels/zaton/level.ltx"),
    "[level_map]\nbound_rect = -600, -615, 600\n",
  )?;

  let search: XraySearch = XrayVfsHost::default().search(&XrayRoots::one(root, XrayMountMode::Directory))?;
  let level: LevelEntry = RenderMapCommand::find_level(&search, "Zaton")?;

  assert_eq!(level.name, "zaton");
  assert!(
    RenderMapCommand::find_level(&search, "pripyat")
      .expect_err("no such level")
      .to_string()
      .ends_with("The given roots have jupiter, zaton")
  );
  assert!(
    LevelMapPart::read_checked(
      &LevelSource::Asset {
        logical_path: level.logical_path
      },
      &search
    )
    .is_err(),
    "a map placed wrongly is not taken for none"
  );

  Ok(())
}

#[test]
fn draws_the_default_look_and_changes_what_is_named() {
  let look = |words: &[&str]| -> LevelMapLook { LevelMapLookArguments::of(&read(words).expect("the line reads")) };

  assert_eq!(look(&[]), LevelMapLook::default());
  assert_eq!(
    look(&[
      "--show",
      "props",
      "--show",
      "lamps",
      "--hide",
      "water",
      "--hide",
      "lights",
      "--console",
      "r__exposure 2",
      "--console",
      "r__gamma 1.1",
      "--console",
      "r__exposure 1.75",
      "--water",
      "sky-reflection",
      "--weather",
      "clear",
      "--time",
      "06:30"
    ]),
    LevelMapLook {
      weather: Some(String::from("clear")),
      time: 6.5 * 3600.0,
      console: LevelConsoleDefaults {
        image_exposure: Some(1.75),
        image_gamma: Some(1.1),
        ..LevelConsoleDefaults::default()
      },
      is_watered: false,
      water_mode: RenderWaterMode::SkyReflection,
      is_lit: false,
      is_spawned_props: true,
      is_spawned_lamps: true,
      ..LevelMapLook::default()
    }
  );
  assert!(request(&["--show", "grass"], None).is_grassed);
}

#[test]
fn refuses_what_describes_no_map_as_a_usage_error() {
  for words in [
    ["--rect", "1,2,3"],
    ["--rect", "5,0,1,9"],
    ["--rect", "0,0,1,inf"],
    ["--top", "NaN"],
    ["--time", "24:00"],
    ["--time", "noon"],
    ["--console", "r__exposure 9"],
    ["--console", "r__brightness 1"],
    ["--console", "r2_ls_bloom_threshold 1"],
    ["--console", "r2_tonemap_adaptation 1"],
    ["--size", "0"],
    ["--size", "16385"],
  ] {
    let refused: clap::Error = read(&words).expect_err("no map");

    assert_eq!(refused.kind(), ErrorKind::ValueValidation, "{words:?}");
  }

  assert!(read(&["--area", "level-map", "--rect", "0,0,1,1"]).is_err());
}

#[test]
fn names_the_file_after_the_levels_own_map() {
  let place = |texture: Option<&str>| LevelMapDescription {
    area: PLACED,
    texture: texture.map(str::to_owned),
  };

  assert_eq!(
    RenderMapCommand::get_file_name("zaton", Some(&place(Some("map\\map_zaton_new")))),
    "map_zaton_new.png"
  );
  assert_eq!(
    RenderMapCommand::get_file_name("zaton", Some(&place(Some("map\\map_zaton.dds")))),
    "map_zaton.png"
  );
  assert_eq!(
    RenderMapCommand::get_file_name("zaton", Some(&place(None))),
    "map_zaton.png"
  );
  assert_eq!(RenderMapCommand::get_file_name("zaton", None), "map_zaton.png");
}
