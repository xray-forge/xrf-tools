use std::sync::Arc;

use xrf_collections::{HashMap, HashSet};
use xrf_units::format_bytes;

use crate::content::ContentId;
use crate::content::held_content::HeldContent;
use crate::tauri_result::TauriResult;

/// Stored content, its holders and its total size.
pub(crate) struct ContentStoreState {
  budget: u64,
  contents: HashMap<ContentId, HeldContent>,
  /// Content ids of each holder, by holder number.
  holders: HashMap<u64, HashSet<ContentId>>,
  held_bytes: u64,
  /// Counter of puts and reads, which dates each content's last use.
  reached: u64,
  next_holder: u64,
}

impl ContentStoreState {
  pub(crate) fn new(budget: u64) -> Self {
    Self {
      budget,
      contents: HashMap::default(),
      holders: HashMap::default(),
      held_bytes: 0,
      reached: 0,
      next_holder: 0,
    }
  }

  pub(crate) fn get_held_bytes(&self) -> u64 {
    self.held_bytes
  }

  /// Adds an empty holder and returns its number.
  pub(crate) fn add_holder(&mut self) -> u64 {
    self.next_holder += 1;
    self.holders.insert(self.next_holder, HashSet::default());

    self.next_holder
  }

  /// Stores `bytes` under `id` for `holder`, sharing any stored copy, then drops the least recently used content while
  /// the budget is exceeded.
  ///
  /// # Errors
  ///
  /// Returns an error when other bytes are already stored under the same id.
  pub(crate) fn put(&mut self, holder: u64, id: ContentId, bytes: Arc<[u8]>) -> TauriResult<()> {
    self.reached += 1;

    match self.contents.get_mut(&id) {
      Some(held) if held.bytes != bytes => {
        return Err(String::from("Content collides with other content held under its key"));
      }
      Some(held) => held.reached = self.reached,
      None => {
        self.held_bytes += bytes.len() as u64;
        self.contents.insert(
          id,
          HeldContent {
            bytes,
            reached: self.reached,
          },
        );
      }
    }

    self.holders.entry(holder).or_default().insert(id);
    self.fit();

    Ok(())
  }

  /// Returns the bytes stored under `id` and marks them as just used, or `None` when they were dropped.
  pub(crate) fn get(&mut self, id: ContentId) -> Option<Arc<[u8]>> {
    let held: &mut HeldContent = self.contents.get_mut(&id)?;

    self.reached += 1;
    held.reached = self.reached;

    Some(Arc::clone(&held.bytes))
  }

  pub(crate) fn contains(&self, id: ContentId) -> bool {
    self.contents.contains_key(&id)
  }

  /// Releases everything `holder` has except `kept`, and drops the content no one holds any more.
  pub(crate) fn retain(&mut self, holder: u64, kept: &HashSet<ContentId>) {
    if let Some(held) = self.holders.get_mut(&holder) {
      held.retain(|id| kept.contains(id));
    }

    self.drop_unheld();
  }

  /// Removes `holder` and drops the content no one else holds.
  pub(crate) fn release(&mut self, holder: u64) {
    self.holders.remove(&holder);
    self.drop_unheld();
  }

  fn drop_unheld(&mut self) {
    let held: HashSet<ContentId> = self.holders.values().flatten().copied().collect();

    self.contents.retain(|id, _| held.contains(id));
    self.held_bytes = self.contents.values().map(|content| content.bytes.len() as u64).sum();
  }

  /// Drops the least recently used content until the rest fits the budget, even content just stored when it alone
  /// exceeds it. A step that needs dropped content fails with an error.
  fn fit(&mut self) {
    while self.held_bytes > self.budget {
      let Some(oldest) = self
        .contents
        .iter()
        .min_by_key(|(_, content)| content.reached)
        .map(|(id, _)| *id)
      else {
        break;
      };
      let Some(content) = self.contents.remove(&oldest) else {
        break;
      };

      self.held_bytes -= content.bytes.len() as u64;
      self.holders.values_mut().for_each(|held| {
        held.remove(&oldest);
      });

      log::warn!(
        "Let {} of content go, the least recently reached, to keep within the {} held for undo",
        format_bytes(content.bytes.len() as u64),
        format_bytes(self.budget)
      );
    }
  }
}
