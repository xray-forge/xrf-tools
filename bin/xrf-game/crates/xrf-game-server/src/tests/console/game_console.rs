//! Server console commands over a test game without a window.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use xrf_collections::BTreeMap;
use xrf_game_alife::{AlifeEvent, AlifeSwitchDirection};
use xrf_game_command::{CommandDeclaration, CommandNoArguments};
use xrf_game_console::{ConsoleAnswer, ConsoleReply};
use xrf_game_inventory::LoadoutChoice;
use xrf_game_loop::{GameLoop, LoopCommandLog, LoopSession};
use xrf_game_objects::{EntityName, ObjectBox, ObjectCreature, ObjectId, ObjectPlace};
use xrf_game_state::fixtures::difficulty_fixtures::{DIFFICULTIES, choose_presets, with_difficulties};
use xrf_game_state::fixtures::fixture_states::{
  CommandSources, NEXT_LEVEL, STALKERS, next_level, player_id, record, state, world_command,
};
use xrf_game_state::{
  GameCommand, GameCommandKind, GameCommandSource, GamePauseReason, GameState, GameTimeCommand, GameWorldCommand,
  NewGameOptions,
};

use crate::console::commands::play::game_stop_command::GameStopCommand;
use crate::console::game_server_effect::GameServerEffect;
use crate::console::game_server_game::GameServerGame;
use crate::console::game_server_line::GameServerLine;
use crate::fixtures::fixture_effect_history::effect_history;
use crate::fixtures::fixture_server::{WAIT, wait_line};
use crate::tests::fixtures::ServerConsole;

#[test]
fn quits_as_an_effect_and_says_a_game_command_is_not_taken_while_no_game_runs() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(
    played.run("noclip"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );
  // Without a game a read fails at once instead of waiting.
  assert!(played.run("status").is_failed);
  assert!(played.run("alife status").is_failed);
  assert!(played.run("alife").is_failed);

  played.run("quit");

  assert!(matches!(played.take_effects().as_slice(), [GameServerEffect::Quit]));
}

#[test]
fn starts_a_game_by_its_seed_or_a_clock_seed_and_stops_it_as_effects() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(
    played.run("start 7"),
    ConsoleAnswer::succeed(vec![String::from("Starting a new game with seed 7")])
  );
  assert!(played.run("start").lines[0].starts_with("Starting a new game with seed "));

  played.run(&GameStopCommand::create_line(&CommandNoArguments {}).expect("the stop line"));

  assert!(matches!(
    played.take_effects().as_slice(),
    [
      GameServerEffect::Start { options },
      GameServerEffect::Start { .. },
      GameServerEffect::Stop,
    ] if *options == NewGameOptions {
      seed: Some(7),
      ..NewGameOptions::default()
    }
  ));
}

#[test]
fn starts_a_game_at_the_preset_of_each_difficulty_named_and_refuses_a_word_that_names_none() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(
    played.run("start 7 difficulties=gameplay:veteran difficulties=my_mod.survival:hard"),
    ConsoleAnswer::succeed(vec![String::from(
      "Starting a new game with seed 7, with the difficulties gameplay = veteran, my_mod.survival = hard"
    )])
  );

  for (line, refusal) in [
    (
      "start difficulties=veteran",
      "'veteran' does not name a difficulty and its preset: write <difficulty>:<preset>",
    ),
    (
      "start difficulties=gameplay:veteran difficulties=gameplay:master",
      "the difficulty 'gameplay' is given two presets",
    ),
    ("start 7 veteran", "'veteran' is past what start takes"),
  ] {
    let answer: ConsoleAnswer = played.run(line);

    assert!(answer.is_failed, "{line}");
    assert!(answer.lines.concat().starts_with(refusal), "{line}: {answer:?}");
  }

  let started: Vec<NewGameOptions> = played
    .take_effects()
    .into_iter()
    .filter_map(|effect| match effect {
      GameServerEffect::Start { options } => Some(options),
      _ => None,
    })
    .collect();

  assert_eq!(
    started,
    [NewGameOptions {
      seed: Some(7),
      difficulties: choose_presets(&[("gameplay", "veteran"), ("my_mod.survival", "hard")]).difficulties,
      ..NewGameOptions::default()
    }]
  );
}

