use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_job::JobHandle;
use xrf_ltx::LtxStandardDialect;
use xrf_report::CheckReport;
use xrf_testing::GeneratedResources;

use crate::game_spawn::game_spawn_options::GameSpawnOptions;
use crate::game_spawn::game_spawn_report::GameSpawnReport;
use crate::gamedata::game_spawn_gamedata::GameSpawnGamedata;
use crate::gamedata::game_spawn_request::GameSpawnRequest;
use crate::gamedata::spawn_listed_level::SpawnListedLevel;

fn gamedata(case: &str) -> XrfResult<(PathBuf, PathBuf)> {
  let root: PathBuf = GeneratedResources::create_dir(&format!("spawn-builder/gamedata/{case}"))?;
  let (gamedata, levels) = (root.join("gamedata"), root.join("built"));

  xrf_fs::create_dir_all(gamedata.join("configs"))?;
  xrf_fs::write(
    gamedata.join("configs/game_levels.ltx"),
    "[levels]\nlevel108\nlevel150\n\n[level108]\nname = zaton\ncaption = \"st_zaton\"\noffset = 0, 0, 0\nid = 108\n\n\
     [level150]\nname = labx8\noffset = 0, 0, 0\nid = 150\n",
  )?;

  for (level, files) in [
    ("labx8", ["level.ai", "level.spawn", "level.game"].as_slice()),
    ("zaton", ["level.ai", "level.spawn"].as_slice()),
  ] {
    xrf_fs::create_dir_all(levels.join(level))?;

    for file in files {
      xrf_fs::write(levels.join(level).join(file), b"")?;
    }
  }

  Ok((gamedata, levels))
}

fn request(gamedata: &Path, levels: Option<&[&str]>, name: &str) -> GameSpawnRequest {
  GameSpawnRequest {
    gamedata: gamedata.to_path_buf(),
    levels_root: None,
    levels: levels.map(|levels| levels.iter().map(|level| (*level).to_owned()).collect()),
    destination: None,
    name: name.to_owned(),
    options: GameSpawnOptions::default(),
    is_forced: false,
  }
}

fn assert_refused(request: &GameSpawnRequest, message: &str) {
  let error: String = GameSpawnGamedata::build(request, &LtxStandardDialect, &JobHandle::inert())
    .expect_err("expect the build refused")
    .to_string();

  assert!(error.contains(message), "Unexpected error: {error}");
}

#[test]
fn reads_the_levels_and_writes_the_spawn_under_the_gamedata_root_unless_told_otherwise() {
  let mut request: GameSpawnRequest = request(Path::new("D:\\game\\gamedata"), None, "qa_levels");

  assert_eq!(
    request.get_levels_root(),
    Path::new("D:\\game\\gamedata").join("levels")
  );
  assert_eq!(
    request.get_spawn_path(),
    Path::new("D:\\game\\gamedata").join("spawns").join("qa_levels.spawn")
  );

  request.levels_root = Some(PathBuf::from("D:\\qa\\gamedata\\levels"));
  request.destination = Some(PathBuf::from("D:\\qa\\spawn"));

  assert_eq!(request.get_levels_root(), Path::new("D:\\qa\\gamedata\\levels"));
  assert_eq!(
    request.get_spawn_path(),
    Path::new("D:\\qa\\spawn").join("qa_levels.spawn")
  );
}

#[test]
fn lists_the_levels_the_game_lists_marking_the_ones_built() -> XrfResult {
  let (gamedata, levels) = gamedata("listed")?;

  assert_eq!(
    GameSpawnGamedata::list_levels(&gamedata, &levels)?,
    [
      SpawnListedLevel {
        name: String::from("zaton"),
        caption: String::from("st_zaton"),
        id: 108,
        is_complete: false,
      },
      SpawnListedLevel {
        name: String::from("labx8"),
        caption: String::from("labx8"),
        id: 150,
        is_complete: true,
      },
    ]
  );

  // Under the gamedata root itself no level is built.
  assert!(
    GameSpawnGamedata::list_levels(&gamedata, &gamedata.join("levels"))?
      .iter()
      .all(|level| !level.is_complete)
  );

  Ok(())
}

#[test]
fn refuses_levels_it_cannot_take_before_reading_any() -> XrfResult {
  let (gamedata, levels) = gamedata("refused")?;
  let at = |names: &[&str]| GameSpawnRequest {
    levels_root: Some(levels.clone()),
    ..request(&gamedata, Some(names), "qa_levels")
  };

  assert_refused(&at(&[]), "No level is asked for");

  for name in ["", "..", "spawns/qa_levels"] {
    assert_refused(
      &GameSpawnRequest {
        name: name.to_owned(),
        ..at(&["labx8"])
      },
      "is not a file name",
    );
  }

  assert_refused(
    &at(&["jupiter"]),
    "Level jupiter is not one configs/game_levels.ltx lists",
  );
  assert_refused(&at(&["labx8", "LABX8"]), "Level LABX8 is asked for twice");
  // Every listed level under the gamedata root lacks its files.
  assert_refused(
    &request(&gamedata, None, "qa_levels"),
    "No level the game lists holds level.ai, level.spawn and level.game",
  );

  Ok(())
}

// Game data unpacked in part names includes its archives hold; the build goes on with the table's classes.
#[test]
fn reads_the_levels_where_the_configs_do_not_read() -> XrfResult {
  let (gamedata, levels) = gamedata("unread-configs")?;

  xrf_fs::write(
    gamedata.join("configs/system.ltx"),
    "#include \"weapons\\weapons.ltx\"\n\n[actor]\nclass = S_ACTOR\n",
  )?;

  // Past the configs, it reads the levels, whose files here are empty.
  assert_refused(
    &GameSpawnRequest {
      levels_root: Some(levels),
      ..request(&gamedata, Some(&["labx8"]), "qa_levels")
    },
    "Level labx8:",
  );

  let unread: CheckReport = GameSpawnReport::get_configs(Some(&XrfError::invalid("weapons.ltx is missing")));

  assert!(GameSpawnReport::get_configs(None).findings().is_empty());
  assert_eq!(unread.findings().len(), 1);
  assert_eq!(unread.findings()[0].subject(), Some("configs/system.ltx"));
  assert!(
    unread.findings()[0].message().contains("weapons.ltx is missing"),
    "{unread:?}"
  );

  Ok(())
}

#[test]
fn refuses_to_write_over_a_spawn_in_any_case_of_its_name_unless_forced() -> XrfResult {
  let (gamedata, levels) = gamedata("game-spawn")?;
  let destination: PathBuf = gamedata.join("spawns");

  xrf_fs::create_dir_all(&destination)?;
  xrf_fs::write(destination.join("All.spawn"), b"shipped")?;
  xrf_fs::write(destination.join("test.spawn"), b"earlier")?;

  for name in ["all", "ALL", "test"] {
    let mut request: GameSpawnRequest = GameSpawnRequest {
      levels_root: Some(levels.clone()),
      ..request(&gamedata, Some(&["labx8"]), name)
    };

    assert_refused(&request, "force it to replace them");

    // Forced, it goes on to read the levels, whose files here are empty.
    request.is_forced = true;
    assert_refused(&request, "Level labx8:");
  }

  assert_eq!(xrf_fs::read(destination.join("All.spawn"))?, b"shipped");
  assert_eq!(xrf_fs::read(destination.join("test.spawn"))?, b"earlier");

  Ok(())
}
