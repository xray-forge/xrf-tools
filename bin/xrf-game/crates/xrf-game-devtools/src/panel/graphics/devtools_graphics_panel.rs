use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport, RenderMemoryReport};

use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::graphics::devtools_frame_strip_view::DevtoolsFrameStripView;
use crate::panel::graphics::devtools_graphics::DevtoolsGraphics;
use crate::panel::graphics::devtools_graphics_request::DevtoolsGraphicsRequest;
use crate::panel::graphics::devtools_graphics_tables::DevtoolsGraphicsTables;
use crate::panel::settings::devtools_setting_change::DevtoolsSettingChange;
use crate::panel::settings::devtools_setting_rows::DevtoolsSettingRows;
use crate::panel::table::devtools_table_view::DevtoolsTableView;
use crate::readout::devtools_process_memory::DevtoolsProcessMemory;

/// Graphics panel: collapsible sections for recent frame times and phases (open initially), loop tick and main thread
/// timings, GPU pass times behind a timing toggle, and render, view, upscaling and world settings as settings rows. It
/// draws a game-filled `DevtoolsGraphics` and holds only the setting being typed or dragged.
#[derive(Debug, Default)]
pub struct DevtoolsGraphicsPanel {
  graphics: DevtoolsGraphics,
  settings: DevtoolsSettingRows,
}

impl DevtoolsGraphicsPanel {
  /// Key of the settings rows.
  const SETTINGS_ID: &'static str = "devtools_graphics";

  /// Text shown before the first frame report.
  const NO_REPORT: &'static str = "No frame reported yet";

  /// Returns the panel data for the game to fill and drain.
  pub fn get_graphics_mut(&mut self) -> &mut DevtoolsGraphics {
    &mut self.graphics
  }

  /// Draws `report`'s tables with `add_tables`, or a weak placeholder without a report.
  fn show_report(
    ui: &mut egui::Ui,
    report: Option<&RenderFrameReport>,
    add_tables: impl FnOnce(&mut egui::Ui, DevtoolsGraphicsTables<'_>),
  ) {
    match report {
      Some(report) => add_tables(ui, DevtoolsGraphicsTables::of(report)),
      None => {
        let weak: egui::Color32 = ui.visuals().weak_text_color();

        ui.label(egui::RichText::new(Self::NO_REPORT).monospace().color(weak));
      }
    }
  }

  /// Draws the GPU pass timing toggle, then pass costs, most expensive first, while it is on.
  fn show_passes(&mut self, ui: &mut egui::Ui) {
    let mut is_timed: bool = self.graphics.is_gpu_timed();

    if ui.checkbox(&mut is_timed, "time each pass on the GPU").changed() {
      self.graphics.ask(DevtoolsGraphicsRequest::GpuTimed { is_timed });
    }

    let empty: &str = if self.graphics.is_gpu_timed() {
      "No timed frame reported yet"
    } else {
      "Pass timing is off"
    };

    Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
      DevtoolsTableView::show(ui, &tables.get_passes(), empty);
    });
  }

  /// Draws the settings as rows, `dragged` being the value the last build dragged, requesting each value set, typed.
  fn show_settings(&mut self, ui: &mut egui::Ui, dragged: Option<&DevtoolsDragged>) {
    let changes: Vec<DevtoolsSettingChange> =
      self
        .settings
        .show(ui, Self::SETTINGS_ID, self.graphics.get_settings(), dragged);

    for DevtoolsSettingChange { path, value } in changes {
      self.graphics.ask(DevtoolsGraphicsRequest::Setting { path, value });
    }
  }
}

impl DevtoolsPanel for DevtoolsGraphicsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Graphics
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    let dragged: Option<DevtoolsDragged> = self.settings.take_dragged();

    DevtoolsSection::show(ui, "Frame times", true, |ui| {
      DevtoolsFrameStripView::show(ui, self.graphics.get_strip());
    });
    DevtoolsSection::show(ui, "Phases", true, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_phases(), Self::NO_REPORT);
      });
    });
    DevtoolsSection::show(ui, "Loop ticks", false, |ui| {
      DevtoolsTableView::show(ui, self.graphics.get_ticks(), "No game loop runs yet");
    });
    DevtoolsSection::show(ui, "Main thread", false, |ui| {
      DevtoolsTableView::show(ui, self.graphics.get_main(), "No iteration timed yet");
    });
    DevtoolsSection::show(ui, "Encode groups", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_groups(), "No encode group reported");
      });
    });
    DevtoolsSection::show(ui, "Passes", false, |ui| self.show_passes(ui));
    DevtoolsSection::show(ui, "Sizes", false, |ui| {
      let device: Option<&RenderDeviceReport> = self.graphics.get_device();

      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_sizes(), Self::NO_REPORT);
        DevtoolsTableView::show(ui, &tables.with_device(device).get_features(), Self::NO_REPORT);
      });
    });
    DevtoolsSection::show(ui, "Counts", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_counts(), Self::NO_REPORT);
      });
    });
    DevtoolsSection::show(ui, "Memory", false, |ui| {
      self.graphics.note_memory_shown();

      let process: DevtoolsProcessMemory = self.graphics.get_process_memory();
      let memory: Option<&RenderMemoryReport> = self.graphics.get_memory();

      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        let tables: DevtoolsGraphicsTables<'_> = tables.with_memory(memory);

        DevtoolsTableView::show(ui, &tables.with_process(process).get_memory(), Self::NO_REPORT);
        DevtoolsTableView::show(ui, &tables.get_streaming_pools(), "No streaming pool sized yet");
        DevtoolsTableView::show(ui, &tables.get_memory_sections(), "No section read yet");
      });
    });
    DevtoolsSection::show(ui, "Render graph", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_graph(), "No graph reported yet");
      });
    });
    DevtoolsSection::show(ui, "Settings", false, |ui| {
      self.show_settings(ui, dragged.as_ref());
    });
  }
}