#[test]
fn starts_a_game_with_everything_a_line_chooses_by_name_and_with_nothing_chosen() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(
    played.run("start seed=7 facts=hired actor=bandit game=arena facts=level:3 loadout=rich"),
    ConsoleAnswer::succeed(vec![String::from(
      "Starting a new game 'arena' with seed 7, played as 'bandit', with the loadout 'rich', with the facts \
       hired = true, level = 3"
    )])
  );
  assert!(played.run("start").lines[0].starts_with("Starting a new game with seed "));

  let started: Vec<NewGameOptions> = played
    .take_effects()
    .into_iter()
    .filter_map(|effect| match effect {
      GameServerEffect::Start { options } => Some(options),
      _ => None,
    })
    .collect();

  assert_eq!(
    started[0],
    NewGameOptions {
      game: Some(String::from("arena")),
      seed: Some(7),
      difficulties: BTreeMap::new(),
      actor: Some(EntityName::new("bandit")),
      loadout: Some(LoadoutChoice::Named(String::from("rich"))),
      facts: BTreeMap::from([
        (String::from("hired"), String::from("true")),
        (String::from("level"), String::from("3")),
      ]),
    }
  );
  assert_eq!(
    started[1],
    NewGameOptions {
      seed: started[1].seed,
      ..NewGameOptions::default()
    }
  );
}

#[test]
fn shows_the_running_games_difficulties_and_changes_them_through_the_loop() {
  let mut idle: ServerConsole = ServerConsole::default();

  for line in ["rules", "rules difficulty", "rules difficulty gameplay master"] {
    assert_eq!(
      idle.run(line),
      ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'"),
      "{line}"
    );
  }

  let mut played: ServerConsole = ServerConsole::over(with_difficulties(state(), DIFFICULTIES));

  for (line, lines) in [
    (
      "rules",
      vec![
        "rules difficulty gameplay = stalker",
        "rules difficulty my_mod.survival = normal",
      ],
    ),
    (
      "rules difficulty my_mod.survival hard",
      vec!["rules difficulty my_mod.survival = hard"],
    ),
    (
      "rules difficulty my_mod.survival damage_dealt 0.9",
      vec!["rules difficulty my_mod.survival damage_dealt = 0.9"],
    ),
    (
      "rules difficulty",
      vec![
        "rules difficulty gameplay = stalker",
        "rules difficulty my_mod.survival = hard (damage_dealt = 0.9 by hand)",
      ],
    ),
    (
      "rules difficulty my_mod.survival",
      vec![
        "rules difficulty my_mod.survival = hard",
        "  damage_dealt = 0.9 (by hand)",
        "presets: story, easy, normal, hard, brutal",
      ],
    ),
    (
      "rules difficulty gameplay",
      vec![
        "rules difficulty gameplay = stalker",
        "  death_loot = default",
        "presets: stalker, master",
      ],
    ),
  ] {
    assert_eq!(
      wait_line(&mut played.ask(line)),
      ConsoleAnswer::succeed(lines.into_iter().map(String::from).collect()),
      "{line}"
    );
  }

  for (line, refusal) in [
    (
      "rules difficulty survival",
      "no definition declares a difficulty 'survival'",
    ),
    (
      "rules difficulty my_mod.survival hrd",
      "Not taken: difficulty 'my_mod.survival' has no preset 'hrd'; did you mean 'hard'?",
    ),
    (
      "rules difficulty my_mod.survival damage_dealt much",
      "Not taken: difficulty value 'damage_dealt': ",
    ),
    (
      "rules difficulty preset=hard",
      "A preset or a value needs the difficulty it is of",
    ),
    (
      "rules difficulty my_mod.survival value=0.5",
      "A value needs its path, which stands in place of the preset",
    ),
  ] {
    let refused: ConsoleAnswer = wait_line(&mut played.ask(line));

    assert!(refused.is_failed, "{line}");
    assert!(refused.lines[0].starts_with(refusal), "{line}: {refused:?}");
  }

  assert!(played.run("rules dificulty").lines[0].ends_with("did you mean 'rules difficulty'?"));
}

