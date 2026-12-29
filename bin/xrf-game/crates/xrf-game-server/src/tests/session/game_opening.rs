//! Games opened from a tree the test writes, without a window; the spawn's start is built in memory.

use std::path::PathBuf;
use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xray_level::LevelCformFile;
use xrf_collections::BTreeMap;
use xrf_game_contract::Difficulty;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_movement::{MovementCamera, MovementMode};
use xrf_game_objects::{EntityName, ObjectPlace};
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_state::fixtures::fixture_digests::assert_pinned;
use xrf_game_state::fixtures::fixture_starts::{
  LEVEL_NAME, OPENED, OPENED_FIELDS, SEED, SPAWN, SPAWN_GUID, START, spawn_start,
};
use xrf_game_state::{GameRules, GameState, GameStateDigests, NewGame, NewGameDefinitions, NewGameOptions};
use xrf_math::glam::Vec3;
use xrf_testing::GeneratedTree;

use crate::host::game_file_system::GameFileSystem;
use crate::save::file::game_save_codec::GameSaveCodec;
use crate::session::game_level_session::GameLevelSession;
use crate::session::game_load_request::GameLoadRequest;
use crate::session::game_load_source::GameLoadSource;
use crate::session::game_recording_request::GameRecordingRequest;
use crate::session::game_session::GameSession;
use crate::session::game_session_request::GameSessionRequest;
use crate::session::read::game_session_read_stage::GameSessionReadStage;
use crate::session::record::game_recording_header::GameRecordingHeader;
use crate::session::record::game_replay::GameReplay;
use crate::tests::session::fixtures::{OTHER_SPAWN_GUID, OpeningTree, StageEvent, digest, new_game, replay, request};

#[test]
fn opens_a_game_from_a_tree_recording_to_a_file_at_the_pinned_digest() {
  let tree: OpeningTree = OpeningTree::write("recorded");
  let file: PathBuf = tree.get_recording("session");
  let request: GameSessionRequest = request(Some(GameRecordingRequest::Record(file.clone())));
  let session: GameSession = tree.open(&request, spawn_start(SPAWN_GUID)).expect("the game opens");

  assert_eq!(session.tick, 0);
  assert_eq!(session.recording, request.recording);
  assert!(session.loop_session.observer.is_some(), "the recorder watches the loop");
  assert!(session.loop_session.replay.is_none() && session.replay_verdict.is_none());
  assert_eq!(
    GameReplay::read_header(&file).expect("the recording's header reads"),
    GameRecordingHeader::of(&request, SPAWN_GUID).with_opened(
      GameStateDigests::of(session.tick, &session.state).list_fields(),
      GameRules::default()
    )
  );
  assert_pinned(
    &GameStateDigests::of(session.tick, &session.state),
    "OPENED",
    OPENED,
    OPENED_FIELDS,
  );
}

#[test]
fn names_the_new_game_whole_in_a_recordings_header_and_reads_it_back() {
  let game: NewGame = NewGame {
    actor: Some(EntityName::new("bandit")),
    loadout: Some(LoadoutChoice::Items(Vec::new())),
    facts: BTreeMap::from([(String::from("hired"), String::from("true"))]),
    ..new_game(GameRules {
      difficulty: Difficulty::Veteran,
    })
  };
  let header: GameRecordingHeader = GameRecordingHeader::of(
    &GameSessionRequest {
      game: game.clone(),
      ..request(None)
    },
    SPAWN_GUID,
  );
  let line: String = serde_json::to_string(&header).expect("the header writes");
  let read: GameRecordingHeader = serde_json::from_str(&line).expect("the header reads");

  assert_eq!(read.into_game(), game);
}

