use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use xrf_game_command::{CommandArgumentError, CommandDeclaration};
use xrf_game_overlay::{OverlayImageLease, OverlayImages};
use xrf_game_server::{
  GameLoadArguments, GameLoadCommand, GameSaveArguments, GameSaveCommand, GameSaveListing, GameSavesDeleteArguments,
  GameSavesDeleteCommand, GameSavesListed, GameServerLine, GameServerSaves,
};
use xrf_game_ui::{UiSaves, UiSavesAction, UiSavesRow};

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::save::game_save_entry::GameSaveEntry;

/// Game side of the main menu's saves window.
///
/// It lists the saves off the main thread when it opens and after every change of them, leases their thumbnails, and
/// turns clicks into console lines every run accepts.
#[derive(Debug, Default)]
pub(crate) struct GameSavesWindow {
  saves: UiSaves,
  /// Pending listing.
  listing: Option<Receiver<GameSavesListed<GameSaveEntry>>>,
  /// Revision of the saves at the last listing requested.
  listed: Option<u64>,
  /// Leased thumbnails of the listed saves.
  thumbnails: Vec<OverlayImageLease>,
}

impl GameSavesWindow {
  /// Fills the window for a build: takes a finished listing and requests another when `saves` changed.
  ///
  /// It offers saving when `can_save`. Without `saves` it shows that the run keeps none.
  pub(crate) fn fill(&mut self, saves: Option<&GameServerSaves>, can_save: bool, images: &OverlayImages) {
    let Some(saves) = saves else {
      self.saves.set_notice(Some(String::from(GameServerLine::NO_SAVES)));
      self.saves.set_listing(false);
      self.saves.set_can_save(can_save);

      return;
    };

    if let Some(listing) = &self.listing {
      match listing.try_recv() {
        Err(TryRecvError::Empty) => {}
        Err(TryRecvError::Disconnected) => {
          self.listing = None;
          self.saves.set_notice(Some(String::from("The saves' listing stopped")));
        }
        Ok(listed) => {
          self.listing = None;
          self.show(listed, images);
        }
      }
    }

    let revision: u64 = saves.get_revision();

    if self.listing.is_none() && self.listed != Some(revision) {
      let (reply, listing): (
        Sender<GameSavesListed<GameSaveEntry>>,
        Receiver<GameSavesListed<GameSaveEntry>>,
      ) = mpsc::channel();

      saves.list(reply, GameSaveEntry::from);
      self.listing = Some(listing);
      self.listed = Some(revision);
    }

    self.saves.set_listing(self.listing.is_some());
    self.saves.set_can_save(can_save);
  }

  /// Returns the window for the overlay build.
  pub(crate) fn lend(&mut self) -> &mut UiSaves {
    &mut self.saves
  }

  /// Takes the clicks since the last call as console lines, and whether the window closes.
  ///
  /// Back and a load close it. A load over a game (`is_over_game`) also closes the menu, as in X-Ray.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> (Vec<String>, bool) {
    let mut lines: Vec<String> = Vec::new();
    let mut is_closed: bool = false;

    for action in self.saves.take_asked() {
      match action {
        UiSavesAction::Load(name) => {
          Self::push_line(
            &mut lines,
            GameLoadCommand::create_release_line(&GameLoadArguments { name: Some(name) }),
          );

          if is_over_game {
            Self::push_line(
              &mut lines,
              GameMenuCommand::create_release_line(&GameMenuArguments { switch: Some(false) }),
            );
          }

          is_closed = true;
        }
        UiSavesAction::Delete(name) => Self::push_line(
          &mut lines,
          GameSavesDeleteCommand::create_release_line(&GameSavesDeleteArguments { name }),
        ),
        UiSavesAction::Save(name) => {
          Self::push_line(
            &mut lines,
            GameSaveCommand::create_release_line(&GameSaveArguments { name: Some(name) }),
          );
        }
        UiSavesAction::Back => is_closed = true,
      }
    }

    (lines, is_closed)
  }

  /// Adds `line` to `lines`. A refused line, such as one with a name too long for the console, is logged and left out.
  fn push_line(lines: &mut Vec<String>, line: Result<String, CommandArgumentError>) {
    match line {
      Ok(line) => lines.push(line),
      Err(error) => log::error!("A line of the saves window is refused: {error}"),
    }
  }

  /// Shows a finished listing with thumbnails leased from `images`, or its failure above the previous rows.
  fn show(&mut self, listed: GameSavesListed<GameSaveEntry>, images: &OverlayImages) {
    match listed {
      Ok(entries) => {
        let now: u64 = GameSaveListing::get_now_unix_ms();
        let mut thumbnails: Vec<OverlayImageLease> = Vec::with_capacity(entries.len());
        let rows: Vec<UiSavesRow> = entries
          .into_iter()
          .map(|entry: GameSaveEntry| {
            let row: UiSavesRow = UiSavesRow::new(
              entry.listing.get_name(),
              GameSaveListing::describe(&entry.listing, now),
              entry.listing.summary.is_ok(),
            );

            match entry
              .thumbnail
              .and_then(|thumbnail| images.lease(entry.listing.slot.as_str(), &thumbnail))
            {
              Some(lease) => {
                let row: UiSavesRow = row.with_thumbnail(lease.get_uri());

                thumbnails.push(lease);

                row
              }
              None => row,
            }
          })
          .collect();

        self.saves.set_rows(rows);
        self.saves.set_notice(None);
        // The previous thumbnails are released only now that no row shows them.
        self.thumbnails = thumbnails;
      }
      Err(reason) => self.saves.set_notice(Some(reason)),
    }
  }
}
