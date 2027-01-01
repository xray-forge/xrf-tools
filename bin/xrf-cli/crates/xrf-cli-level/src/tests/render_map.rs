use std::path::{Path, PathBuf};

use clap::ArgMatches;
use clap::error::ErrorKind;
use serde_json::{Value, json};
use xrf_cli_core::command::command_testing::run_command_with_result;
use xrf_cli_core::command::{CommandResult, GenericCommand};
use xrf_error::{XrfError, XrfResult};
use xrf_image::{Rgba, RgbaImage};
use xrf_level_map_renderer::{LevelMapLook, LevelMapRequest, LevelMapVolume};
use xrf_level_presentation::LevelObjectKind;
use xrf_level_source::{LevelConsoleDefaults, LevelEntry, LevelMapArea, LevelMapDescription, LevelSource};
use xrf_output::OutputOptions;
use xrf_renderer_contract::RenderWaterMode;
use xrf_testing::GeneratedResources;
use xrf_vfs::{XrayMountMode, XrayRoots, XraySearch, XrayVfsHost};

use crate::arguments::{
  LevelMapAnnotationArguments, LevelMapLookArguments, LevelMapOutputArguments, LevelMapRequestArguments,
  LevelSelectionArguments,
};
use crate::render_map::RenderMapCommand;
use crate::render_map::failed_level_map::FailedLevelMap;
use crate::render_map::level_map_files::LevelMapFiles;
use crate::render_map::level_map_run::LevelMapRun;
use crate::render_map::level_map_target::LevelMapTarget;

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

/// Writes a tree with a level for each of `levels`, which has geometry or not.
fn write_levels(name: &str, levels: &[(&str, bool)]) -> XrfResult<PathBuf> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("xrf_cli_level/{name}"))?;

  for (level, has_geometry) in levels {
    let directory: PathBuf = root.join("levels").join(level);

    xrf_fs::create_dir_all(&directory)?;
    xrf_fs::write(directory.join("level"), [])?;

    if *has_geometry {
      xrf_fs::write(directory.join("level.geom"), [])?;
    }
  }

  Ok(root)
}

/// Returns the names of the levels that `words` select in the tree at `root`.
fn select(root: &Path, words: &[&str]) -> XrfResult<Vec<String>> {
  let search: XraySearch =
    XrayVfsHost::default().search(&XrayRoots::one(root.to_path_buf(), XrayMountMode::Directory))?;
  let matches: ArgMatches = RenderMapCommand
    .init()
    .try_get_matches_from([["render-map", "tree", "-d", "maps"].as_slice(), words].concat())
    .expect("the line reads");

  Ok(
    LevelSelectionArguments::select(&matches, &search, &OutputOptions::default())?
      .into_iter()
      .map(|level| level.name)
      .collect(),
  )
}

