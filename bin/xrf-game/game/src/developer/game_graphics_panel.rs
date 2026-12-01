use std::sync::PoisonError;
use std::time::Duration;

use xrf_game_developer::{
  DeveloperFrameStrip, DeveloperGraphics, DeveloperGraphicsAsk, DeveloperGraphicsPanel, DeveloperPanel,
  DeveloperProcessMemory, DeveloperSetting, DeveloperTable,
};
use xrf_game_settings::{GameSettingEntry, GameSettings, GameSettingsGroup, GameSettingsStore};

use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_source::GamePanelSource;
use crate::render::game_frame_times_summary::GameFrameTimesSummary;
use crate::timing::game_tick_times::GameTickTimes;

/// The game's side of the graphics panel: what it fills the panel with while it is open (the view's recent frame times
/// as its strip, the latest frame report with the process's memory, the loop's tick times, the main thread's times, and
/// the settings the panel edits as the store holds them), and the console lines its asks become, so a setting changed in the panel is set as
/// the console sets it, held to the same bounds and refused the same way, the answer shown in the drawer.
#[derive(Debug, Default)]
pub(crate) struct GameGraphicsPanel {
  view: DeveloperGraphicsPanel,
  /// The settings the panel was last handed, so their list is made again only once they change.
  shown: Option<GameSettings>,
}

impl GameGraphicsPanel {
  /// How far back the strip reaches, as `frame_times` does unless given another span.
  const STRIP_SPAN: Duration = Duration::from_secs(5);

  /// The groups of settings the panel shows: what the frames and the view draw with, and how the view is upscaled.
  const GROUPS: [GameSettingsGroup; 3] = [
    GameSettingsGroup::Render,
    GameSettingsGroup::View,
    GameSettingsGroup::Upscaling,
  ];

  /// The setting the panel's switch sets: whether each pass is timed on the GPU.
  const GPU_TIMED_PATH: &'static str = "render.is_gpu_timed";

  pub(crate) fn get_view_mut(&mut self) -> &mut DeveloperGraphicsPanel {
    &mut self.view
  }

  /// The strip `times` make, oldest first, with their median, p99 and the `frame_times` line; empty for none.
  fn create_strip(times: Vec<f32>) -> DeveloperFrameStrip {
    GameFrameTimesSummary::of(times.clone()).map_or_else(DeveloperFrameStrip::default, |summary| DeveloperFrameStrip {
      times,
      median: summary.median,
      p99: summary.p99,
      summary: summary.describe(),
    })
  }

  /// The settings of `store` in the panel's groups, in path order.
  fn list_settings(store: &GameSettingsStore) -> Vec<DeveloperSetting> {
    store
      .get_entries()
      .into_iter()
      .filter(|entry| GameSettingsGroup::of_path(&entry.path).is_some_and(|group| Self::GROUPS.contains(&group)))
      .map(|GameSettingEntry { path, value }| DeveloperSetting { path, value })
      .collect()
  }
}

impl GamePanelSource for GameGraphicsPanel {
  fn lend_view(&mut self) -> &mut dyn DeveloperPanel {
    self.get_view_mut()
  }

  /// Fills the panel: the strip from the lent frame times, copied under their lock and sorted after; the latest frame
  /// report and the process's memory as last read; the lent loop's tick times as it last published them; the main
  /// thread's times as last recorded; and the settings of the lent store, listed again only where they changed since
  /// the last fill.
  fn fill(&mut self, lent: &GamePanelLent<'_>) {
    let store: &GameSettingsStore = lent.settings;
    let times: Vec<f32> = lent
      .frame_times
      .lock()
      .unwrap_or_else(PoisonError::into_inner)
      .read(Self::STRIP_SPAN);
    let graphics: &mut DeveloperGraphics = self.view.get_graphics_mut();

    graphics.set_strip(Self::create_strip(times));
    graphics.set_report(lent.frame_report.clone());
    graphics.set_process_memory(
      lent
        .process_memory
        .map(DeveloperProcessMemory::from)
        .unwrap_or_default(),
    );
    graphics.set_ticks(lent.game_loop.map_or_else(DeveloperTable::default, |game_loop| {
      GameTickTimes::read(game_loop).create_table()
    }));
    graphics.set_main(lent.main_times.create_table());

    if self.shown.as_ref() != Some(store.get()) {
      graphics.set_settings(Self::list_settings(store));
      graphics.set_gpu_timed(store.get().render.is_gpu_timed);
      self.shown = Some(store.get().clone());
    }
  }

  /// What the panel asked of the settings since the last take, each as the console line that sets it.
  fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self
      .view
      .get_graphics_mut()
      .take_asked()
      .into_iter()
      .map(|ask| match ask {
        DeveloperGraphicsAsk::Setting(DeveloperSetting { path, value }) => format!("{path} {value}"),
        DeveloperGraphicsAsk::GpuTimed { is_timed } => format!("{} {is_timed}", Self::GPU_TIMED_PATH),
      })
      .map(GamePanelAsk::Console)
      .collect()
  }
}
