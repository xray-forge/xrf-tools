use crate::saves::ui_saves_action::UiSavesAction;
use crate::saves::ui_saves_row::UiSavesRow;

/// Saves window that the main menu opens in place of its buttons.
///
/// It holds the listed saves, the name typed for a new one, the save whose deletion awaits confirmation, and the queued
/// clicks. It uses no egui types; `UiSavesView` draws it.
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
  /// Shows `rows`, newest first, from the next build, and drops the confirmation of a save no longer listed.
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

  /// Sets whether a listing is on its way, which the window shows while it lists no saves.
  pub fn set_listing(&mut self, is_listing: bool) {
    self.is_listing = is_listing;
  }

  /// Returns whether a listing is on its way.
  pub fn is_listing(&self) -> bool {
    self.is_listing
  }

  /// Shows `notice` under the list, such as the reason a listing failed; `None` clears it.
  pub fn set_notice(&mut self, notice: Option<String>) {
    self.notice = notice;
  }

  /// Returns the notice shown under the list.
  pub fn get_notice(&self) -> Option<&str> {
    self.notice.as_deref()
  }

  /// Sets whether saving is offered, which needs a game being played.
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

  /// Returns the name typed for a new save, for its text field to edit.
  pub fn get_name_mut(&mut self) -> &mut String {
    &mut self.name
  }

  /// Returns the save whose deletion awaits confirmation.
  pub fn get_deleting(&self) -> Option<&str> {
    self.deleting.as_deref()
  }

  /// Shows the confirmation for deleting save `name`; `None` cancels it.
  pub fn set_deleting(&mut self, name: Option<String>) {
    self.deleting = name;
  }

  /// Queues `action` for the game.
  pub fn ask(&mut self, action: UiSavesAction) {
    self.asked.push(action);
  }

  /// Takes the clicks queued since the last take, in order.
  pub fn take_asked(&mut self) -> Vec<UiSavesAction> {
    std::mem::take(&mut self.asked)
  }
}
