use crate::saves::ui_saves_action::UiSavesAction;
use crate::saves::ui_saves_row::UiSavesRow;

/// The saves window the main menu opens in place of its buttons: the saves listed newest first, whether a listing is
/// on its way, why the last one failed, whether a game is played to save, the name typed for a new save, the save
/// whose deletion awaits its confirm, and what was clicked for the game to do. It uses no egui types; `UiSavesView`
/// draws it.
#[derive(Debug, Default)]
pub struct UiSaves {
  rows: Vec<UiSavesRow>,
  is_listing: bool,
  notice: Option<String>,
  can_save: bool,
  name: String,
  deleting: Option<String>,
  asked: Vec<UiSavesAction>,
}

impl UiSaves {
  /// Shows `rows` from the next build, newest first, dropping the confirm of a save no longer listed.
  pub fn set_rows(&mut self, rows: Vec<UiSavesRow>) {
    if self
      .deleting
      .as_ref()
      .is_some_and(|deleting| !rows.iter().any(|row| row.name == *deleting))
    {
      self.deleting = None;
    }

    self.rows = rows;
  }

  /// Returns the saves listed, newest first.
  pub fn get_rows(&self) -> &[UiSavesRow] {
    &self.rows
  }

  /// Says whether a listing is on its way, as the window shows while it has none yet.
  pub fn set_listing(&mut self, is_listing: bool) {
    self.is_listing = is_listing;
  }

  /// Returns whether a listing is on its way.
  pub fn is_listing(&self) -> bool {
    self.is_listing
  }

  /// Shows `notice` under the list, as why the saves did not list; none clears it.
  pub fn set_notice(&mut self, notice: Option<String>) {
    self.notice = notice;
  }

  /// Returns the notice shown under the list.
  pub fn get_notice(&self) -> Option<&str> {
    self.notice.as_deref()
  }

  /// Offers saving only while `can_save`: a game is played.
  pub fn set_can_save(&mut self, can_save: bool) {
    self.can_save = can_save;
  }

  /// Returns whether saving is offered.
  pub fn can_save(&self) -> bool {
    self.can_save
  }

  /// Returns the name typed for a new save.
  pub fn get_name(&self) -> &str {
    &self.name
  }

  /// Lends the name typed for a new save, as its text field edits it.
  pub fn get_name_mut(&mut self) -> &mut String {
    &mut self.name
  }

  /// Returns the save whose deletion awaits its confirm.
  pub fn get_deleting(&self) -> Option<&str> {
    self.deleting.as_deref()
  }

  /// Asks the confirm of deleting save `name`, or cancels it with none.
  pub fn set_deleting(&mut self, name: Option<String>) {
    self.deleting = name;
  }

  /// Queues `action` for the game.
  pub fn ask(&mut self, action: UiSavesAction) {
    self.asked.push(action);
  }

  /// Takes what was clicked since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<UiSavesAction> {
    std::mem::take(&mut self.asked)
  }
}
