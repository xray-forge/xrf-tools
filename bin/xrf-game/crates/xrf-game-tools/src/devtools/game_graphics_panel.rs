use std::sync::PoisonError;
use std::time::{Duration, Instant};

use xrf_game_console::Pending;
use xrf_game_devtools::{
  DevtoolsFrameStrip, DevtoolsGraphics, DevtoolsGraphicsPanel, DevtoolsGraphicsRequest, DevtoolsPanel,
  DevtoolsProcessMemory, DevtoolsTable,
};
use xrf_game_presentation::GameFrameTimesSummary;
use xrf_game_settings::{GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_renderer_contract::RenderMemoryReport;

use crate::devtools::game_gpu_choices::GameGpuChoices;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_settings::GamePanelSettings;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::timing::game_main_times_text::GameMainTimesText;
use crate::timing::game_tick_times::GameTickTimes;

/// Game side of the graphics panel: frame times, the frame report, device, memory, tick and main thread times, and
/// editable settings.
///
/// GPU memory is read by section only while its section shows. Changed settings become console lines, so the console
/// bounds and refuses them.
#[derive(Debug, Default)]
pub(crate) struct GameGraphicsPanel {
  view: DevtoolsGraphicsPanel,
  /// Settings last listed; the list is rebuilt only on change.
  shown: Option<GameSettings>,
  /// GPUs offered for `render.gpu`.
  gpus: GameGpuChoices,
  /// Pending answer to the last memory request.
  memory: Option<Pending<Option<RenderMemoryReport>>>,
  /// Time of the last memory request.
  memory_asked: Option<Instant>,
}

impl GameGraphicsPanel {
  /// Time span of the frame strip, the default of `timings frame`.
  const STRIP_SPAN: Duration = Duration::from_secs(5);

  /// Minimum gap between memory requests, the frame report's own period; each walk costs its frame 0.3 ms.
  const MEMORY_EVERY: Duration = Duration::from_millis(500);

  /// Failure when the renderer stopped before it read its memory.
  const MEMORY_LOST: &'static str = "the renderer stopped before it read its memory";

  /// Listed settings groups: frame, view, upscaling and world.
  const GROUPS: [GameSettingsGroup; 4] = [
    GameSettingsGroup::Render,
    GameSettingsGroup::View,
    GameSettingsGroup::Upscaling,
    GameSettingsGroup::World,
  ];

  /// Setting behind the panel's GPU pass timing switch.
  const GPU_TIMED_PATH: &'static str = "render.is_gpu_timed";

  pub(crate) fn get_view_mut(&mut self) -> &mut DevtoolsGraphicsPanel {
    &mut self.view
  }

  /// Creates the strip from `times`, oldest first, with their median, p99 and the `timings frame` line.
  fn create_strip(times: Vec<f32>) -> DevtoolsFrameStrip {
    GameFrameTimesSummary::of(times.clone()).map_or_else(DevtoolsFrameStrip::default, |summary| DevtoolsFrameStrip {
      times,
      median: summary.median,
      p99: summary.p99,
      summary: summary.describe(),
    })
  }

  /// Shows the renderer's answer to the last memory request and sends the next when due.
  ///
  /// Nothing is requested while the memory section is closed or a request is pending.
  fn follow_memory(&mut self, context: &GamePanelContext<'_>) {
    let graphics: &mut DevtoolsGraphics = self.view.get_graphics_mut();

    if let Some(answer) = self.memory.as_mut().and_then(|pending| pending.try_take(context.now)) {
      self.memory = None;

      match answer {
        Ok(memory) => graphics.set_memory(memory),
        Err(reason) => log::warn!("The graphics panel shows no GPU memory sections: {reason}"),
      }
    }

    let is_due: bool = self
      .memory_asked
      .is_none_or(|asked| context.now.duration_since(asked) >= Self::MEMORY_EVERY);

    if graphics.take_memory_shown() && is_due && self.memory.is_none() {
      self.memory = Some(Pending::new(
        context.memory_view.describe_memory(),
        |memory| memory,
        Self::MEMORY_LOST,
      ));
      self.memory_asked = Some(context.now);
    }
  }
}

impl GamePanelSource for GameGraphicsPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    self.get_view_mut()
  }

  /// Shows the latest frame times, report, memory and thread times, and relists settings when they changed or the GPUs
  /// were listed.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let store: &GameSettingsStore = context.settings;
    let times: Vec<f32> = context
      .frame_times
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .read(Self::STRIP_SPAN);
    let graphics: &mut DevtoolsGraphics = self.view.get_graphics_mut();

    graphics.set_strip(Self::create_strip(times));
    graphics.set_report(context.frame_report.clone());
    graphics.set_device(context.device.clone());
    graphics.set_process_memory(
      context
        .process_memory
        .map(DevtoolsProcessMemory::from)
        .unwrap_or_default(),
    );
    graphics.set_ticks(context.game_loop.map_or_else(DevtoolsTable::default, |game_loop| {
      GameTickTimes::read(game_loop).create_table()
    }));
    graphics.set_main(GameMainTimesText::create_table(context.main_times));

    if self.gpus.follow(context.device.as_ref(), context.now) || self.shown.as_ref() != Some(store.get()) {
      graphics.set_settings(GamePanelSettings::list(store, &Self::GROUPS, |list| {
        self.gpus.list(list)
      }));
      graphics.set_gpu_timed(store.get().render.is_gpu_timed);
      self.shown = Some(store.get().clone());
    }

    self.follow_memory(context);
  }

  /// Takes changed settings as console lines.
  fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    self
      .view
      .get_graphics_mut()
      .take_asked()
      .into_iter()
      .filter_map(|request| match request {
        DevtoolsGraphicsRequest::Setting { path, value } => GamePanelSettings::create_line(&path, value.as_ref()),
        DevtoolsGraphicsRequest::GpuTimed { is_timed } => Some(format!("{} {is_timed}", Self::GPU_TIMED_PATH)),
      })
      .map(GamePanelRequest::Console)
      .collect()
  }
}
