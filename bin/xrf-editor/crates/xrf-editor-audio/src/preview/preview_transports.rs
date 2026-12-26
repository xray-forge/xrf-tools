use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use tauri::ipc::Channel;
use xrf_audio::{
  AudioBus, AudioEvent, AudioEventSink, AudioServer, AudioTransportCommand, AudioTransportId, AudioTransportState,
  SoundPeaks,
};
use xrf_collections::HashMap;
use xrf_editor_core::TauriResult;

/// Open previews: sounds opened by a domain for a window's page, played on the Previews bus like a media element.
///
/// A preview stays open until the page closes it, or its window reloads or closes. The server's control thread sends
/// each changed state, position included, to the channel of the watching page.
#[derive(Clone)]
pub struct PreviewTransports {
  server: AudioServer,
  previews: PreviewTable,
  /// Times each window's previews were closed, by window label. A preview opened across a close belongs to a page that
  /// no longer exists.
  closings: Arc<Mutex<HashMap<String, u64>>>,
}

/// Previews by id, shared with the server's event sink.
type PreviewTable = Arc<Mutex<HashMap<AudioTransportId, PreviewEntry>>>;

struct PreviewEntry {
  /// Label of the window whose page opened the preview.
  window: String,
  /// Encoded sound, kept to read its waveform.
  bytes: Arc<[u8]>,
  watcher: Option<Channel<AudioTransportState>>,
}

/// Event sink of the server, which sends each preview's state to the watching page. It holds the table and not the
/// server.
#[derive(Clone, Default)]
pub struct PreviewEvents {
  previews: PreviewTable,
}

impl AudioEventSink for PreviewEvents {
  fn send(&mut self, event: AudioEvent) {
    match event {
      AudioEvent::TransportChanged { id, state } => {
        let mut previews: MutexGuard<'_, HashMap<AudioTransportId, PreviewEntry>> = lock(&self.previews);

        if let Some(entry) = previews.get_mut(&id)
          && let Some(watcher) = &entry.watcher
          // The channel of a closed page refuses the state, so the preview is no longer watched.
          && watcher.send(state).is_err()
        {
          entry.watcher = None;
        }
      }
    }
  }
}

impl PreviewTransports {
  /// Creates the previews of `server`, which must have been started with `events`.
  pub fn new(server: AudioServer, events: &PreviewEvents) -> Self {
    Self {
      server,
      previews: Arc::clone(&events.previews),
      closings: Arc::default(),
    }
  }

  /// Opens the sound in `bytes` as a preview for the page of the window labelled `window`, stopped at its start.
  ///
  /// # Errors
  ///
  /// Returns an error when the bytes are not a supported sound, or the window reloads or closes while the preview
  /// opens.
  pub fn open(&self, bytes: Arc<[u8]>, window: &str) -> TauriResult<AudioTransportId> {
    let closings: u64 = self.get_closings(window);
    let id: AudioTransportId = self
      .server
      .open_transport(Arc::clone(&bytes), AudioBus::Previews)
      .map_err(|error| format!("Cannot preview the sound: {error}"))?;
    let mut previews: MutexGuard<'_, HashMap<AudioTransportId, PreviewEntry>> = lock(&self.previews);

    // Checked under the table's lock: an earlier close has already raised the count, and a later one finds the entry.
    if self.get_closings(window) != closings {
      drop(previews);
      self.server.close_transport(id);

      return Err(String::from("The page loaded again while the preview opened"));
    }

    previews.insert(
      id,
      PreviewEntry {
        window: window.to_owned(),
        bytes,
        watcher: None,
      },
    );

    Ok(id)
  }

  /// Plays the preview from its current position, or from the start once it has ended.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open, or the sound cannot play.
  pub fn play(&self, id: AudioTransportId) -> TauriResult<()> {
    self.steer(id, AudioTransportCommand::Play)
  }

  /// Pauses the preview at its current position.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open, or the audio thread takes no commands.
  pub fn pause(&self, id: AudioTransportId) -> TauriResult<()> {
    self.steer(id, AudioTransportCommand::Pause)
  }