#[test]
fn says_that_a_game_whose_definitions_declare_no_difficulty_has_none() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  for line in ["rules", "rules difficulty"] {
    assert_eq!(
      wait_line(&mut played.ask(line)),
      ConsoleAnswer::succeed(vec![String::from(
        "No definition declares a difficulty, so the game has no rules to change"
      )]),
      "{line}"
    );
  }
}

#[test]
fn refuses_a_start_with_an_unknown_argument_a_seed_that_is_no_number_or_extra_words_asking_nothing() {
  let mut played: ServerConsole = ServerConsole::default();

  for (line, refusal) in [
    ("start rank=3", "start takes no argument rank; it takes seed, "),
    ("start all", "seed is a whole number, not 'all'"),
    ("start actor=bandit actor=stalker", "actor is given twice"),
    ("start seven", "seed is a whole number, not 'seven'"),
    ("start -1", "seed is -1, past its bounds 0 to 9007199254740991"),
    ("start 7 more", "'more' is past what start takes"),
  ] {
    let answer: ConsoleAnswer = played.run(line);

    assert!(answer.is_failed, "{line}");
    assert!(answer.lines.concat().starts_with(refusal), "{line}: {answer:?}");
  }

  assert!(played.take_effects().is_empty());
}

#[test]
fn asks_play_to_travel_to_a_level_of_its_graph_named_in_any_case() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let moved: ConsoleAnswer = played.run("travel HILLTOP");

  assert!(!moved.is_failed, "{moved:?}");
  assert_eq!(moved.lines, ["Moving to level 'hilltop'"]);
  assert!(matches!(
    played.take_effects().as_slice(),
    [GameServerEffect::JumpToLevel { level }] if level == "hilltop"
  ));

  assert_eq!(played.complete("travel HI").line, "travel hilltop ");
  assert_eq!(played.run("help travel").lines[1], "level: shore, hilltop");

  let unknown: ConsoleAnswer = played.run("travel nowhere");

  assert!(unknown.is_failed);
  assert_eq!(unknown.lines, ["'nowhere' is no level: one of shore, hilltop"]);

  // Without a game, or in a replay with its own level changes, no travel is requested.
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  let mut replaying: ServerConsole = ServerConsole::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });
  let mut idle: ServerConsole = ServerConsole::default();

  for played in [&mut replaying, &mut idle] {
    assert!(played.run("travel hilltop").is_failed);
    assert!(played.take_effects().is_empty());
  }

  assert_eq!(
    idle.run("travel hilltop").lines,
    ["No game is played: travel moves a game once it plays"]
  );
}

/// A seamless travel keeps the game running, so only the load refuses the line.
#[test]
fn refuses_to_travel_while_a_load_runs_over_the_game_played() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let mut line: GameServerLine<'_> = played.server.lend(&played.log_levels, &mut played.effects);

  line.is_loading = true;

  let answer: ConsoleAnswer = wait_line(&mut played.registry.execute(&mut line, "travel hilltop"));

  assert_eq!(
    answer,
    ConsoleAnswer::fail("The game is moving to a level already: travel again once it is there")
  );
  assert!(played.take_effects().is_empty());
}

#[test]
fn asks_play_to_preload_a_level_of_its_graph_only_while_a_game_plays() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let preloaded: ConsoleAnswer = played.run("preload Hilltop");

  assert_eq!(preloaded.lines, ["Preloading level 'hilltop'"]);
  assert!(matches!(
    played.take_effects().as_slice(),
    [GameServerEffect::PreloadLevel { level }] if level == "hilltop"
  ));
  assert!(played.run("preload nowhere").is_failed);

  let mut idle: ServerConsole = ServerConsole::default();

  assert_eq!(
    idle.run("preload hilltop").lines,
    ["No game is played: preload reads a level once a game plays"]
  );
  assert!(idle.take_effects().is_empty());
}

