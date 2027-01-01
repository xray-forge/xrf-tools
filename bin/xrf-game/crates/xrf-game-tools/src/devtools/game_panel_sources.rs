use xrf_collections::BTreeSet;
use xrf_game_devtools::{DevtoolsPanel, DevtoolsPanelKind};

use crate::devtools::game_about_panel::GameAboutPanel;
use crate::devtools::game_alife_panel::GameAlifePanel;
use crate::devtools::game_audio_panel::GameAudioPanel;
use crate::devtools::game_cache_panel::GameCachePanel;
use crate::devtools::game_creatures_panel::GameCreaturesPanel;
use crate::devtools::game_fall_list::GameFallList;
use crate::devtools::game_graphics_panel::GameGraphicsPanel;
use crate::devtools::game_inspector_panel::GameInspectorPanel;
use crate::devtools::game_items_panel::GameItemsPanel;
use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_outline::GamePanelOutline;
use crate::devtools::game_panel_request::GamePanelRequest;
use crate::devtools::game_panel_source::GamePanelSource;
use crate::devtools::game_path_list::GamePathList;
use crate::devtools::game_state_machines_panel::GameStateMachinesPanel;
use crate::devtools::game_weather_panel::GameWeatherPanel;

/// Sources of every developer panel, one per kind.
pub(crate) struct GamePanelSources {
  sources: Vec<Box<dyn GamePanelSource>>,
}

impl Default for GamePanelSources {
  /// Creates a source for each panel kind.
  fn default() -> Self {
    Self::of(vec![
      Box::new(GameAboutPanel::default()),
      Box::new(GameAlifePanel::default()),
      Box::new(GameAudioPanel::default()),
      Box::new(GameCachePanel::default()),
      Box::new(GameCreaturesPanel::<GameFallList>::default()),
      Box::new(GameGraphicsPanel::default()),
      Box::new(GameInspectorPanel::default()),
      Box::new(GameItemsPanel::default()),
      Box::new(GameCreaturesPanel::<GamePathList>::default()),
      Box::new(GameStateMachinesPanel::default()),
      Box::new(GameWeatherPanel::default()),
    ])
  }
}

impl GamePanelSources {
  pub(crate) fn of(sources: Vec<Box<dyn GamePanelSource>>) -> Self {
    Self { sources }
  }

  /// Fills the sources of panels in `open` from `context` and shuts the rest.
  pub(crate) fn fill(&mut self, open: &BTreeSet<DevtoolsPanelKind>, context: &GamePanelContext<'_>) {
    for source in &mut self.sources {
      if open.contains(&source.lend_view().get_kind()) {
        source.fill(context);
      } else {
        source.shut();
      }
    }
  }

  /// Returns the views of the panels in `open`.
  pub(crate) fn get_views_mut(&mut self, open: &BTreeSet<DevtoolsPanelKind>) -> Vec<&mut dyn DevtoolsPanel> {
    self
      .sources
      .iter_mut()
      .map(|source| source.lend_view())
      .filter(|view| open.contains(&view.get_kind()))
      .collect()
  }

  /// Takes every panel's requests in registration order.
  pub(crate) fn take_requests(&mut self) -> Vec<GamePanelRequest> {
    self
      .sources
      .iter_mut()
      .flat_map(|source| source.take_requests())
      .collect()
  }

  /// Returns the outline of the first registered panel that has one.
  pub(crate) fn find_outline(&self) -> Option<GamePanelOutline> {
    self.sources.iter().find_map(|source| source.get_outline())
  }
}
