use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use xrf_game_command::{CommandDeclaration, CommandRefusal};
use xrf_game_overlay::{OverlayImageLease, OverlayImages};
use xrf_game_server::{
  GameLoadArguments, GameLoadCommand, GameSaveArguments, GameSaveCommand, GameSaveListing, GameSavesDeleteArguments,
  GameSavesDeleteCommand, GameSavesListed, GameServerLine, GameServerSaves,
};
use xrf_game_ui::{UiSaves, UiSavesAction, UiSavesRow};

use crate::console::commands::menu::game_menu_command::{GameMenuArguments, GameMenuCommand};
use crate::save::game_save_entry::GameSaveEntry;

/// Game side of the saves window the main menu opens: lists the saves off the main thread as it opens and again
/// whenever a save was written or deleted since, leases the thumbnails of the saves listed for as long as they are, and
/// turns its clicks into console lines every run holds (`create_release_line`).
#[derive(Debug, Default)]
pub(crate) struct GameSavesWindow {
  saves: UiSaves,
  /// The listing on its way.
  listing: Option<Receiver<GameSavesListed<GameSaveEntry>>>,
  /// The saves' revision the last listing asked was taken at.
  listed: Option<u64>,
  /// The thumbnails of the saves listed, let go with the window or the next listing.
  thumbnails: Vec<OverlayImageLease>,
}

impl GameSavesWindow {
  /// Fills the window for a build: takes a listing that came, its thumbnails leased from `images`, asks another of
  /// `saves` when they changed since the last was asked and none is on its way, and offers saving while `can_save`;
  /// with no saves, it says the run keeps none, as a listing's failure shows.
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

  /// Lends the window to the layer build.
  pub(crate) fn lend(&mut self) -> &mut UiSaves {
    &mut self.saves
  }

  /// Takes what was clicked since the last take as console lines, and whether the window closes: Back closes it, and a
  /// load does too, closing the menu after it when a game is played, `is_over_game`, as a load in X-Ray leaves its
  /// menu.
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

  /// Adds `line`, a declared command's built line, to `lines`; one refused, as a name past a console line's length
  /// is, is logged and left out.
  fn push_line(lines: &mut Vec<String>, line: Result<String, CommandRefusal>) {
    match line {
      Ok(line) => lines.push(line),
      Err(refusal) => log::error!("A line of the saves window is refused: {refusal}"),
    }
  }

  /// Shows a listing's saves, each thumbnail leased from `images` in place of the last listing's, or why it failed over
  /// the rows kept.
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
        // The last listing's thumbnails are let go only now, no row showing them any longer.
        self.thumbnails = thumbnails;
      }
      Err(reason) => self.saves.set_notice(Some(reason)),
    }
  }
}