#[test]
fn settles_a_save_as_a_new_game_of_its_spawn_seed_and_player() {
  let tree: OpeningTree = OpeningTree::write("settled-save");
  let session: GameSession = tree
    .open(&request(None), spawn_start(SPAWN_GUID))
    .expect("the game opens");
  let codec: GameSaveCodec = GameSaveCodec {
    context: Arc::clone(&session.save_context),
  };
  let bytes: Vec<u8> = codec
    .encode(session.tick, &session.state, "settled")
    .expect("the save writes");
  let settle = |game: GameLoadSource| {
    GameSessionRequest::resolve(
      &GameLoadRequest {
        tree: tree.root.clone(),
        game,
        mode: MovementMode::Walk,
        recording: None,
        is_paused: false,
      },
      &NewGameDefinitions::default(),
    )
  };
  let settled: GameSessionRequest = settle(GameLoadSource::Saved {
    name: String::from("settled"),
    read: Arc::new(SaveRead {
      file: SaveFile::decode(&bytes).expect("the save reads"),
      backup_reason: None,
    }),
  })
  .expect("the save settles");

  assert!(settled.saved.is_some());
  assert_eq!(
    settled.game,
    NewGame {
      actor: Some(EntityName::new("actor")),
      ..new_game(GameRules::default())
    }
  );

  let refusal: String = settle(GameLoadSource::New(NewGameOptions {
    spawn: Some(String::from("..\\all")),
    ..NewGameOptions::default()
  }))
  .expect_err("no spawn name")
  .to_string();

  assert!(refusal.contains("is no spawn name"), "{refusal}");
}

#[test]
fn opens_a_replay_of_its_recording_at_the_same_digest() {
  let tree: OpeningTree = OpeningTree::write("replayed");
  let file: PathBuf = tree.get_recording("session");
  let recorded: String = {
    let session: GameSession = tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        spawn_start(SPAWN_GUID),
      )
      .expect("the game opens");

    digest(&session)
  };
  let session: GameSession = tree
    .open(&request(Some(replay(&file))), spawn_start(SPAWN_GUID))
    .expect("the replay opens");

  assert!(session.loop_session.replay.is_some() && session.replay_verdict.is_some());
  assert_eq!(digest(&session), recorded);
  assert_eq!(digest(&session), OPENED);
}

#[test]
fn records_a_new_games_difficulty_in_its_header_and_replays_at_it() {
  let tree: OpeningTree = OpeningTree::write("difficulty-recorded");
  let file: PathBuf = tree.get_recording("veteran");
  let veteran: GameRules = GameRules {
    difficulty: Difficulty::Veteran,
  };
  let recorded: String = {
    let session: GameSession = tree
      .open(
        &GameSessionRequest {
          game: new_game(veteran),
          ..request(Some(GameRecordingRequest::Record(file.clone())))
        },
        spawn_start(SPAWN_GUID),
      )
      .expect("the veteran's game opens");

    assert_eq!(session.state.rules, veteran);

    digest(&session)
  };
  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");

  assert_eq!(header.rules, veteran);
  assert_ne!(recorded, OPENED, "the difficulty is digested");

  let replayed: GameSession = tree
    .open(
      &GameSessionRequest {
        game: new_game(header.rules),
        ..request(Some(replay(&file)))
      },
      spawn_start(SPAWN_GUID),
    )
    .expect("the replay opens");

  assert_eq!(replayed.state.rules, veteran);
  assert_eq!(digest(&replayed), recorded);
}

