use std::collections::BTreeSet;

use xrf_game_developer::{DeveloperPanel, DeveloperPanelKind};

use crate::developer::game_alife_panel::GameAlifePanel;
use crate::developer::game_audio_panel::GameAudioPanel;
use crate::developer::game_graphics_panel::GameGraphicsPanel;
use crate::developer::game_inspector_panel::GameInspectorPanel;
use crate::developer::game_panel_ask::GamePanelAsk;
use crate::developer::game_panel_lent::GamePanelLent;
use crate::developer::game_panel_outline::GamePanelOutline;
use crate::developer::game_panel_source::GamePanelSource;
use crate::developer::game_weather_panel::GameWeatherPanel;

/// The game's side of every developer panel, a source for each kind: each open one filled and its view lent to the
/// build, each shut one let go of, and what any asked handed over, none named but where it is registered.
pub(crate) struct GamePanelSources {
  sources: Vec<Box<dyn GamePanelSource>>,
}

impl Default for GamePanelSources {
  /// A source for each panel the console opens.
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

  /// Fills each source whose panel is in `open` from `lent`, and shuts each other.
  pub(crate) fn fill(&mut self, open: &BTreeSet<DeveloperPanelKind>, lent: &GamePanelLent<'_>) {
    for source in &mut self.sources {
      if open.contains(&source.lend_view().get_kind()) {
        source.fill(lent);
      } else {
        source.shut();
      }
    }
  }

  /// The views of the panels in `open`, to lend the layer's build.
  pub(crate) fn get_views_mut(&mut self, open: &BTreeSet<DeveloperPanelKind>) -> Vec<&mut dyn DeveloperPanel> {
    self
      .sources
      .iter_mut()
      .map(|source| source.lend_view())
      .filter(|view| open.contains(&view.get_kind()))
      .collect()
  }

  /// What every panel asked of the game since the last take, in the order the sources are registered.
  pub(crate) fn take_asks(&mut self) -> Vec<GamePanelAsk> {
    self.sources.iter_mut().flat_map(|source| source.take_asks()).collect()
  }

  /// The object an open panel outlines in the view, the first registered that outlines one; none where none does.
  pub(crate) fn find_outline(&self) -> Option<GamePanelOutline> {
    self.sources.iter().find_map(|source| source.get_outline())
  }
}
