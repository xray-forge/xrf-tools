//! Games opened from a tree the test writes, without a window; the start of the world is built in memory.

use std::path::PathBuf;
use std::sync::Arc;

use xray_gamemtl::GameMtlFile;
use xray_level::LevelCformFile;
use xrf_collections::BTreeMap;
use xrf_error::XrfResult;
use xrf_game_graph::{GraphVertexId, LevelId};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_movement::MovementMode;
use xrf_game_objects::{EntityName, ObjectPlace};
use xrf_game_save::{SaveFile, SaveRead};
use xrf_game_state::fixtures::difficulty_fixtures::choose_presets;
use xrf_game_state::fixtures::fixture_digests::assert_pinned;
use xrf_game_state::fixtures::fixture_starts::{
  LEVEL_NAME, NEXT_LEVEL_NAME, OPENED, OPENED_FIELDS, SEED, START, world_start,
};
use xrf_game_state::{
  GameDefinitions, GameRules, GameState, GameStateDigests, GameWorldStart, NewGame, NewGameOptions,
};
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
use crate::tests::session::fixtures::{OpeningTree, StageEvent, digest, new_game, other_world_start, replay, request};

#[test]
fn opens_a_game_from_a_tree_recording_to_a_file_at_the_pinned_digest() {
  let tree: OpeningTree = OpeningTree::write("recorded");
  let file: PathBuf = tree.get_recording("session");
  let request: GameSessionRequest = request(Some(GameRecordingRequest::Record(file.clone())));
  let session: GameSession = tree.open(&request, world_start()).expect("the game opens");

  assert_eq!(session.tick, 0);
  assert_eq!(session.recording, request.recording);
  assert!(session.loop_session.observer.is_some(), "the recorder watches the loop");
  assert!(session.loop_session.replay.is_none() && session.replay_verdict.is_none());
  assert_eq!(
    GameReplay::read_header(&file).expect("the recording's header reads"),
    GameRecordingHeader::of(&request, &world_start().graph).with_opened(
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
fn names_the_game_whole_and_its_level_in_a_recordings_header_and_reads_them_back() {
  let game: NewGame = NewGame {
    actor: Some(EntityName::new("bandit")),
    loadout: Some(LoadoutChoice::Items(Vec::new())),
    facts: BTreeMap::from([(String::from("hired"), String::from("true"))]),
    ..new_game(choose_presets(&[("gameplay", "veteran")]))
  };
  let header: GameRecordingHeader = GameRecordingHeader::of(
    &GameSessionRequest {
      game: game.clone(),
      level: Some(String::from("jupiter")),
      ..request(None)
    },
    &world_start().graph,
  );
  let line: String = serde_json::to_string(&header).expect("the header writes");
  let read: GameRecordingHeader = serde_json::from_str(&line).expect("the header reads");

  assert_eq!(
    read.into_source(),
    GameLoadSource::Recorded {
      game,
      level: Some(String::from("jupiter")),
    }
  );
}

/// Saves the game of `session` and reads the save back.
fn save(session: &GameSession) -> SaveRead {
  let codec: GameSaveCodec = GameSaveCodec {
    context: Arc::clone(&session.save_context),
  };
  let bytes: Vec<u8> = codec
    .encode(session.tick, &session.state, "saved")
    .expect("the save writes");

  SaveRead {
    file: SaveFile::decode(&bytes).expect("the save reads"),
    backup_reason: None,
  }
}

/// Settles the load of `game`, with `recording` if given, on `tree` as an opening does.
fn settle(
  tree: &OpeningTree,
  game: GameLoadSource,
  recording: Option<GameRecordingRequest>,
) -> XrfResult<GameSessionRequest> {
  GameSessionRequest::resolve(
    &GameLoadRequest {
      tree: tree.root.clone(),
      game,
      mode: MovementMode::Walk,
      recording,
      is_paused: false,
    },
    &GameDefinitions::default(),
  )
}

/// Creates the start of [`world_start`], its player on the first level, opened on `level`.
fn world_start_on(level: &str) -> GameWorldStart {
  let mut world: GameWorldStart = world_start();

  world.level = world.graph.find_level(level).cloned().expect("the graph's level");
  world
}

#[test]
fn opens_a_save_on_its_own_level_and_replays_the_recording_that_starts_from_it() {
  let tree: OpeningTree = OpeningTree::write("other-level").with_difficulties();
  let file: PathBuf = tree.get_recording("other-level");
  let played: GameSession = tree
    .open_with_level(
      &GameSessionRequest {
        game: new_game(choose_presets(&[("gameplay", "master")])),
        ..request(None)
      },
      world_start_on(NEXT_LEVEL_NAME),
    )
    .expect("the game opens")
    .session;
  let saved: GameLoadSource = GameLoadSource::Saved {
    name: String::from("other-level"),
    read: Arc::new(save(&played)),
  };
  let open = |game: GameLoadSource, recording: GameRecordingRequest| {
    let request: GameSessionRequest = settle(&tree, game, Some(recording)).expect("the load settles");
    let world: GameWorldStart = world_start_on(request.level.as_deref().expect("the save's level"));

    tree.open_with_level(&request, world).expect("the game opens").session
  };
  // Dropped at once, which ends its recording.
  let (level, opened): (String, String) = {
    let session: GameSession = open(saved, GameRecordingRequest::Record(file.clone()));

    (session.level.clone(), digest(&session))
  };
  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");
  let replayed: GameSession = open(header.into_source(), replay(&file));

  assert_eq!(level, NEXT_LEVEL_NAME);
  assert_eq!(replayed.level, NEXT_LEVEL_NAME);
  assert_eq!([opened, digest(&replayed)], [digest(&played), digest(&played)]);
}

#[test]
fn settles_a_save_as_a_new_game_of_its_seed_and_player_on_its_level() {
  let tree: OpeningTree = OpeningTree::write("settled-save");
  let session: GameSession = tree.open(&request(None), world_start()).expect("the game opens");
  let settled: GameSessionRequest = settle(
    &tree,
    GameLoadSource::Saved {
      name: String::from("settled"),
      read: Arc::new(save(&session)),
    },
    None,
  )
  .expect("the save settles");

  assert!(settled.saved.is_some());
  assert_eq!(settled.level.as_deref(), Some(LEVEL_NAME));
  assert_eq!(
    settled.game,
    NewGame {
      actor: Some(EntityName::new("actor")),
      ..new_game(GameRules::default())
    }
  );

  let refusal: String = settle(
    &tree,
    GameLoadSource::New(NewGameOptions {
      game: Some(String::from("arena")),
      ..NewGameOptions::default()
    }),
    None,
  )
  .expect_err("no such game")
  .to_string();

  assert!(
    refusal.contains("no definition declares the new game 'arena'"),
    "{refusal}"
  );
}

#[test]
fn opens_a_replay_of_its_recording_at_the_same_digest() {
  let tree: OpeningTree = OpeningTree::write("replayed");
  let file: PathBuf = tree.get_recording("session");
  let recorded: String = {
    let session: GameSession = tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        world_start(),
      )
      .expect("the game opens");

    digest(&session)
  };
  let session: GameSession = tree
    .open(&request(Some(replay(&file))), world_start())
    .expect("the replay opens");

  assert!(session.loop_session.replay.is_some() && session.replay_verdict.is_some());
  assert_eq!(digest(&session), recorded);
  assert_eq!(digest(&session), OPENED);
}

#[test]
fn records_a_new_games_difficulty_in_its_header_and_replays_at_it() {
  let tree: OpeningTree = OpeningTree::write("difficulty-recorded").with_difficulties();
  let file: PathBuf = tree.get_recording("master");
  let master: GameRules = choose_presets(&[("gameplay", "master"), ("my_mod.survival", "hard")]);
  let recorded: String = {
    let session: GameSession = tree
      .open(
        &GameSessionRequest {
          game: new_game(master.clone()),
          ..request(Some(GameRecordingRequest::Record(file.clone())))
        },
        world_start(),
      )
      .expect("the master's game opens");

    assert_eq!(session.state.rules, master);

    digest(&session)
  };
  let header: GameRecordingHeader = GameReplay::read_header(&file).expect("the header reads");

  assert_eq!(header.rules, master);
  assert_ne!(recorded, OPENED, "the difficulty is digested");

  let replayed: GameSession = tree
    .open(
      &GameSessionRequest {
        game: new_game(header.rules),
        ..request(Some(replay(&file)))
      },
      world_start(),
    )
    .expect("the replay opens");

  assert_eq!(replayed.state.rules, master);
  assert_eq!(digest(&replayed), recorded);
}

#[test]
fn refuses_a_replay_whose_header_names_other_rules_than_the_save_it_starts_from() {
  let tree: OpeningTree = OpeningTree::write("from-save-rules").with_difficulties();
  let master: GameRules = choose_presets(&[("gameplay", "master"), ("my_mod.survival", "hard")]);
  let saved: SaveRead = {
    let session: GameSession = tree
      .open(
        &GameSessionRequest {
          game: new_game(master.clone()),
          ..request(None)
        },
        world_start(),
      )
      .expect("the master's game opens");

    save(&session)
  };
  let file: PathBuf = tree.get_recording("from-save");

  drop(
    tree
      .open(
        &GameSessionRequest {
          saved: Some(Arc::new(saved)),
          level: Some(String::from(LEVEL_NAME)),
          ..request(Some(GameRecordingRequest::Record(file.clone())))
        },
        world_start(),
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
      world_start(),
    )
  };

  assert_eq!(header.rules, master);
  assert_eq!(replayed(&file).expect("the replay opens").state.rules, master);

  let copy: PathBuf = tree.get_recording("from-save-stalker");
  let text: String = xrf_fs::read_to_string(&file).expect("the recording reads");

  xrf_fs::write(
    &copy,
    text.replacen(
      r#""gameplay":{"preset":"master"}"#,
      r#""gameplay":{"preset":"stalker"}"#,
      1,
    ),
  )
  .expect("the copy is written");

  let refusal: String = replayed(&copy).err().map(|error| error.to_string()).unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      concat!(
        r#"line 1 of the recording '{}' names the rules {{"difficulties":{{"gameplay":{{"preset":"stalker"}},"#,
        r#""my_mod.survival":{{"preset":"hard"}}}}}}, and the game it opens plays by {{"difficulties":{{"#,
        r#""gameplay":{{"preset":"master"}},"my_mod.survival":{{"preset":"hard"}}}}}}"#
      ),
      copy.display()
    )),
    "{refusal}"
  );
}

