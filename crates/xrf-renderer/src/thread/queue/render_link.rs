use std::collections::BTreeMap;
use std::sync::mpsc::Sender;
use std::thread::JoinHandle;

use xrf_renderer_contract::RenderSettings;

use crate::thread::queue::render_command::RenderCommand;

/// What the renderer's handle and its thread share, under one lock: commands are sent under it, and the thread only
/// stops under it after finding none pending, so nothing sent is ever lost to a stopping thread.
#[derive(Default)]
pub(crate) struct RenderLink {
  /// The running thread's channel, or `None` while no thread runs.
  pub sender: Option<Sender<RenderCommand>>,
  /// The settings a thread started next begins with.
  pub settings: RenderSettings,
  /// Whether the application was last said to be in the background, which a thread started next is told first.
  pub is_background: bool,
  /// Whether hidden windows were last said to be drawn, which a thread started next is told first.
  pub is_drawn_hidden: bool,
  /// The shader overrides a thread started next draws with.
  pub shader_overrides: BTreeMap<String, String>,
  /// The thread started last, which may still be letting its GPU go after it stopped taking commands; the next thread
  /// joins it before it starts a GPU of its own.
  pub thread: Option<JoinHandle<()>>,
}