#[test]
fn shows_the_drawn_firearm_and_sends_its_verbs_suggesting_the_one_a_typo_nears() {
  let mut idle: ServerConsole = ServerConsole::default();

  assert_eq!(
    idle.run("weapon"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );

  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  played.server.wait_frame();

  assert_eq!(
    wait_line(&mut played.ask("weapon")),
    ConsoleAnswer::fail("The player has no firearm drawn: take one with 'inventory wield <slot>'")
  );
  assert_eq!(
    played.run("weapon cock"),
    ConsoleAnswer::fail("'cock' is past what weapon takes")
  );
  assert_eq!(
    played.run("weapon relaod"),
    ConsoleAnswer::fail("'relaod' is past what weapon takes; did you mean 'weapon reload'?")
  );

  // With no firearm drawn the loop still takes the command, as it does a reload key.
  let reloaded: ConsoleAnswer = wait_line(&mut played.ask("weapon reload"));

  assert!(!reloaded.is_failed, "{reloaded:?}");
  assert_eq!(reloaded.lines, ["The weapon reloads"]);
}

#[test]
fn sends_the_inventory_verbs_for_the_player_unless_an_owner_is_named() {
  let mut idle: ServerConsole = ServerConsole::default();

  assert_eq!(
    idle.run("inventory give medkit"),
    ConsoleAnswer::fail("No game runs, so there is no player to act for")
  );
  assert_eq!(
    idle.run("inventory give medkit 40"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );
  assert_eq!(
    idle.run("inventory gve medkit"),
    ConsoleAnswer::fail("owner is a whole number, not 'gve'; did you mean 'inventory give'?")
  );
  assert_eq!(
    idle.run("inventory giev medkit"),
    ConsoleAnswer::fail("owner is a whole number, not 'giev'; did you mean 'inventory give'?"),
    "two neighbouring letters swapped are one edit"
  );

  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  played.server.wait_frame();

  let wielded: ConsoleAnswer = wait_line(&mut played.ask("inventory wield none"));

  assert!(!wielded.is_failed, "{wielded:?}");
  assert_eq!(
    wielded.lines,
    [format!("Object {} puts everything away", player_id().get_raw())]
  );

  for line in [
    String::from("inventory drop_active"),
    format!("inventory drop_active {}", player_id().get_raw()),
  ] {
    assert_eq!(
      wait_line(&mut played.ask(&line)),
      ConsoleAnswer::fail("Not taken: nothing is in hand"),
      "{line}"
    );
  }

  assert_eq!(
    played.run("inventory quick_use 5"),
    ConsoleAnswer::fail("slot is 5, past its bounds 1 to 4")
  );
}

#[test]
fn takes_all_a_box_holds_for_the_player_unless_an_owner_is_named() {
  let mut game: GameState = state();
  let standing: ObjectPlace = game
    .world
    .objects
    .get_place(player_id())
    .expect("the player stands somewhere");
  let holder: ObjectId = game
    .world
    .objects
    .create(
      record(String::from("box"), "inventory_box", standing.position),
      standing.level,
    )
    .expect("an id");

  game.world.objects.set_box(holder, ObjectBox::default());
  game
    .world
    .objects
    .set_creature(player_id(), ObjectCreature { health: 1.0 });

  let mut played: ServerConsole = ServerConsole::over(game);
  let (player, holder) = (player_id().get_raw(), holder.get_raw());

  played.server.wait_frame();

  for line in [
    format!("inventory take_all {holder}"),
    format!("inventory take_all {holder} {player}"),
  ] {
    assert_eq!(
      wait_line(&mut played.ask(&line)),
      ConsoleAnswer::succeed(vec![format!("Object {player} takes all it may from object {holder}")]),
      "{line}"
    );
  }

  assert_eq!(
    wait_line(&mut played.ask(&format!("inventory take_all {player}"))),
    ConsoleAnswer::fail("Not taken: it is no inventory box, dead body or item that holds others")
  );
  assert_eq!(
    played.run("inventory take_all"),
    ConsoleAnswer::fail("inventory take_all needs its holder: inventory take_all <holder> [owner]")
  );
}

#[test]
fn writes_every_value_the_game_read_from_its_configs_to_a_file() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let file: PathBuf = std::env::temp_dir().join(format!("xrf-game-values-{}.txt", std::process::id()));
  let answer: ConsoleAnswer = wait_line(&mut played.ask(&format!("export_configs {}", file.display())));
  let values: String = xrf_fs::read_to_string(&file).expect("the values are written");

  xrf_fs::remove_file(&file).expect("the file is removed");
  assert!(!answer.is_failed, "{answer:?}");
  assert_eq!(
    answer.lines,
    [format!("Wrote {} values to {}", values.lines().count(), file.display())]
  );
  assert!(values.contains("\nstamina.walk_power = "), "{values}");

  let folder: PathBuf = std::env::temp_dir();
  let refused: ConsoleAnswer = wait_line(&mut played.ask(&format!("export_configs {}", folder.display())));

  assert!(refused.is_failed, "{refused:?}");
}

#[test]
fn writes_each_serialized_part_of_a_played_world_as_a_save_and_reads_it_back_the_same() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let answer: ConsoleAnswer = wait_line(&mut played.ask("state_check"));

  assert!(!answer.is_failed, "{answer:?}");
  assert!(answer.lines[0].contains("a save's snapshot copies in"), "{answer:?}");
  assert_eq!(answer.lines.len(), 33, "{answer:?}");
  assert!(
    answer.lines[1..]
      .iter()
      .all(|line| line.ends_with("reads back the same")),
    "{answer:?}"
  );
}