fn request(words: &[&str], placed: Option<LevelMapArea>) -> LevelMapRequest {
  let matches: ArgMatches = read(words).expect("the line reads");
  let area: Option<LevelMapArea> =
    LevelMapRequestArguments::choose_area(&matches, "zaton", placed).expect("the level has the area");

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
    LevelMapRequestArguments::choose_area(&asked, "zaton", None).is_err(),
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
fn selects_levels_whatever_their_case_and_each_once() -> XrfResult {
  let root: PathBuf = write_levels("select_named", &[("jupiter", true), ("labx8", false), ("zaton", true)])?;

  assert_eq!(
    select(&root, &["-l", "Zaton", "-l", "jupiter", "-l", "zaton"])?,
    ["zaton", "jupiter"]
  );
  assert!(
    select(&root, &["-l", "zaton", "-l", "pripyat"])
      .expect_err("no such level")
      .to_string()
      .ends_with("The given roots have jupiter, labx8, zaton")
  );
  assert!(select(&root, &["-l", "labx8"]).is_err(), "it has no geometry");

  Ok(())
}

#[test]
fn selects_every_level_with_geometry() -> XrfResult {
  let root: PathBuf = write_levels("select_all", &[("zaton", true), ("labx8", false), ("jupiter", true)])?;
  let empty: PathBuf = write_levels("select_none", &[("labx8", false)])?;

  assert_eq!(select(&root, &["--all-levels"])?, ["jupiter", "zaton"]);
  assert!(select(&empty, &["--all-levels"]).is_err());

  Ok(())
}

#[test]
fn takes_named_levels_or_all_of_them() {
  let read = |words: &[&str]| {
    RenderMapCommand
      .init()
      .try_get_matches_from([["render-map", "tree", "-d", "maps"].as_slice(), words].concat())
      .map_err(|error| error.kind())
  };

  assert_eq!(read(&[]).unwrap_err(), ErrorKind::MissingRequiredArgument);
  assert_eq!(
    read(&["-l", "zaton", "--all-levels"]).unwrap_err(),
    ErrorKind::ArgumentConflict
  );
}

#[test]
fn refuses_a_map_placed_wrongly_rather_than_taking_it_for_none() -> XrfResult {
  let root: PathBuf = write_levels("placed_wrongly", &[("zaton", true)])?;

  xrf_fs::write(
    root.join("levels/zaton/level.ltx"),
    "[level_map]\nbound_rect = -600, -615, 600\n",
  )?;

  let search: XraySearch = XrayVfsHost::default().search(&XrayRoots::one(root, XrayMountMode::Directory))?;
  let level: LevelEntry = LevelEntry::list(&search)?.remove(0);

  assert!(LevelMapTarget::read(&read(&[]).expect("the line reads"), level, &search).is_err());

  Ok(())
}

#[test]
fn reports_every_level_that_fails() -> XrfResult {
  let root: PathBuf = write_levels("failing", &[("jupiter", true), ("zaton", true)])?;
  let run = |words: &[&str]| -> (String, Value) {
    let root: String = root.display().to_string();
    let line: Vec<String> = [
      "render-map",
      &root,
      "--source",
      "directory",
      "--dest",
      "maps",
      "--dry-run",
      "--json",
    ]
    .iter()
    .chain(words)
    .map(|word| String::from(*word))
    .collect();
    let (verdict, result): (CommandResult, Option<Value>) = run_command_with_result(&RenderMapCommand, &line);

    (
      verdict.expect_err("empty files are no level").to_string(),
      result.expect("the report comes with a failure"),
    )
  };

  let (error, report): (String, Value) = run(&["--all-levels"]);

  assert!(error.ends_with("2 of 2 maps were not made"), "{error}");
  assert_eq!(report["maps"], json!([]));
  assert_eq!(report["failed"][0]["level"], "jupiter");
  assert_eq!(report["failed"][1]["level"], "zaton");

  let (error, report): (String, Value) = run(&["-l", "zaton"]);

  assert!(
    error.contains(report["failed"][0]["reason"].as_str().expect("a reason")),
    "a level alone fails with its reason: {error}"
  );

  Ok(())
}

#[test]
fn refuses_levels_whose_maps_have_one_file() {
  let target = |level: &str, file: &str| LevelMapTarget {
    level: level.to_owned(),
    source: LevelSource::Asset {
      logical_path: String::new(),
    },
    area: None,
    files: LevelMapFiles {
      directory: PathBuf::from("maps"),
      map: file.to_owned(),
      annotations: None,
    },
  };

  assert!(LevelMapTarget::require_own_files(&[target("a", "map_a.png"), target("b", "map_b.png")]).is_ok());

  let error: String = LevelMapTarget::require_own_files(&[target("a", "map_a.png"), target("b", "MAP_A.png")])
    .expect_err("one file")
    .to_string();

  assert!(error.contains("a and b"), "{error}");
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
    ["--pixels-per-metre", "0"],
    ["--backdrop", "fff"],
    ["--backdrop", "+12345"],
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

  let name = |words: &[&str], placement: Option<&LevelMapDescription>| -> String {
    LevelMapFiles::of(&read(words).expect("the line reads"), "zaton", placement).map
  };

  assert_eq!(
    name(&["--format", "dds"], Some(&place(Some("map\\map_zaton_new")))),
    "map_zaton_new.dds"
  );
  assert_eq!(name(&[], Some(&place(Some("map\\map_zaton.dds")))), "map_zaton.png");
  assert_eq!(name(&[], Some(&place(None))), "map_zaton.png");
  assert_eq!(name(&[], None), "map_zaton.png");
}

#[test]
fn draws_at_a_scale_in_place_of_a_size() {
  assert_eq!(request(&["--pixels-per-metre", "1.5"], Some(PLACED)).long_side, 1800);
  assert_eq!(request(&["--pixels-per-metre", "1.5"], None).long_side, 2700);
  assert_eq!(
    read(&["--pixels-per-metre", "1", "--size", "2048"]).unwrap_err().kind(),
    ErrorKind::ArgumentConflict
  );

  let check = |scale: &str| {
    LevelMapRequestArguments::check_area(
      &read(&["--pixels-per-metre", scale]).expect("the line reads"),
      "zaton",
      &PLACED,
    )
  };

  assert!(check("13").is_ok());
  assert!(check("14").is_err(), "16800 pixels are past the limit");
}

#[test]
fn reads_a_backdrop_in_hex() {
  let backdrop = |words: &[&str]| LevelMapOutputArguments::get_backdrop(&read(words).expect("the line reads"));

  assert_eq!(backdrop(&["--backdrop", "20262b"]), Some([0x20, 0x26, 0x2b]));
  assert_eq!(backdrop(&["--backdrop", "#FFFFFF"]), Some([255, 255, 255]));
  assert_eq!(backdrop(&[]), None);
}

#[test]
fn writes_annotations_beside_the_map_unless_they_go_over_it() -> XrfResult {
  let root: PathBuf = write_levels("annotated", &[("zaton", true)])?;
  let search: XraySearch = XrayVfsHost::default().search(&XrayRoots::one(root, XrayMountMode::Directory))?;
  let level: LevelEntry = LevelEntry::list(&search)?.remove(0);
  let files = |words: &[&str]| -> XrfResult<Vec<String>> {
    let target: LevelMapTarget = LevelMapTarget::read(&read(words).expect("the line reads"), level.clone(), &search)?;

    Ok(target.files.list_names().map(str::to_owned).collect())
  };

  assert_eq!(files(&[])?, ["map_zaton.png"]);
  assert_eq!(files(&["--annotate", "patrols"])?, ["map_zaton.png", "map_zaton.svg"]);
  assert_eq!(
    files(&["--annotate", "patrols", "--annotations", "over"])?,
    ["map_zaton.png"]
  );

  for words in [["--annotations", "over"].as_slice(), &["--label"]] {
    assert_eq!(
      read(words).expect_err("nothing is annotated").kind(),
      ErrorKind::MissingRequiredArgument
    );
  }

  Ok(())
}

#[test]
fn marks_the_kinds_named() {
  let kinds = |words: &[&str]| LevelMapAnnotationArguments::get_kinds(&read(words).expect("the line reads"));

  assert_eq!(kinds(&[]), []);
  assert_eq!(
    kinds(&["--annotate", "ladders", "--annotate", "smart-terrains"]),
    [LevelObjectKind::Climbables, LevelObjectKind::SmartTerrains]
  );
  assert_eq!(
    read(&["--annotate", "Ladders"]).expect_err("no such kind").kind(),
    ErrorKind::InvalidValue
  );
}

#[test]
fn refuses_to_replace_annotations_alone() -> XrfResult {
  let root: PathBuf = write_levels("annotations_there", &[("zaton", true)])?;
  let maps: PathBuf = root.join("maps");

  xrf_fs::create_dir_all(&maps)?;
  xrf_fs::write(maps.join("map_zaton.svg"), [])?;

  let (root, maps): (String, String) = (root.display().to_string(), maps.display().to_string());
  let run = |words: &[&str]| -> String {
    let line: Vec<String> = [
      "render-map",
      &root,
      "--source",
      "directory",
      "-l",
      "zaton",
      "--dest",
      &maps,
      "--dry-run",
    ]
    .iter()
    .chain(words)
    .map(|word| String::from(*word))
    .collect();

    run_command_with_result(&RenderMapCommand, &line)
      .0
      .expect_err("an empty file is no level")
      .to_string()
  };

  assert!(run(&["--annotate", "patrols"]).contains("already holds what this run writes (map_zaton.svg)"));

  // These go on to the level, which cannot be read.
  for words in [[].as_slice(), &["--annotate", "patrols", "--force"]] {
    assert!(!run(words).contains("already holds"), "{words:?}");
  }

  Ok(())
}

#[test]
fn finds_a_directory_that_takes_no_map_before_it_draws() -> XrfResult {
  let root: PathBuf = write_levels("blocked", &[("zaton", true)])?;
  let (root, maps): (String, String) = (
    root.display().to_string(),
    root.join("levels/zaton/level/maps").display().to_string(),
  );
  let run = |last: &[&str]| -> String {
    let line: Vec<String> = [
      "render-map",
      &root,
      "--source",
      "directory",
      "-l",
      "zaton",
      "--dest",
      &maps,
    ]
    .iter()
    .chain(last)
    .map(|word| String::from(*word))
    .collect();

    run_command_with_result(&RenderMapCommand, &line)
      .0
      .expect_err("an empty file is no level")
      .to_string()
  };

  assert!(run(&[]).ends_with("is not a directory"));
  // A dry run writes nothing, so it goes on to the level, which cannot be read.
  assert!(!run(&["--dry-run"]).ends_with("is not a directory"));

  Ok(())
}

#[test]
fn reports_why_a_map_failed_as_text() {
  let failed: FailedLevelMap = FailedLevelMap {
    level: String::from("zaton"),
    error: XrfError::invalid("it has no ground"),
  };

  assert_eq!(
    serde_json::to_value(&failed).expect("the report is written"),
    json!({ "level": "zaton", "reason": "Invalid error: it has no ground" })
  );
}

#[test]
fn lays_annotations_on_the_resized_map_and_the_backdrop_under_both() -> XrfResult {
  let svg: &str = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 2 2" width="2" height="2"><rect width="1" height="2" fill="#ff0000"/></svg>"##;
  let compose = |words: &[&str], over: Option<&str>| {
    LevelMapRun::compose(&read(words).expect("the line reads"), RgbaImage::new(4, 4), 2, over)
  };
  let bare: RgbaImage = compose(&[], Some(svg))?;
  let flat: RgbaImage = compose(&["--backdrop", "0000ff"], Some(svg))?;

  assert_eq!(bare.dimensions(), (2, 2));
  assert_eq!([bare[(0, 0)], bare[(1, 0)]], [Rgba([255, 0, 0, 255]), Rgba([0; 4])]);
  assert_eq!(
    [flat[(0, 0)], flat[(1, 0)]],
    [Rgba([255, 0, 0, 255]), Rgba([0, 0, 255, 255])]
  );
  assert_eq!(compose(&[], None)?, RgbaImage::new(2, 2));

  Ok(())
}
