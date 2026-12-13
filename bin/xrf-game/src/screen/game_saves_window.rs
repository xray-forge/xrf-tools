use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};

use xrf_game_ui::{UiSaves, UiSavesAction, UiSavesRow};

use crate::console::commands::game_play_commands::GamePlayCommands;
use crate::console::commands::game_save_commands::GameSaveCommands;
use crate::console::game_console_switch::GameConsoleSwitch;
use crate::save::game_save_entry::GameSaveEntry;
use crate::save::game_save_listing::GameSaveListing;
use crate::save::game_saves::GameSaves;
use crate::save::game_saves_listed::GameSavesListed;

/// Game side of the saves window the main menu opens: lists the saves off the main thread as it opens and again
/// whenever a save was written or deleted since, and turns its clicks into console lines.
#[derive(Debug, Default)]
pub(crate) struct GameSavesWindow {
  saves: UiSaves,
  /// The listing on its way.
  listing: Option<Receiver<GameSavesListed>>,
  /// The saves' revision the last listing asked was taken at.
  listed: Option<u64>,
}

impl GameSavesWindow {
  /// Fills the window for a build: takes a listing that came, asks another when the saves changed since the last was
  /// asked and none is on its way, and offers saving while `can_save`.
  pub(crate) fn fill(&mut self, saves: &GameSaves, can_save: bool) {
    if let Some(listing) = &self.listing {
      match listing.try_recv() {
        Err(TryRecvError::Empty) => {}
        Err(TryRecvError::Disconnected) => {
          self.listing = None;
          self.saves.set_notice(Some(String::from("The saves' listing stopped")));
        }
        Ok(listed) => {
          self.listing = None;
          self.show(listed);
        }
      }
    }

    let revision: u64 = saves.get_revision();

    if self.listing.is_none() && self.listed != Some(revision) {
      let (reply, listing): (Sender<GameSavesListed>, Receiver<GameSavesListed>) = mpsc::channel();

      saves.list(true, reply);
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
  /// load does too, closing the menu after it when a game is played, `is_over_game`, as a load in X-Ray leaves its menu.
  pub(crate) fn take_asked(&mut self, is_over_game: bool) -> (Vec<String>, bool) {
    let mut lines: Vec<String> = Vec::new();
    let mut is_closed: bool = false;

    for action in self.saves.take_asked() {
      match action {
        UiSavesAction::Load(name) => {
          lines.push(GameSaveCommands::create_load_line(&name));

          if is_over_game {
            lines.push(GamePlayCommands::create_menu_line(Some(GameConsoleSwitch::Off)));
          }

          is_closed = true;
        }
        UiSavesAction::Delete(name) => lines.push(GameSaveCommands::create_delete_line(&name)),
        UiSavesAction::Save(name) => lines.push(GameSaveCommands::create_save_line(&name)),
        UiSavesAction::Back => is_closed = true,
      }
    }

    (lines, is_closed)
  }

  /// Shows a listing's saves, or why it failed over the rows kept.
  fn show(&mut self, listed: GameSavesListed) {
    match listed {
      Ok(entries) => {
        let now: u64 = GameSaveListing::get_now_unix_ms();

        self.saves.set_rows(
          entries
            .into_iter()
            .map(|entry: GameSaveEntry| {
              let row: UiSavesRow = UiSavesRow::new(
                entry.listing.name.as_str(),
                GameSaveListing::describe(&entry.listing, now),
                entry.listing.summary.is_ok(),
              );

              match entry.thumbnail {
                Some(thumbnail) => row.with_thumbnail(thumbnail),
                None => row,
              }
            })
            .collect(),
        );
        self.saves.set_notice(None);
      }
      Err(reason) => self.saves.set_notice(Some(reason)),
    }
  }
}