#[test]
fn says_the_newest_of_alifes_events_as_counted_within_the_reads_bounds() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(
    played.run("alife events"),
    ConsoleAnswer::fail("No game runs: wait for the one opening, or start one with 'start'")
  );

  played = ServerConsole::running(LoopSession::default());

  assert_eq!(
    played.run("alife events"),
    ConsoleAnswer::succeed(vec![String::from(
      "A-Life told nothing since the game began or was loaded"
    )])
  );

  for (tick, index) in [(10, 1), (10, 2), (20, 3)] {
    played.server.histories.alife.keep(
      tick,
      AlifeEvent::Switched {
        id: ObjectId::of_index(index),
        direction: AlifeSwitchDirection::Online,
      },
    );
  }

  assert_eq!(
    played.run("alife events 2").lines,
    [
      "Tick 20: 3 switched online",
      "Tick 10: 2 switched online",
      "1 older event is kept: ask for more, as alife events <count>",
    ]
  );
  assert_eq!(played.run("alife events").lines.len(), 3, "50 unless counted");
  assert_eq!(
    played.run("alife events 201"),
    ConsoleAnswer::fail("count is 201, past its bounds 0 to 200")
  );
  assert_eq!(
    played.run("alife events many"),
    ConsoleAnswer::fail("count is a whole number, not 'many'")
  );
  assert_eq!(
    played.run("alife events 2 3"),
    ConsoleAnswer::fail("'3' is past what alife events takes")
  );
}

#[test]
fn says_the_changes_of_effects_as_counted_of_one_creature() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  played.server.histories.effects = effect_history();

  assert_eq!(played.run("effects events").lines.len(), 4, "of every creature");
  assert_eq!(
    played.run("effects events 1 2").lines,
    [
      "Tick 30: 2 removed hunger, by command",
      "1 older event is kept: ask for more, as effects events <count> [creature]",
    ]
  );
  assert_eq!(
    wait_line(&mut played.ask("effects status")).lines,
    ["Effects: 0, creatures: 0"]
  );
}

