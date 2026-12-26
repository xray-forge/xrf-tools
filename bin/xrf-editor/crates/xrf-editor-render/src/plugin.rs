use std::sync::Arc;

use tauri::plugin::TauriPlugin;
use tauri::webview::{PageLoadEvent, PageLoadPayload, WebviewWindow};
use tauri::{AppHandle, Manager, RunEvent, Runtime, Webview, WindowEvent};
use xrf_cache::{AppCache, DerivedDataCache};
use xrf_directories::InstallLayout;
use xrf_editor_core::execution::ExecutionState;
use xrf_editor_core::window::{WindowCloseApprovals, WindowHandles};
use xrf_renderer::RenderQueue;
use xrf_renderer_host::{RENDERER_CACHE_CLIENT, RendererLibraries};
use xrf_streaming::LoadWorkers;

use crate::device::RenderDeviceWatchers;
use crate::renderer::Renderer;
use crate::texture::TextureReloads;
use crate::viewport::{RenderViewports, ViewportShows};
use crate::world::WorldState;

/// The `render` plugin: the native renderer, the world it draws, and the viewports in each window.
///
/// It manages the units its own commands and the domain plugins use: `Renderer`, `WorldState`, `ViewportShows`,
/// `RenderViewports`, `RenderDeviceWatchers` and `TextureReloads`. A window's viewports and device watch end when a
/// page starts loading over them or the window closes, and the renderer stops when the application exits.
pub struct RenderPlugin;

impl RenderPlugin {
  /// Builds the plugin, which manages its state during setup.
  pub fn init<R: Runtime>() -> TauriPlugin<R> {
    crate::ipc::render::builder()
      .setup(|application, _| {
        // Loaders run on the application's shared pool.
        let workers: LoadWorkers = LoadWorkers::new(application.state::<ExecutionState>().get_pool());
        // Resource directory: the install's root, which is the executable's directory on Windows.
        let libraries: RendererLibraries =
          RendererLibraries::new(application.path().resource_dir().ok().map(InstallLayout::new));
        // Derived data kept between runs: the driver's compiled pipelines and the terrain heights.
        let derived_data: Option<Arc<dyn DerivedDataCache>> = application
          .try_state::<AppCache>()
          .map(|cache| cache.open_derived_data(RENDERER_CACHE_CLIENT));

        let world: WorldState = WorldState::new(workers.clone());
        let watchers: RenderDeviceWatchers = RenderDeviceWatchers::default();
        let queue: RenderQueue = RenderQueue::new(workers, Arc::new(libraries), world.as_render_world())
          .with_device_sink(Arc::new(watchers.clone()));
        let renderer: Renderer = Renderer::new(match derived_data {
          Some(derived_data) => queue.with_derived_data_cache(derived_data),
          None => queue,
        });
        let shows: ViewportShows = ViewportShows::new(world.clone());

        application.manage(RenderViewports::new(renderer.clone(), world.clone(), shows.clone()));
        application.manage(TextureReloads::new(renderer.clone()));
        application.manage(watchers);
        application.manage(renderer);
        application.manage(world);
        application.manage(shows);

        Ok(())
      })
      .on_page_load(Self::on_page_load)
      .on_event(Self::on_event)
      .build()
  }

  /// Detaches a window's viewports and drops its device watch when a page starts loading over it.
  ///
  /// Their channels never learn that the old page is gone.
  fn on_page_load<R: Runtime>(webview: &Webview<R>, payload: &PageLoadPayload<'_>) {
    if payload.event() != PageLoadEvent::Started {
      return;
    }

    if let Some(viewports) = webview.try_state::<RenderViewports>() {
      viewports.detach_window(webview.window().label());
    }

    if let Some(watchers) = webview.try_state::<RenderDeviceWatchers>() {
      watchers.forget_window(webview.window().label());
    }
  }

  /// Handles window closes, window destruction and the application's exit.
  ///
  /// A close the page has not approved is left for the page to decide. An approved one detaches the window's viewports,
  /// holds the window open until the renderer releases it, then destroys it.
  fn on_event<R: Runtime>(application: &AppHandle<R>, event: &RunEvent) {
    let Some(viewports) = application.try_state::<RenderViewports>() else {
      return;
    };

    match event {
      RunEvent::WindowEvent {
        label,
        event: WindowEvent::CloseRequested { api, .. },
        ..
      } => {
        let is_approved: bool = application
          .try_state::<WindowCloseApprovals>()
          .is_some_and(|approvals| approvals.take(label));

        let is_closing: bool = viewports.is_closing(label);

        // The page is prompting the user, and requests the close again once approved. A window already held stays held.
        if !is_approved && !is_closing {
          log::info!("Window '{label}' asked to close without its page's approval, which the page answers first");

          return;
        }

        if is_closing {
          log::info!("Window '{label}' asked to close again while held for the renderer");
        } else {
          log::info!("Window '{label}' closing, as its page approved");
        }

        // A closing window accepts no new viewport.
        if let Some(handles) = application.try_state::<WindowHandles>() {
          handles.forget(label);
        }

        let window: Option<WebviewWindow<R>> = application.get_webview_window(label);
        let released: Option<WebviewWindow<R>> = window.clone();
        let is_held: bool = viewports.close_window(label, move || {
          Self::destroy(released.as_ref(), "once the renderer let go of it");
        });

        // An approved window is closed only by its destroy: Tauri holds every close while the page still listens for
        // close requests, which it may do after approving.
        api.prevent_close();

        if is_held {
          log::info!("Window '{label}' held open until the renderer lets go of it");
        } else {
          log::info!("Window '{label}' closes now: no viewport drew in it");

          Self::destroy(window.as_ref(), "as its page approved");
        }
      }
      RunEvent::WindowEvent {
        label,
        event: WindowEvent::Destroyed,
        ..
      } => {
        viewports.forget_window(label);

        if let Some(watchers) = application.try_state::<RenderDeviceWatchers>() {
          watchers.forget_window(label);
        }

        if let Some(handles) = application.try_state::<WindowHandles>() {
          handles.forget(label);
        }
      }
      RunEvent::Exit => viewports.shut_down(),
      _ => {}
    }
  }

  /// Destroys a closing window, logging `reason`; Tauri does it after the current event.
  fn destroy<R: Runtime>(window: Option<&WebviewWindow<R>>, reason: &str) {
    if let Some(window) = window {
      match window.destroy() {
        Ok(()) => log::info!("Window '{}' destroyed {reason}", window.label()),
        Err(error) => log::error!("Window '{}' cannot be closed: {error}", window.label()),
      }
    }
  }
}
