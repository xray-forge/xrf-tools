use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

use xrf_collections::BTreeMap;
use xrf_renderer_contract::RenderSettings;

use crate::thread::queue::render_command::RenderCommand;

/// State shared by the renderer's handle and its thread under one lock.
///
/// Commands are sent under the lock, and the thread stops only under it after finding none pending, so no command is
/// lost to a stopping thread.
#[derive(Default)]
pub(crate) struct RenderLink {
  /// Channel of the running thread, or `None` while no thread runs.
  pub sender: Option<Sender<RenderCommand>>,
  /// Settings for the next thread to start with.
  pub settings: RenderSettings,
  /// Whether the application is in the background, passed first to the next thread.
  pub is_background: bool,
  /// Whether hidden windows are drawn, passed first to the next thread.
  pub is_drawn_hidden: bool,
  /// Shader overrides for the next thread to start with.
  pub shader_overrides: BTreeMap<String, String>,
  /// Thread started last, which may still be releasing its GPU; the next thread joins it before starting its own.
  pub thread: Option<JoinHandle<()>>,
}
