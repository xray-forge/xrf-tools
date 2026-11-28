use xrf_renderer::RenderFrameReport;

use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::graphics::developer_frame_strip_view::DeveloperFrameStripView;
use crate::panel::graphics::developer_graphics::DeveloperGraphics;
use crate::panel::graphics::developer_graphics_ask::DeveloperGraphicsAsk;
use crate::panel::graphics::developer_graphics_tables::DeveloperGraphicsTables;
use crate::panel::graphics::developer_setting::DeveloperSetting;
use crate::panel::table::developer_table_view::DeveloperTableView;

/// The graphics panel: what the frames cost and what draws them, in sections a header opens or shuts, the recent frame
/// times and the phases open at first; the passes' GPU time behind a switch that times them; and the render, view and
/// upscaling settings, each edited as text and set as the console sets it once Enter is pressed. It draws a
/// `DeveloperGraphics` the game fills, and holds only the setting being typed into.
#[derive(Debug, Default)]
pub struct DeveloperGraphicsPanel {
  graphics: DeveloperGraphics,
  /// The setting whose field had the keyboard in the last build and the text typed into it; none once no field drawn
  /// had it, its section shut or its setting gone included.
  editing: Option<DeveloperSetting>,
}

impl DeveloperGraphicsPanel {
  /// The most of the settings' list shown at once, in points; the rest scrolls.
  const SETTINGS_HEIGHT: f32 = 320.0;

  /// The width of a setting's field, in points.
  const VALUE_WIDTH: f32 = 160.0;

  /// The least width of the panel, in points: room for the settings' paths beside their fields from the first build,
  /// as a window that widens later grows past the screen's edge before it is held back inside it.
  const WIDTH: f32 = 620.0;

  /// What a section reading the frame report says before the first.
  const NO_REPORT: &'static str = "No frame reported yet";

  /// What the panel shows, for the game to fill and to take what it asked.
  pub fn get_graphics_mut(&mut self) -> &mut DeveloperGraphics {
    &mut self.graphics
  }

  /// A section under a header named `title` that opens or shuts it, open at first where `is_open` says so.
  fn show_section(ui: &mut egui::Ui, title: &str, is_open: bool, add_body: impl FnOnce(&mut egui::Ui)) {
    egui::CollapsingHeader::new(title)
      .default_open(is_open)
      .show(ui, add_body);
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

  /// Each setting a row, its path and a field holding its value, or the text `editing` kept for it; a field with the
  /// keyboard keeps its text until Enter sets it or the keyboard leaves it, which lets it go. A value is asked as
  /// typed but for its outer spaces, and an empty one not at all, as the console's line takes them.
  fn show_settings(&mut self, ui: &mut egui::Ui, editing: Option<&DeveloperSetting>) {
    let mut asked: Vec<DeveloperSetting> = Vec::new();

    egui::ScrollArea::vertical()
      .id_salt("developer_graphics_settings")
      .max_height(Self::SETTINGS_HEIGHT)
      .show(ui, |ui| {
        egui::Grid::new("developer_graphics_setting_rows")
          .num_columns(2)
          .spacing(egui::vec2(16.0, 2.0))
          .show(ui, |ui| {
            for setting in self.graphics.get_settings() {
              let mut text: String = editing
                .filter(|editing| editing.path == setting.path)
                .map_or_else(|| setting.value.clone(), |editing| editing.value.clone());

              ui.label(&setting.path);

              let field = ui.add(
                egui::TextEdit::singleline(&mut text)
                  .font(egui::TextStyle::Monospace)
                  .desired_width(Self::VALUE_WIDTH),
              );

              if field.lost_focus() {
                let value: &str = text.trim();

                if ui.input(|input| input.key_pressed(egui::Key::Enter)) && !value.is_empty() && value != setting.value
                {
                  asked.push(DeveloperSetting {
                    path: setting.path.clone(),
                    value: String::from(value),
                  });
                }
              } else if field.has_focus() {
                self.editing = Some(DeveloperSetting {
                  path: setting.path.clone(),
                  value: text,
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
    let editing: Option<DeveloperSetting> = self.editing.take();

    ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);
    ui.set_min_width(Self::WIDTH);

    Self::show_section(ui, "Frame times", true, |ui| {
      DeveloperFrameStripView::show(ui, self.graphics.get_strip());
    });
    Self::show_section(ui, "Phases", true, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_phases(), Self::NO_REPORT);
      });
    });
    Self::show_section(ui, "Encode groups", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_groups(), "No encode group reported");
      });
    });
    Self::show_section(ui, "Passes", false, |ui| self.show_passes(ui));
    Self::show_section(ui, "Sizes", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_sizes(), Self::NO_REPORT);
        DeveloperTableView::show(ui, &tables.get_features(), Self::NO_REPORT);
      });
    });
    Self::show_section(ui, "Counts", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_counts(), Self::NO_REPORT);
      });
    });
    Self::show_section(ui, "Memory", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_memory(), Self::NO_REPORT);
        DeveloperTableView::show(ui, &tables.get_memory_sections(), "No section reported");
      });
    });
    Self::show_section(ui, "Render graph", false, |ui| {
      Self::show_report(ui, self.graphics.get_report(), |ui, tables| {
        DeveloperTableView::show(ui, &tables.get_graph(), "No graph reported yet");
      });
    });
    Self::show_section(ui, "Settings", false, |ui| self.show_settings(ui, editing.as_ref()));
  }
}
