//! The saves window's game side: it lists the saves as it opens and again once a save was written or deleted, carries
//! each thumbnail through, and turns its clicks into console lines.

use std::path::PathBuf;
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

use xrf_game_overlay::OverlayImages;
use xrf_game_save::{
  SaveCompression, SaveFile, SaveHeader, SaveLevel, SaveMoment, SaveName, SavePlayer, SaveSlot, SaveStore,
};
use xrf_game_server::{GameSaveDeleteAnswer, GameServerLine, GameServerSaves};
use xrf_game_state::GameState;
use xrf_game_state::fixtures::fixture_states::squad_state;
use xrf_game_ui::{UiSavesAction, UiSavesRow};

use crate::fixtures::fixture_presentation::{screenshot_frame, temporary_directory};
use crate::save::game_save_thumbnail::GameSaveThumbnail;
use crate::screen::game_saves_window::GameSavesWindow;
use xrf_game_server::GameSaveContext;
use xrf_game_server::fixtures::fixture_saves::save_context;

/// Writes the save named `name` of an empty body into `store`, in the slot the store gives it, with the thumbnail of a
/// 640 x 400 frame.
fn write_save(store: &SaveStore, name: &str) {
  let game: GameState = squad_state();
  let context: GameSaveContext = save_context(&game.static_data);
  let file: SaveFile = SaveFile {
    header: SaveHeader {
      name: String::from(name),
      origin: context.create_origin(SaveLevel {
        name: String::from("zaton"),
        identity: game.level.identity,
      }),
      moment: SaveMoment {
        tick: 40,
        game_ms: 0,
        time_of_day_s: 9.0 * 3600.0,
        written_unix_ms: 1,
      },
      player: SavePlayer {
        name: String::new(),
        health: 1.0,
      },
      seed: 0,
      parts: Vec::new(),
      migrations: Vec::new(),
      digest: 0,
    },
    thumbnail: GameSaveThumbnail::encode(&screenshot_frame(640, 400)).expect("a thumbnail"),
    body: Vec::new(),
  };

  let slot: SaveSlot = store.find_slot(&SaveName::new(name).expect("a name")).expect("a slot");

  store
    .write(&slot, &file.encode(SaveCompression::DEFAULT).expect("a file"))
    .expect("written");
}

/// Fills `window` over `saves` until its listing came, as the menu's builds do, leasing from `images`.
fn fill_until_listed(window: &mut GameSavesWindow, saves: &GameServerSaves, images: &OverlayImages) -> Vec<UiSavesRow> {
  let until: Instant = Instant::now() + Duration::from_secs(10);

  loop {
    window.fill(Some(saves), true, images);

    if !window.lend().is_listing() {
      return window.lend().get_rows().to_vec();
    }

    assert!(Instant::now() < until, "the saves listed within 10 s");
    thread::sleep(Duration::from_millis(5));
  }
}

#[test]
fn lists_as_it_opens_with_each_thumbnail_leased_and_again_once_a_save_is_deleted() {
  let directory: PathBuf = temporary_directory("saves-window");
  let store: SaveStore = SaveStore::new(directory.clone());

  write_save(&store, "first light");
  write_save(&store, "quicksave_1");

  let saves: GameServerSaves = GameServerSaves::new(directory);
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let mut window: GameSavesWindow = GameSavesWindow::default();
  let rows: Vec<UiSavesRow> = fill_until_listed(&mut window, &saves, &images);

  assert_eq!(rows.len(), 2);
  assert!(rows.iter().all(|row| row.is_readable), "{rows:?}");
  assert!(
    rows.iter().all(|row| row.detail.starts_with("zaton, 09:00, tick 40, ")),
    "{rows:?}"
  );
  assert!(
    rows.iter().all(|row| row
      .thumbnail
      .as_ref()
      .is_some_and(|uri| uri.starts_with(OverlayImages::SCHEME))),
    "{rows:?}"
  );
  assert_eq!(images.count(), 2);

  let (reply, answer): (Sender<GameSaveDeleteAnswer>, Receiver<GameSaveDeleteAnswer>) = mpsc::channel();

  saves.delete(SaveName::new("first light").expect("a name"), reply);
  answer
    .recv_timeout(Duration::from_secs(10))
    .expect("an answer")
    .expect("deleted");

  let rows: Vec<UiSavesRow> = fill_until_listed(&mut window, &saves, &images);

  assert_eq!(
    rows.iter().map(|row| row.name.as_str()).collect::<Vec<&str>>(),
    vec!["quicksave_1"]
  );
  // The last listing's thumbnails are let go, the window holding its one row's; closed, it holds none.
  assert_eq!(images.count(), 1);

  drop(window);

  assert_eq!(images.count(), 0);
}

#[test]
fn turns_clicks_into_lines_and_a_load_over_a_game_closes_the_menu() {
  let mut window: GameSavesWindow = GameSavesWindow::default();

  window
    .lend()
    .ask(UiSavesAction::Save(String::from("before the bridge")));
  window.lend().ask(UiSavesAction::Delete(String::from("old")));

  assert_eq!(
    window.take_asked(true),
    (
      vec![String::from("save before the bridge"), String::from("saves delete old")],
      false
    )
  );

  window.lend().ask(UiSavesAction::Load(String::from("old")));

  assert_eq!(
    window.take_asked(true),
    (vec![String::from("load old"), String::from("menu off")], true)
  );

  window.lend().ask(UiSavesAction::Load(String::from("old")));

  assert_eq!(window.take_asked(false), (vec![String::from("load old")], true));

  window.lend().ask(UiSavesAction::Back);

  assert_eq!(window.take_asked(true), (Vec::new(), true));
}

#[test]
fn says_a_run_keeps_no_saves_with_none_listed() {
  let images: OverlayImages = OverlayImages::new(&egui::Context::default());
  let mut window: GameSavesWindow = GameSavesWindow::default();

  window.fill(None, true, &images);

  assert!(!window.lend().is_listing());
  assert!(window.lend().get_rows().is_empty());
  assert_eq!(window.lend().get_notice(), Some(GameServerLine::NO_SAVES));
}