#[test]
fn answers_a_read_of_the_running_game_once_the_loop_read_it() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let mut reply: ConsoleReply = played.ask("alife status");

  assert!(matches!(reply, ConsoleReply::Later(_)));

  let answer: ConsoleAnswer = wait_line(&mut reply);

  assert!(!answer.is_failed, "{answer:?}");
  assert!(
    answer.lines[0].starts_with(&format!("{} objects, ", STALKERS + 1)),
    "{answer:?}"
  );
  assert_eq!(answer.lines.len(), 4, "{answer:?}");
  assert!(answer.lines[2].starts_with("The switch "), "{answer:?}");
  assert!(answer.lines[3].starts_with("The schedule "), "{answer:?}");

  let status: ConsoleAnswer = wait_line(&mut played.ask("status"));

  assert!(status.lines[0].starts_with("Tick "), "{status:?}");
  assert_eq!(status.lines.len(), 3);
}

#[test]
fn answers_a_read_while_the_loop_is_paused() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let game: &GameLoop<GameState> = played.server.game.as_ref().expect("a game runs");

  game
    .pause(GamePauseReason::DEVELOPER)
    .recv_timeout(WAIT)
    .expect("the loop takes the pause");

  assert!(!wait_line(&mut played.ask("status")).is_failed);
}

#[test]
fn says_no_answer_came_once_the_loop_stopped_before_reading() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let game: GameLoop<GameState> = played.server.game.take().expect("a game runs");
  let mut line: GameServerLine<'_> = GameServerLine {
    source: GameCommandSource::Console,
    game: Some(GameServerGame {
      game_loop: &game,
      histories: &played.server.histories,
      save_context: played.server.save_context.as_ref().expect("a game runs"),
    }),
    saves: None,
    frame: None,
    is_development: true,
    is_played: true,
    is_loading: false,
    levels: Vec::new(),
    log_levels: &played.log_levels,
    effects: &mut played.effects,
  };
  let mut reply: ConsoleReply = played.registry.execute(&mut line, "status");

  // Whether the loop stopped before or after the read, the reply must end.
  drop(game);

  let answer: ConsoleAnswer = wait_line(&mut reply);

  assert!(
    !answer.is_failed || answer == ConsoleAnswer::fail(ConsoleReply::LOST),
    "{answer:?}"
  );
}

#[test]
fn answers_a_read_asked_as_the_level_is_replaced() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  assert!(
    played
      .server
      .get_loop()
      .send(world_command(GameWorldCommand::ReplaceLevel(Box::new(next_level(
        Some(*NEXT_LEVEL),
        None
      )))))
      .is_ok()
  );

  // The read runs before or after the replacing tick, never during it.
  let answer: ConsoleAnswer = wait_line(&mut played.ask("alife status"));

  assert!(!answer.is_failed, "{answer:?}");
}

#[test]
fn says_a_movement_command_is_not_taken_while_a_recorded_session_replays() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(30);

  let mut played: ServerConsole = ServerConsole::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });
  let refused: ConsoleAnswer = played.run("noclip");

  assert!(refused.is_failed);
  assert!(refused.lines[0].starts_with("Not taken: the game replays a recorded session to tick 30"));

  let deadline: Instant = Instant::now() + WAIT;

  // The replay ends as the next tick starts, so reaching tick 30 is not enough.
  while played.server.get_loop().is_replaying() {
    assert!(Instant::now() < deadline, "the replay never ended");
    std::thread::sleep(Duration::from_millis(5));
  }

  assert_eq!(
    wait_line(&mut played.ask("noclip")),
    ConsoleAnswer::succeed(vec![String::from("Movement switched")])
  );
}

#[test]
fn sets_the_time_factor_and_moves_the_day_forward_through_the_loop() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());

  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
  assert_eq!(
    wait_line(&mut played.ask("time factor 60")),
    ConsoleAnswer::succeed(vec![String::from("time factor = 60")])
  );
  assert_eq!(
    wait_line(&mut played.ask("time 22:00")),
    ConsoleAnswer::succeed(vec![String::from("Game time moves forward to 22:00")])
  );

  // The day runs on from 22:00 at a minute a second.
  let deadline: Instant = Instant::now() + WAIT;

  loop {
    let time: ConsoleAnswer = wait_line(&mut played.ask("time"));

    if time.lines[0].starts_with("Game time 22:0") {
      assert!(time.lines[0].ends_with("at 60 game seconds a second"), "{time:?}");
      break;
    }

    assert!(Instant::now() < deadline, "the time never moved: {time:?}");
    std::thread::sleep(Duration::from_millis(5));
  }

  // Refused before anything is sent.
  assert!(played.run("time factor 0").is_failed);
  assert!(played.run("time factor fast").is_failed);
  assert!(played.run("time 25:00").is_failed);
}

