use std::collections::BTreeSet;

use xrf_game_developer::{DeveloperPanel, DeveloperPanelKind};

use crate::developer::game_alife_panel::GameAlifePanel;
use crate::developer::game_audio_panel::GameAudioPanel;
use crate::developer::game_graphics_panel::GameGraphicsPanel;
use crate::developer::game_inspector_panel::GameInspectorPanel;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_context::GamePanelContext;
use crate::developer::game_panel_outline::GamePanelOutline;
use crate::developer::game_panel_source::GamePanelSource;
use crate::developer::game_weather_panel::GameWeatherPanel;

/// Game side of every developer panel, one source per kind: fills open ones and lends their views, releases shut ones,
/// and collects asks.
pub(crate) struct GamePanelSources {
  sources: Vec<Box<dyn GamePanelSource>>,
}

impl Default for GamePanelSources {
  /// Creates a source for each console panel.
  fn default() -> Self {
    Self::of(vec![
      Box::new(GameGraphicsPanel::default()),
      Box::new(GameAlifePanel::default()),
      Box::new(GameWeatherPanel::default()),
      Box::new(GameInspectorPanel::default()),
      Box::new(GameAudioPanel::default()),
    ])
  }
}

impl GamePanelSources {
  pub(crate) fn of(sources: Vec<Box<dyn GamePanelSource>>) -> Self {
    Self { sources }
  }

  /// Fills sources whose panels are in `open` from `lent` and shuts the rest.
  pub(crate) fn fill(&mut self, open: &BTreeSet<DeveloperPanelKind>, context: &GamePanelContext<'_>) {
    for source in &mut self.sources {
      if open.contains(&source.lend_view().get_kind()) {
        source.fill(context);
      } else {
        source.shut();
      }
    }
  }

  /// Returns the views of panels in `open` for the build.
  pub(crate) fn get_views_mut(&mut self, open: &BTreeSet<DeveloperPanelKind>) -> Vec<&mut dyn DeveloperPanel> {
    self
      .sources
      .iter_mut()
      .map(|source| source.lend_view())
      .filter(|view| open.contains(&view.get_kind()))
      .collect()
  }

  /// Takes every panel's asks in registration order.
  pub(crate) fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self.sources.iter_mut().flat_map(|source| source.take_asks()).collect()
  }

  /// Returns the first registered open panel's outline, if any.
  pub(crate) fn find_outline(&self) -> Option<GamePanelOutline> {
    self.sources.iter().find_map(|source| source.get_outline())
  }
}
