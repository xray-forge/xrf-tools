use xrf_renderer_contract::{RenderDeviceReport, RenderFrameReport, RenderMemoryReport};
use xrf_setting_schema::SettingField;

use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_draft::DevtoolsDraft;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_field::DevtoolsField;
use crate::panel::devtools_monospace::DevtoolsMonospace;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::devtools_slider::DevtoolsSlider;
use crate::panel::graphics::devtools_frame_strip_view::DevtoolsFrameStripView;
use crate::panel::graphics::devtools_graphics::DevtoolsGraphics;
use crate::panel::graphics::devtools_graphics_request::DevtoolsGraphicsRequest;
use crate::panel::graphics::devtools_graphics_tables::DevtoolsGraphicsTables;
use crate::panel::graphics::devtools_setting::DevtoolsSetting;
use crate::panel::table::devtools_table_view::DevtoolsTableView;
use crate::readout::devtools_process_memory::DevtoolsProcessMemory;

/// Graphics panel: collapsible sections for recent frame times and phases (open initially), loop tick and main thread
/// timings, GPU pass times behind a timing toggle, and render, view, upscaling and world settings: a switch, a bounded
/// slider or a list where a schema describes the setting, else text applied on Enter. It draws a game-filled
/// `DevtoolsGraphics` and holds only the setting being typed or dragged.
#[derive(Debug, Default)]
pub struct DevtoolsGraphicsPanel {
  graphics: DevtoolsGraphics,
  /// Draft of the field focused in the last build, by setting path; cleared once no drawn field has focus, including a
  /// closed section or removed setting.
  editing: Option<DevtoolsDraft>,
  /// Value of the slider held in the last build, by setting path, so it shows instead of the setting's value until
  /// released.
  dragged: Option<DevtoolsDragged>,
}

impl DevtoolsGraphicsPanel {
  /// Maximum settings list height in points; the rest scrolls.
  const SETTINGS_HEIGHT: f32 = 320.0;

  /// Extra field width in characters beyond the longest value, for typing longer ones.
  const VALUE_ROOM: usize = 4;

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

  /// Draws each setting as a row with its path and its value's control, keyed by path; set values are requested as
  /// console lines.
  fn show_settings(&mut self, ui: &mut egui::Ui, editing: Option<&DevtoolsDraft>, dragged: Option<&DevtoolsDragged>) {
    let mut asked: Vec<DevtoolsGraphicsRequest> = Vec::new();
    // Every field as wide as the longest value, so none is cut.
    let longest: usize = self
      .graphics
      .get_settings()
      .iter()
      .map(|setting| setting.value.chars().count())
      .max()
      .unwrap_or(0);
    let width: f32 = DevtoolsMonospace::measure(ui, longest + Self::VALUE_ROOM);

    egui::ScrollArea::vertical()
      .id_salt("devtools_graphics_settings")
      .max_height(Self::SETTINGS_HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new("devtools_graphics_setting_rows")
          .num_columns(2)
          .spacing(egui::vec2(16.0, 2.0))
          .show(ui, |ui| {
            for setting in self.graphics.get_settings() {
              ui.label(&setting.path);

              let held: (Option<&DevtoolsDraft>, Option<&DevtoolsDragged>) = (editing, dragged);

              if let Some(value) = Self::show_value(ui, setting, width, held, (&mut self.editing, &mut self.dragged)) {
                asked.push(DevtoolsGraphicsRequest::Setting {
                  path: setting.path.clone(),
                  value,
                });
              }

              ui.end_row();
            }
          });
      });

    for request in asked {
      self.graphics.ask(request);
    }
  }

  /// Draws `setting`'s value as what it takes: a switch for a flag, a slider for a number, a list for a choice, and a
  /// text field for the rest or a value its kind cannot read, such as an unset `none`. `last` holds the previous build's
  /// draft and slider value, `next` receives this build's. Returns the value set, as the console line writes it.
  fn show_value(
    ui: &mut egui::Ui,
    setting: &DevtoolsSetting,
    width: f32,
    last: (Option<&DevtoolsDraft>, Option<&DevtoolsDragged>),
    next: (&mut Option<DevtoolsDraft>, &mut Option<DevtoolsDragged>),
  ) -> Option<String> {
    match &setting.field {
      Some(SettingField::Flag) if let Ok(mut is_on) = setting.value.parse::<bool>() => ui
        .checkbox(&mut is_on, setting.value.as_str())
        .changed()
        .then(|| is_on.to_string()),
      Some(SettingField::Number(number)) if let Ok(value) = setting.value.parse::<f32>() => {
        let slider: DevtoolsSlider<'_> = DevtoolsSlider {
          key: &setting.path,
          value,
          range: number.min..=number.max,
          is_integer: number.is_integer,
          width,
        };

        slider.show(ui, last.1, next.1).map(|value| {
          if number.is_integer {
            format!("{value:.0}")
          } else {
            value.to_string()
          }
        })
      }
      Some(SettingField::Choice { values }) => {
        let list: DevtoolsCombo<'_> = DevtoolsCombo {
          key: &setting.path,
          names: values,
          picked: values.iter().find(|value| **value == setting.value),
          empty: DevtoolsComboEmpty::Shown(&setting.value),
          width,
        };

        match list.show(ui) {
          Some(DevtoolsComboPick::Name(value)) if value != setting.value => Some(value),
          _ => None,
        }
      }
      _ => {
        let field: DevtoolsField<'_> = DevtoolsField {
          key: &setting.path,
          value: &setting.value,
          width,
        };

        field.show(ui, last.0, next.0)
      }
    }
  }
}

impl DevtoolsPanel for DevtoolsGraphicsPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Graphics
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    // Kept only by a field drawn with the keyboard in this build, so a draft never outlives its field: shut away or gone,
    // it is drawn again from the store's value.
    let editing: Option<DevtoolsDraft> = self.editing.take();
    let dragged: Option<DevtoolsDragged> = self.dragged.take();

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
        DevtoolsTableView::show(ui, &tables.get_memory_sections(), "No section read yet");
      });
    });
    DevtoolsSection::show(ui, "Render graph", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DevtoolsTableView::show(ui, &tables.get_graph(), "No graph reported yet");
      });
    });
    DevtoolsSection::show(ui, "Settings", false, |ui| {
      self.show_settings(ui, editing.as_ref(), dragged.as_ref());
    });
  }
}