#[test]
fn sends_a_lines_commands_as_the_lines_own_source() {
  let sources: CommandSources = CommandSources::default();
  let mut played: ServerConsole = ServerConsole::running(LoopSession {
    observer: Some(Box::new(sources.clone())),
    ..LoopSession::default()
  });

  for source in [GameCommandSource::Player, GameCommandSource::Tools] {
    let mut line: GameServerLine<'_> = played.server.lend(&played.log_levels, &mut played.effects);

    line.source = source;

    let answer: ConsoleAnswer = wait_line(&mut played.registry.execute(&mut line, "noclip"));

    assert!(!answer.is_failed, "{answer:?}");
  }

  assert_eq!(sources.get(), [GameCommandSource::Player, GameCommandSource::Tools]);
}

#[test]
fn answers_not_taken_with_the_states_reason_once_the_tick_refused_a_command() {
  let mut played: ServerConsole = ServerConsole::running(LoopSession::default());
  let refused: ConsoleAnswer = wait_line(&mut played.server.send(
    GameCommandKind::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 0.0 })),
    "time factor = 0",
  ));

  assert_eq!(
    refused,
    ConsoleAnswer::fail("Not taken: a time factor of 0 is no number of game seconds a second above 0")
  );

  assert_eq!(
    wait_line(&mut played.ask("time factor")).lines,
    vec!["time factor = 10"]
  );
  assert_eq!(
    wait_line(&mut played.server.send(
      GameCommandKind::World(GameWorldCommand::Time(GameTimeCommand::SetFactor { factor: 6.0 })),
      "time factor = 6"
    )),
    ConsoleAnswer::succeed(vec![String::from("time factor = 6")])
  );
}

#[test]
fn says_a_time_or_rules_command_is_not_taken_while_a_recorded_session_replays() {
  let mut log: LoopCommandLog<GameCommand> = LoopCommandLog::default();

  log.end_at(1_000_000);

  let mut played: ServerConsole = ServerConsole::running(LoopSession {
    replay: Some(log.into()),
    ..LoopSession::default()
  });

  for line in ["time factor 3", "time 22:00", "rules difficulty gameplay master"] {
    let refused: ConsoleAnswer = played.run(line);

    assert!(refused.is_failed, "{refused:?}");
    assert!(
      refused.lines[0].starts_with("Not taken: the game replays"),
      "{refused:?}"
    );
  }

  // A read changes nothing, so it answers during a replay.
  assert!(!wait_line(&mut played.ask("time")).is_failed);
  assert!(!wait_line(&mut played.ask("rules difficulty")).is_failed);
}

#[test]
fn takes_a_save_name_or_none_and_refuses_what_a_save_cannot_be_named() {
  let mut played: ServerConsole = ServerConsole::default();

  assert_eq!(played.run("save").lines, vec![GameServerLine::NO_GAME]);
  assert_eq!(played.run("save a b").lines, vec![GameServerLine::NO_GAME]);
  // A name is text kept in the save, never a path, so only a too long one is refused.
  assert_eq!(played.run("save ../a/b?").lines, vec![GameServerLine::NO_GAME]);
  assert!(played.run(&format!("load {}", "x".repeat(65))).lines[0].starts_with("No save can be named so"));
  assert_eq!(
    played.run("saves delete").lines,
    vec!["saves delete needs its name: saves delete <name>"]
  );
  assert_eq!(
    played.run("load  first light ").lines,
    vec![format!("No save was loaded: {}", GameServerLine::NO_SAVES)]
  );
}
