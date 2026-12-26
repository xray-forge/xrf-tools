use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use xrf_collections::HashMap;

use crate::input::{XrayInput, XrayInputAnswer};
use crate::vfs::XrayVfs;

/// Inputs resolved by reads, each with the answer of the snapshot at that time. Clones share one record.
#[derive(Clone, Debug, Default)]
pub struct XrayInputRecord {
  inputs: Arc<Mutex<HashMap<XrayInput, XrayInputAnswer>>>,
}

impl XrayInputRecord {
  pub fn new() -> Self {
    Self::default()
  }

  /// Records an input with the current answer of `vfs`, unless it is already recorded.
  pub(crate) fn record(&self, vfs: &XrayVfs, input: XrayInput) {
    if self.lock().contains_key(&input) {
      return;
    }

    // Answered outside the lock, so concurrent readers wait only for the insert.
    let answer: XrayInputAnswer = vfs.answer_input(&input);

    self.lock().entry(input).or_insert(answer);
  }

  /// Returns whether `other` is a handle to this same record, not one with equal inputs.
  pub fn ptr_eq(&self, other: &Self) -> bool {
    Arc::ptr_eq(&self.inputs, &other.inputs)
  }

  /// Adds the inputs of another record, keeping answers this one already has.
  pub fn extend_from(&self, other: &Self) {
    if self.ptr_eq(other) {
      return;
    }

    // Copied first, so the two locks are never held together and cannot deadlock.
    let other: Vec<(XrayInput, XrayInputAnswer)> = other.list();
    let mut inputs: MutexGuard<'_, HashMap<XrayInput, XrayInputAnswer>> = self.lock();

    for (input, answer) in other {
      inputs.entry(input).or_insert(answer);
    }
  }

  /// Returns the recorded answer for an input, or `None` when it was not read.
  pub fn get(&self, input: &XrayInput) -> Option<XrayInputAnswer> {
    self.lock().get(input).copied()
  }

  /// Returns a new record with the inputs `keep` accepts and their answers, so a commit depends only on those.
  pub fn to_filtered(&self, keep: impl Fn(&XrayInput) -> bool) -> Self {
    let inputs: HashMap<XrayInput, XrayInputAnswer> = self
      .lock()
      .iter()
      .filter(|(input, _)| keep(input))
      .map(|(input, answer)| (input.clone(), *answer))
      .collect();

    Self {
      inputs: Arc::new(Mutex::new(inputs)),
    }
  }

  /// Returns an independent copy of this record; a clone would share later inputs.
  pub fn to_detached(&self) -> Self {
    self.to_filtered(|_| true)
  }

  /// Returns every recorded input with its answer, in no particular order.
  pub fn list(&self) -> Vec<(XrayInput, XrayInputAnswer)> {
    self
      .lock()
      .iter()
      .map(|(input, answer)| (input.clone(), *answer))
      .collect()
  }

  /// Returns the inputs `vfs` now answers differently, in no particular order.
  pub fn list_moved_in(&self, vfs: &XrayVfs) -> Vec<XrayInput> {
    self
      .list()
      .into_iter()
      .filter(|(input, answer)| vfs.answer_input(input) != *answer)
      .map(|(input, _)| input)
      .collect()
  }

  /// Returns whether `vfs` still gives the recorded answer to every input.
  pub fn is_current_in(&self, vfs: &XrayVfs) -> bool {
    self
      .list()
      .iter()
      .all(|(input, answer)| vfs.answer_input(input) == *answer)
  }

  pub fn len(&self) -> usize {
    self.lock().len()
  }

  pub fn is_empty(&self) -> bool {
    self.len() == 0
  }

  /// Locks the inputs, ignoring poisoning: an input is only ever inserted whole.
  fn lock(&self) -> MutexGuard<'_, HashMap<XrayInput, XrayInputAnswer>> {
    self.inputs.lock().unwrap_or_else(PoisonError::into_inner)
  }
}