#[test]
fn refuses_a_replay_whose_header_names_other_rules_than_the_save_it_starts_from() {
  let tree: OpeningTree = OpeningTree::write("from-save-rules");
  let veteran: GameRules = GameRules {
    difficulty: Difficulty::Veteran,
  };
  let saved: SaveRead = {
    let session: GameSession = tree
      .open(
        &GameSessionRequest {
          game: new_game(veteran),
          ..request(None)
        },
        spawn_start(SPAWN_GUID),
      )
      .expect("the veteran's game opens");
    let codec: GameSaveCodec = GameSaveCodec {
      context: Arc::clone(&session.save_context),
    };
    let bytes: Vec<u8> = codec
      .encode(session.tick, &session.state, "veteran")
      .expect("the save writes");

    SaveRead {
      file: SaveFile::decode(&bytes).expect("the save reads"),
      backup_reason: None,
    }
  };
  let file: PathBuf = tree.get_recording("from-save");

  drop(
    tree
      .open(
        &GameSessionRequest {
          saved: Some(Arc::new(saved)),
          ..request(Some(GameRecordingRequest::Record(file.clone())))
        },
        spawn_start(SPAWN_GUID),
      )
      .expect("the saved game opens"),
  );

  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");
  let replayed = |recording: &PathBuf| {
    tree.open(
      &GameSessionRequest {
        game: new_game(GameReplay::read_header(recording).expect("the header reads").rules),
        ..request(Some(replay(recording)))
      },
      spawn_start(SPAWN_GUID),
    )
  };

  assert_eq!(header.rules, veteran);
  assert_eq!(replayed(&file).expect("the replay opens").state.rules, veteran);

  let copy: PathBuf = tree.get_recording("from-save-stalker");
  let text: String = xrf_fs::read_to_string(&file).expect("the recording reads");

  xrf_fs::write(
    &copy,
    text.replacen(
      r#""rules":{"difficulty":"veteran"}"#,
      r#""rules":{"difficulty":"stalker"}"#,
      1,
    ),
  )
  .expect("the copy is written");

  let refusal: String = replayed(&copy).err().map(|error| error.to_string()).unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      concat!(
        r#"line 1 of the recording '{}' names the rules {{"difficulty":"stalker"}}, "#,
        r#"and the game it opens plays by {{"difficulty":"veteran"}}"#
      ),
      copy.display()
    )),
    "{refusal}"
  );
}

#[test]
fn refuses_a_replay_of_a_recording_made_from_another_spawn_saying_why() {
  let tree: OpeningTree = OpeningTree::write("other-spawn");
  let file: PathBuf = tree.get_recording("other");

  drop(
    tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        spawn_start(OTHER_SPAWN_GUID),
      )
      .expect("the other spawn's game opens"),
  );

  let refused: OpeningTree = OpeningTree::write("other-spawn-refused");
  let refusal: String = refused
    .open(&request(Some(replay(&file))), spawn_start(SPAWN_GUID))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      "the recording was made from spawn '{SPAWN}' of GUID {OTHER_SPAWN_GUID}, and this tree's is {SPAWN_GUID}"
    )),
    "{refusal}"
  );
  // Refused before the start and the level are read.
  assert!(refused.stages.list(GameSessionReadStage::Start).is_empty());
  assert!(refused.stages.list(GameSessionReadStage::Physics).is_empty());
}

#[test]
fn opens_the_actors_level_without_an_ai_map_with_the_player_standing_at_the_start() {
  let tree: OpeningTree = OpeningTree::write("level");
  let session: GameSession = tree
    .open(&request(None), spawn_start(SPAWN_GUID))
    .expect("the game opens");
  let state: &GameState = &session.state;

  assert!(session.recording.is_none());
  assert!(session.loop_session.observer.is_none() && session.loop_session.replay.is_none());
  assert_eq!(session.level, LEVEL_NAME);
  assert_eq!(state.level.name, LEVEL_NAME);

  let level: LevelId = LevelId::new(0, LEVEL_NAME);

  assert_eq!(state.level.graph_level, Some(level));
  assert!(state.level.navigation_mesh.is_none());
  assert_eq!(state.level.identity, 0);
  assert_eq!(state.level.entered, 0);
  assert_eq!(
    state.world.objects.get_place(state.world.player),
    Some(ObjectPlace {
      position: START,
      direction: Vec3::Z,
      level: Some(level),
      game_vertex: Some(GraphVertexId::of_index(0)),
    })
  );
  assert_eq!(state.world.random.get_seed(), SEED);
  assert_eq!(digest(&session), OPENED, "a recording never steers the game it records");
}

#[test]
fn tells_its_observer_each_stage_began_and_then_finished_once() {
  let tree: OpeningTree = OpeningTree::write("stages");

  tree
    .open(&request(None), spawn_start(SPAWN_GUID))
    .expect("the game opens");

  for stage in [GameSessionReadStage::Start, GameSessionReadStage::Physics] {
    assert_eq!(
      tree.stages.list(stage),
      [StageEvent::Began(stage), StageEvent::Finished(stage)],
      "{stage:?}"
    );
  }
}