#[test]
fn refuses_a_replay_of_a_recording_made_in_another_world_saying_why() {
  let tree: OpeningTree = OpeningTree::write("other-world");
  let file: PathBuf = tree.get_recording("other");

  drop(
    tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        other_world_start(),
      )
      .expect("the other world's game opens"),
  );

  let refused: OpeningTree = OpeningTree::write("other-world-refused");
  let refusal: String = refused
    .open(&request(Some(replay(&file))), world_start())
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      "the recording was made in the world {:016x}, and the levels of this tree make the world {:016x}",
      other_world_start().graph.get_fingerprint(),
      world_start().graph.get_fingerprint()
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
  let session: GameSession = tree.open(&request(None), world_start()).expect("the game opens");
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

  tree.open(&request(None), world_start()).expect("the game opens");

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
    .open(&request(None), world_start())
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
    .open_with_level(&request(None), world_start())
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
  let tree: OpeningTree = OpeningTree::write("opening-other-world");
  let file: PathBuf = tree.get_recording("other");

  drop(
    tree
      .open(
        &request(Some(GameRecordingRequest::Record(file.clone()))),
        other_world_start(),
      )
      .expect("the other world's game opens"),
  );

  let refused: OpeningTree = OpeningTree::write_without_level("opening-other-world-refused");
  let refusal: String = refused
    .open_with_level(&request(Some(replay(&file))), world_start())
    .err()
    .map(|error| error.to_string())
    .unwrap_or_default();

  assert!(
    refusal.contains(&format!(
      "the recording was made in the world {:016x}, and the levels of this tree make the world {:016x}",
      other_world_start().graph.get_fingerprint(),
      world_start().graph.get_fingerprint()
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

#[test]
fn opens_a_game_and_its_level_through_the_one_opening() {
  let tree: OpeningTree = OpeningTree::write("with-level");
  let GameLevelSession { session, .. } = tree
    .open_with_level(&request(None), world_start())
    .expect("the game opens");

  assert_eq!(session.level, LEVEL_NAME);
  assert_eq!(session.tick, 0);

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