  /// Stops the preview and returns it to its start.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open, or the audio thread takes no commands.
  pub fn stop(&self, id: AudioTransportId) -> TauriResult<()> {
    self.steer(id, AudioTransportCommand::Stop)
  }

  /// Moves the preview to `position`.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open, or the sound cannot play from there.
  pub fn seek(&self, id: AudioTransportId, position: Duration) -> TauriResult<()> {
    self.steer(id, AudioTransportCommand::Seek(position))
  }

  /// Sets whether the preview starts over at its end.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open.
  pub fn set_looped(&self, id: AudioTransportId, is_looped: bool) -> TauriResult<()> {
    self.steer(id, AudioTransportCommand::SetLooped(is_looped))
  }

  /// Returns the current state of the preview.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open.
  pub fn describe(&self, id: AudioTransportId) -> TauriResult<AudioTransportState> {
    self.server.describe_transport(id).map_err(|error| error.to_string())
  }

  /// Sends the preview's state to `watcher` from the server's next tick and on every change, until the preview closes.
  ///
  /// A second watcher replaces the first.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open.
  pub fn watch(&self, id: AudioTransportId, watcher: Channel<AudioTransportState>) -> TauriResult<()> {
    lock(&self.previews)
      .get_mut(&id)
      .ok_or_else(|| Self::new_missing(id))?
      .watcher = Some(watcher);
    self.server.resend_transport(id);

    Ok(())
  }

  /// Reads the loudest sample of each of `count` stretches of the preview's sound, decoding it on the calling thread.
  ///
  /// # Errors
  ///
  /// Returns an error when the preview is not open, or the sound cannot be decoded.
  pub fn read_peaks(&self, id: AudioTransportId, count: usize) -> TauriResult<SoundPeaks> {
    let bytes: Arc<[u8]> = lock(&self.previews)
      .get(&id)
      .map(|entry| Arc::clone(&entry.bytes))
      .ok_or_else(|| Self::new_missing(id))?;

    SoundPeaks::read(bytes, count).map_err(|error| format!("Cannot read the sound's waveform: {error}"))
  }

  /// Stops and closes the preview; one already closed is ignored.
  pub fn close(&self, id: AudioTransportId) {
    if lock(&self.previews).remove(&id).is_some() {
      self.server.close_transport(id);
    }
  }

  /// Stops and closes the previews opened by the window labelled `window`, when it reloads or closes.
  pub fn close_window(&self, window: &str) {
    // Counted before the table is searched, so a preview opening meanwhile is either found here or sees the new count.
    *self.lock_closings().entry(window.to_owned()).or_default() += 1;

    let closed: Vec<AudioTransportId> = lock(&self.previews)
      .extract_if(|_, entry| entry.window == window)
      .map(|(id, _)| id)
      .collect();

    for id in closed {
      self.server.close_transport(id);
    }
  }

  /// Closes every preview and ends the server's control thread, when the application exits.
  pub fn shut_down(&self) {
    self.server.shut_down();
    lock(&self.previews).clear();
  }

  fn steer(&self, id: AudioTransportId, command: AudioTransportCommand) -> TauriResult<()> {
    if !lock(&self.previews).contains_key(&id) {
      return Err(Self::new_missing(id));
    }

    self
      .server
      .steer_transport(id, command)
      .map_err(|error| error.to_string())
  }

  /// Returns how many times the previews of the window labelled `window` were closed.
  fn get_closings(&self, window: &str) -> u64 {
    self.lock_closings().get(window).copied().unwrap_or(0)
  }

  // A count changes in one step, so it is still valid after a panic.
  fn lock_closings(&self) -> MutexGuard<'_, HashMap<String, u64>> {
    self.closings.lock().unwrap_or_else(PoisonError::into_inner)
  }

  fn new_missing(id: AudioTransportId) -> String {
    format!("No preview {id:?} is open")
  }
}

fn lock(previews: &PreviewTable) -> MutexGuard<'_, HashMap<AudioTransportId, PreviewEntry>> {
  previews.lock().unwrap_or_else(PoisonError::into_inner)
}
