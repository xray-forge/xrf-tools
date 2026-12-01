use xrf_renderer::RenderFrameReport;

use crate::panel::developer_draft::DeveloperDraft;
use crate::panel::developer_field::DeveloperField;
use crate::panel::developer_monospace::DeveloperMonospace;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::graphics::developer_frame_strip_view::DeveloperFrameStripView;
use crate::panel::graphics::developer_graphics::DeveloperGraphics;
use crate::panel::graphics::developer_graphics_ask::DeveloperGraphicsAsk;
use crate::panel::graphics::developer_graphics_tables::DeveloperGraphicsTables;
use crate::panel::graphics::developer_setting::DeveloperSetting;
use crate::panel::table::developer_table_view::DeveloperTableView;
use crate::readout::developer_process_memory::DeveloperProcessMemory;

/// The graphics panel: what the frames cost and what draws them, in sections a header opens or shuts, the recent frame
/// times and the phases open at first; the game loop's tick times by span and the main thread's by part; the passes'
/// GPU time behind a switch that times them; and the render, view and upscaling settings, each edited as text and set
/// as the console sets it once Enter is pressed. It draws a `DeveloperGraphics` the game fills, and holds only the setting being typed into.
#[derive(Debug, Default)]
pub struct DeveloperGraphicsPanel {
  graphics: DeveloperGraphics,
  /// The text typed into the field that had the keyboard in the last build, by its setting's path; none once no field
  /// drawn had it, its section shut or its setting gone included.
  editing: Option<DeveloperDraft>,
}

impl DeveloperGraphicsPanel {
  /// The most of the settings' list shown at once, in points; the rest scrolls.
  const SETTINGS_HEIGHT: f32 = 320.0;

  /// How many characters wider than the longest value the settings' fields are, room to type a longer one.
  const VALUE_ROOM: usize = 4;

  /// What a section reading the frame report says before the first.
  const NO_REPORT: &'static str = "No frame reported yet";

  /// What the panel shows, for the game to fill and to take what it asked.
  pub fn get_graphics_mut(&mut self) -> &mut DeveloperGraphics {
    &mut self.graphics
  }

  /// The tables `report` makes, drawn by `add_tables`, or a weak line saying none came where there is no report.
  fn show_report(
    ui: &mut egui::Ui,
    report: Option<&RenderFrameReport>,
    add_tables: impl FnOnce(&mut egui::Ui, DeveloperGraphicsTables<'_>),
  ) {
    match report {
      Some(report) => add_tables(ui, DeveloperGraphicsTables::of(report)),
      None => {
        let weak: egui::Color32 = ui.visuals().weak_text_color();

        ui.label(egui::RichText::new(Self::NO_REPORT).monospace().color(weak));
      }
    }
  }

  /// The switch timing each pass on the GPU, then what each cost, the dearest first, while it is on.
  fn show_passes(&mut self, ui: &mut egui::Ui) {
    let mut is_timed: bool = self.graphics.is_gpu_timed();

    if ui.checkbox(&mut is_timed, "time each pass on the GPU").changed() {
      self.graphics.ask(DeveloperGraphicsAsk::GpuTimed { is_timed });
    }

    let empty: &str = if self.graphics.is_gpu_timed() {
      "No timed frame reported yet"
    } else {
      "Pass timing is off"
    };

    Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
      DeveloperTableView::show(ui, &tables.get_passes(), empty);
    });
  }

  /// Each setting a row, its path and its field (`DeveloperField`), keyed by its path: a value entered is asked as the
  /// console's line takes it.
  fn show_settings(&mut self, ui: &mut egui::Ui, editing: Option<&DeveloperDraft>) {
    let mut asked: Vec<DeveloperSetting> = Vec::new();
    // Every field as wide as the longest value, so none is cut.
    let longest: usize = self
      .graphics
      .get_settings()
      .iter()
      .map(|setting| setting.value.chars().count())
      .max()
      .unwrap_or(0);
    let width: f32 = DeveloperMonospace::measure(ui, longest + Self::VALUE_ROOM);

    egui::ScrollArea::vertical()
      .id_salt("developer_graphics_settings")
      .max_height(Self::SETTINGS_HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new("developer_graphics_setting_rows")
          .num_columns(2)
          .spacing(egui::vec2(16.0, 2.0))
          .show(ui, |ui| {
            for setting in self.graphics.get_settings() {
              ui.label(&setting.path);

              let field: DeveloperField<'_> = DeveloperField {
                key: &setting.path,
                value: &setting.value,
                width,
              };

              if let Some(value) = field.show(ui, editing, &mut self.editing) {
                asked.push(DeveloperSetting {
                  path: setting.path.clone(),
                  value,
                });
              }

              ui.end_row();
            }
          });
      });

    for setting in asked {
      self.graphics.ask(DeveloperGraphicsAsk::Setting(setting));
    }
  }
}

impl DeveloperPanel for DeveloperGraphicsPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Graphics
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    // Kept only by a field drawn with the keyboard in this build, so a draft never outlives its field: shut away or gone,
    // it is drawn again from the store's value.
    let editing: Option<DeveloperDraft> = self.editing.take();

    DeveloperSection::show(ui, "Frame times", true, |ui| {
      DeveloperFrameStripView::show(ui, self.graphics.get_strip());
    });
    DeveloperSection::show(ui, "Phases", true, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_phases(), Self::NO_REPORT);
      });
    });
    DeveloperSection::show(ui, "Loop ticks", false, |ui| {
      DeveloperTableView::show(ui, self.graphics.get_ticks(), "No game loop runs yet");
    });
    DeveloperSection::show(ui, "Main thread", false, |ui| {
      DeveloperTableView::show(ui, self.graphics.get_main(), "No iteration timed yet");
    });
    DeveloperSection::show(ui, "Encode groups", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_groups(), "No encode group reported");
      });
    });
    DeveloperSection::show(ui, "Passes", false, |ui| self.show_passes(ui));
    DeveloperSection::show(ui, "Sizes", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_sizes(), Self::NO_REPORT);
        DeveloperTableView::show(ui, &tables.get_features(), Self::NO_REPORT);
      });
    });
    DeveloperSection::show(ui, "Counts", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_counts(), Self::NO_REPORT);
      });
    });
    DeveloperSection::show(ui, "Memory", false, |ui| {
      let process: DeveloperProcessMemory = self.graphics.get_process_memory();

      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.with_process(process).get_memory(), Self::NO_REPORT);
        DeveloperTableView::show(ui, &tables.get_memory_sections(), "No section reported");
      });
    });
    DeveloperSection::show(ui, "Render graph", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_graph(), "No graph reported yet");
      });
    });
    DeveloperSection::show(ui, "Settings", false, |ui| self.show_settings(ui, editing.as_ref()));
  }
}
