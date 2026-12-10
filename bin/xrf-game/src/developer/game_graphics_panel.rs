use std::sync::PoisonError;
use std::time::{Duration, Instant};

use xrf_game_console::Pending;
use xrf_game_developer::{
  DeveloperFrameStrip, DeveloperGraphics, DeveloperGraphicsPanel, DeveloperGraphicsRequest, DeveloperPanel,
  DeveloperProcessMemory, DeveloperSetting, DeveloperTable,
};
use xrf_game_settings::{GameSettingEntry, GameSettings, GameSettingsGroup, GameSettingsStore};
use xrf_renderer_contract::RenderMemoryReport;

use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_context::GamePanelContext;
use crate::developer::game_panel_source::GamePanelSource;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::timing::game_tick_times::GameTickTimes;

/// Game side of the graphics panel: fills it while open with frame times, the frame report, the device and process
/// memory, the renderer's GPU memory walked by section while its section shows, tick and main thread times, and
/// editable settings drawn as the renderer describes each. Its asks become console lines, so settings are bounded and
/// refused as the console does.
#[derive(Debug, Default)]
pub(crate) struct GameGraphicsPanel {
  view: DeveloperGraphicsPanel,
  /// Settings last handed over, so the list rebuilds only on change.
  shown: Option<GameSettings>,
  /// The renderer's answer to the last memory ask, while it is awaited.
  memory: Option<Pending<Option<RenderMemoryReport>>>,
  /// When memory was last asked for, so the walk runs once a `MEMORY_EVERY` while its section shows.
  memory_asked: Option<Instant>,
}

impl GameGraphicsPanel {
  /// Strip span, matching the `frame_times` default.
  const STRIP_SPAN: Duration = Duration::from_secs(5);

  /// How often memory is asked for while its section shows: each walk costs the frame it runs in a third of a
  /// millisecond, so it runs at the frame report's own pace.
  const MEMORY_EVERY: Duration = Duration::from_millis(500);

  /// Answer when the renderer stopped before it walked its memory.
  const MEMORY_LOST: &'static str = "the renderer stopped before it read its memory";

  /// Settings groups shown: frame, view, upscaling and how the world plays, whose grass bends with the view's.
  const GROUPS: [GameSettingsGroup; 4] = [
    GameSettingsGroup::Render,
    GameSettingsGroup::View,
    GameSettingsGroup::Upscaling,
    GameSettingsGroup::World,
  ];

  /// Setting of the panel's GPU pass timing switch.
  const GPU_TIMED_PATH: &'static str = "render.is_gpu_timed";

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperGraphicsPanel {
    &mut self.view
  }

  /// Creates the strip from `times`, oldest first, with median, p99 and the `frame_times` line.
  fn create_strip(times: Vec<f32>) -> DeveloperFrameStrip {
    GameFrameTimesSummary::of(times.clone()).map_or_else(DeveloperFrameStrip::default, |summary| DeveloperFrameStrip {
      times,
      median: summary.median,
      p99: summary.p99,
      summary: summary.describe(),
    })
  }

  /// Hands the panel the renderer's answer to the memory ask once it comes, and asks again while the memory section
  /// shows, once a `MEMORY_EVERY` and never while an ask is awaited; a closed section asks nothing.
  fn follow_memory(&mut self, context: &GamePanelContext<'_>) {
    let graphics: &mut DeveloperGraphics = self.view.get_graphics_mut();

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

  /// Lists `store` settings in the panel groups, by path, each with what the renderer says it takes.
  fn list_settings(store: &GameSettingsStore) -> Vec<DeveloperSetting> {
    store
      .get_entries()
      .into_iter()
      .filter(|entry| GameSettingsGroup::of_path(&entry.path).is_some_and(|group| Self::GROUPS.contains(&group)))
      .map(|GameSettingEntry { path, value }| DeveloperSetting {
        field: GameSettingsGroup::describe_setting(&path),
        path,
        value,
      })
      .collect()
  }
}

impl GamePanelSource for GameGraphicsPanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel: frame times copied under lock and sorted after, the latest report and memory, tick and main
  /// thread times, and settings relisted only when changed.
  fn fill(&mut self, context: &GamePanelContext<'_>) {
    let store: &GameSettingsStore = context.settings;
    let times: Vec<f32> = context
      .frame_times
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .read(Self::STRIP_SPAN);
    let graphics: &mut DeveloperGraphics = self.view.get_graphics_mut();

    graphics.set_strip(Self::create_strip(times));
    graphics.set_report(context.frame_report.clone());
    graphics.set_device(context.device.clone());
    graphics.set_process_memory(
      context
        .process_memory
        .map(DeveloperProcessMemory::from)
        .unwrap_or_default(),
    );
    graphics.set_ticks(context.game_loop.map_or_else(DeveloperTable::default, |game_loop| {
      GameTickTimes::read(game_loop).create_table()
    }));
    graphics.set_main(context.main_times.create_table());

    if self.shown.as_ref() != Some(store.get()) {
      graphics.set_settings(Self::list_settings(store));
      graphics.set_gpu_timed(store.get().render.is_gpu_timed);
      self.shown = Some(store.get().clone());
    }

    self.follow_memory(context);
  }

  /// Takes settings asks as console lines.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self
      .view
      .get_graphics_mut()
      .take_asked()
      .into_iter()
      .map(|ask| match ask {
        DeveloperGraphicsRequest::Setting { path, value } => format!("{path} {value}"),
        DeveloperGraphicsRequest::GpuTimed { is_timed } => format!("{} {is_timed}", Self::GPU_TIMED_PATH),
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
