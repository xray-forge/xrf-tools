use xrf_game_devtools::{DevtoolsAbout, DevtoolsAboutPanel, DevtoolsAboutSection, DevtoolsPanel, DevtoolsProperty};
use xrf_game_presentation::{GameRunReport, GameRunReportRow, GameRunReportSection};

use crate::devtools::game_panel_context::GamePanelContext;
use crate::devtools::game_panel_source::GamePanelSource;

/// Game side of the About panel: the report of the run's context, the one a crash report holds.
#[derive(Default)]
pub(crate) struct GameAboutPanel {
  view: DevtoolsAboutPanel,
}

impl GameAboutPanel {
  /// Creates the panel's contents from `report`.
  pub(crate) fn create_about(report: GameRunReport) -> DevtoolsAbout {
    DevtoolsAbout {
      text: report.to_string(),
      sections: report
        .sections
        .into_iter()
        .map(|GameRunReportSection { title, rows }| DevtoolsAboutSection {
          title: String::from(title),
          rows: rows
            .into_iter()
            .map(|GameRunReportRow { label, value }| DevtoolsProperty { label, value })
            .collect(),
        })
        .collect(),
    }
  }
}

impl GamePanelSource for GameAboutPanel {
  fn lend_view(&mut self) -> &mut dyn DevtoolsPanel {
    &mut self.view
  }

  fn fill(&mut self, context: &GamePanelContext<'_>) {
    *self.view.get_about_mut() = Self::create_about(context.run.create_report());
  }
}
