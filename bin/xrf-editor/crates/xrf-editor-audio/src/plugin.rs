use tauri::plugin::TauriPlugin;
use tauri::webview::{PageLoadEvent, PageLoadPayload};
use tauri::{AppHandle, Manager, RunEvent, Runtime, Webview, WindowEvent};
use xrf_audio::{AudioAcoustics, AudioEngineSettings, AudioServer};
use xrf_directories::InstallLayout;

use crate::focus::AudioFocus;
use crate::preview::{PreviewEvents, PreviewTransports};
use crate::settings::AudioSettingsStore;

/// The `audio` plugin: the application's one `xrf_audio::AudioServer` with Steam Audio acoustics, its settings, the
/// window focus and the page's previews.
///
/// Domains play their own sounds through the managed state. A window's previews close when its page reloads or the
/// window closes, and the server shuts down when the application exits.
pub struct AudioPlugin;

impl AudioPlugin {
  /// Builds the plugin. Its setup starts the server and manages the state.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::audio::builder()
      .setup(|application, _| {
        let store: AudioSettingsStore = AudioSettingsStore::open(application);
        let events: PreviewEvents = PreviewEvents::default();
        // Tauri resolves its resources to the root of the install, which is the executable's directory on Windows.
        let acoustics: AudioAcoustics =
          AudioAcoustics::load_installed(application.path().resource_dir().ok().map(InstallLayout::new).as_ref());
        let server: AudioServer = AudioServer::start(
          AudioEngineSettings::default(),
          store.get().output,
          acoustics,
          events.clone(),
        )?;
        let focus: AudioFocus = AudioFocus::default();

        server.set_spatialization(store.get().spatialization);
        focus.apply(&server, &store);
        application.manage(PreviewTransports::new(server.clone(), &events));
        application.manage(server);
        application.manage(focus);
        application.manage(store);

        Ok(())
      })
      .on_page_load(Self::on_page_load)
      .on_event(Self::on_event)
      .build()
  }

  /// Closes a window's previews when its page starts loading, since the page that opened them can no longer do it.
  fn on_page_load<R: Runtime>(webview: &Webview<R>, payload: &PageLoadPayload<'_>) {
    if payload.event() == PageLoadEvent::Started
      && let Some(transports) = webview.try_state::<PreviewTransports>()
    {
      transports.close_window(webview.window().label());
    }
  }

  fn on_event<R: Runtime>(application: &AppHandle<R>, event: &RunEvent) {
    match event {
      RunEvent::WindowEvent {
        label,
        event: WindowEvent::Focused(is_focused),
        ..
      } => Self::follow_focus(application, label, *is_focused),
      RunEvent::WindowEvent {
        label,
        event: WindowEvent::Destroyed,
        ..
      } => {
        Self::follow_focus(application, label, false);

        if let Some(transports) = application.try_state::<PreviewTransports>() {
          transports.close_window(label);
        }
      }
      RunEvent::Exit => {
        if let Some(transports) = application.try_state::<PreviewTransports>() {
          transports.shut_down();
        }
      }
      _ => {}
    }
  }

  /// Records the window's focus, and updates the gains when the application enters or leaves the background.
  fn follow_focus<R: Runtime>(application: &AppHandle<R>, label: &str, is_focused: bool) {
    let (Some(focus), Some(server), Some(store)) = (
      application.try_state::<AudioFocus>(),
      application.try_state::<AudioServer>(),
      application.try_state::<AudioSettingsStore>(),
    ) else {
      return;
    };

    if focus.set_window_focused(label, is_focused) {
      focus.apply(&server, &store);
    }
  }
}