#[test]
fn finishes_each_stage_and_answers_the_reads_error_for_a_level_without_its_collision() {
  let tree: OpeningTree = OpeningTree::write_without_collision("no-collision");
  let refusal: String = tree
    .open(&request(None), spawn_start(SPAWN_GUID))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(refusal.contains(LevelCformFile::FILE_NAME), "{refusal}");

  for stage in [GameSessionReadStage::Start, GameSessionReadStage::Physics] {
    assert_eq!(
      tree.stages.list(stage),
      [StageEvent::Began(stage), StageEvent::Finished(stage)],
      "{stage:?}"
    );
  }
}

#[test]
fn tells_the_level_stage_and_answers_the_levels_error_for_a_tree_without_the_level() {
  let tree: OpeningTree = OpeningTree::write_without_level("no-level");
  let refusal: String = tree
    .open_with_level(&request(None), spawn_start(SPAWN_GUID))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!("the tree has no level '{LEVEL_NAME}'")),
    "{refusal}"
  );

  for stage in [GameSessionReadStage::Start, GameSessionReadStage::Level] {
    assert_eq!(
      tree.stages.list(stage),
      [StageEvent::Began(stage), StageEvent::Finished(stage)],
      "{stage:?}"
    );
  }

  assert!(tree.stages.list(GameSessionReadStage::Physics).is_empty());
}

/// The level fails too, but the error of the session's read is reported first.
#[test]
fn answers_the_simulations_read_error_before_the_levels() {
  let tree: OpeningTree = OpeningTree::write("opening-other-spawn");
  let file: PathBuf = tree.get_recording("other");

  drop(
    tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        spawn_start(OTHER_SPAWN_GUID),
      )
      .expect("the other spawn's game opens"),
  );

  let refused: OpeningTree = OpeningTree::write_without_level("opening-other-spawn-refused");
  let refusal: String = refused
    .open_with_level(&request(Some(replay(&file))), spawn_start(SPAWN_GUID))
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      "the recording was made from spawn '{SPAWN}' of GUID {OTHER_SPAWN_GUID}, and this tree's is {SPAWN_GUID}"
    )),
    "{refusal}"
  );
  assert!(refused.stages.list(GameSessionReadStage::Start).is_empty());
  assert!(refused.stages.list(GameSessionReadStage::Physics).is_empty());
  assert_eq!(
    refused.stages.list(GameSessionReadStage::Level),
    [
      StageEvent::Began(GameSessionReadStage::Level),
      StageEvent::Finished(GameSessionReadStage::Level)
    ]
  );
}

/// The level names no start, so the camera starts above the origin.
#[test]
fn opens_a_game_and_its_level_through_the_one_opening() {
  let tree: OpeningTree = OpeningTree::write("with-level");
  let GameLevelSession { session, level } = tree
    .open_with_level(&request(None), spawn_start(SPAWN_GUID))
    .expect("the game opens");

  assert_eq!(session.level, LEVEL_NAME);
  assert_eq!(session.tick, 0);
  assert_eq!(
    level.get_start_camera(),
    MovementCamera::looking_at(Vec3::Y * 2.0, Vec3::new(0.0, 2.0, 1.0))
  );

  for stage in [
    GameSessionReadStage::Start,
    GameSessionReadStage::Level,
    GameSessionReadStage::Physics,
  ] {
    assert_eq!(
      tree.stages.list(stage),
      [StageEvent::Began(stage), StageEvent::Finished(stage)],
      "{stage:?}"
    );
  }
}

#[test]
fn refuses_the_materials_of_a_tree_without_its_material_library_naming_it() {
  let root: PathBuf =
    GeneratedTree::fill("game/opening-no-materials/tree", &[("configs/system.ltx", "")]).expect("the tree is written");
  let refusal: String = GameFileSystem::mount(&root)
    .expect("the tree mounts")
    .read_materials()
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(refusal.contains(GameMtlFile::FILE_NAME), "{refusal}");
}
