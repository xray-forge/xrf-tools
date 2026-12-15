use crate::panel::devtools_combo::DevtoolsCombo;
use crate::panel::devtools_combo_empty::DevtoolsComboEmpty;
use crate::panel::devtools_combo_pick::DevtoolsComboPick;
use crate::panel::devtools_draft::DevtoolsDraft;
use crate::panel::devtools_drag::DevtoolsDrag;
use crate::panel::devtools_dragged::DevtoolsDragged;
use crate::panel::devtools_field::DevtoolsField;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::devtools_panel_kind::DevtoolsPanelKind;
use crate::panel::devtools_section::DevtoolsSection;
use crate::panel::table::devtools_table_view::DevtoolsTableView;
use crate::panel::weather::devtools_weather::DevtoolsWeather;
use crate::panel::weather::devtools_weather_request::DevtoolsWeatherRequest;

/// Weather and time panel: day, tick and weather state, then collapsible sections for cycle and effect, pause and
/// steps, time of day and time factor, and the current mix. Controls request what the console sets; unavailable ones
/// are disabled under their reason. It draws a game-filled `DevtoolsWeather` and holds only in-progress input: cut
/// choice, typed time and dragged factor.
#[derive(Debug, Default)]
pub struct DevtoolsWeatherPanel {
  weather: DevtoolsWeather,
  /// Whether a picked cycle switches at once instead of fading.
  is_cut: bool,
  /// Time typed into its field while focused in the last build.
  editing: Option<DevtoolsDraft>,
  /// Time factor while dragged or typed, shown instead of the game's.
  dragged: Option<DevtoolsDragged>,
}

impl DevtoolsWeatherPanel {
  /// Cycle and effect list width in points.
  const LIST_WIDTH: f32 = 240.0;

  /// List text with nothing picked; effects are stopped by a button, not picked.
  const NONE: &'static str = "none";

  /// Time field width in points: `hh:mm` plus room to type.
  const TIME_WIDTH: f32 = 64.0;

  /// Preset times of day: dawn, Call of Pripyat's starting morning, noon, dusk and midnight.
  const TIMES: [TimePreset; 5] = [
    TimePreset {
      label: "Dawn",
      time: "05:00",
    },
    TimePreset {
      label: "Morning",
      time: "09:00",
    },
    TimePreset {
      label: "Noon",
      time: "12:00",
    },
    TimePreset {
      label: "Dusk",
      time: "21:00",
    },
    TimePreset {
      label: "Midnight",
      time: "00:00",
    },
  ];

  /// Preset time factors: real time, Call of Pripyat's, and two faster ones for watching a day pass.
  const FACTORS: [f32; 4] = [1.0, 10.0, 100.0, 1000.0];

  /// Step sizes in ticks: one, a tenth of a second and a second at 100 ticks per second. The menu bar's Time menu
  /// offers the same.
  pub const STEPS: [u64; 3] = [1, 10, 100];

  /// Drag range of the time factor, as in OpenXRay's weather editor; other values need the console.
  const FACTOR_RANGE: std::ops::RangeInclusive<f32> = 1.0..=1000.0;

  /// Time field key.
  const TIME_KEY: &'static str = "time_of_day";

  /// Time factor drag value key.
  const FACTOR_KEY: &'static str = "time_factor";

  /// Returns the panel data for the game to fill and drain.
  pub fn get_weather_mut(&mut self) -> &mut DevtoolsWeather {
    &mut self.weather
  }

  /// Draws `reason` weakly when the following control is unavailable.
  fn show_reason(ui: &mut egui::Ui, reason: Option<&String>) {
    if let Some(reason) = reason {
      let weak: egui::Color32 = ui.visuals().weak_text_color();

      ui.label(egui::RichText::new(reason).color(weak));
    }
  }

  /// Draws `refusal`, why a value given was refused, in the error colour; nothing for none.
  fn show_refusal(ui: &mut egui::Ui, refusal: Option<&String>) {
    if let Some(refusal) = refusal {
      let error: egui::Color32 = ui.visuals().error_fg_color;

      ui.label(egui::RichText::new(refusal).color(error));
    }
  }

  /// Draws a list of `names` under `key` showing `picked` or "none", returning the clicked name.
  fn show_list(ui: &mut egui::Ui, key: &str, names: &[String], picked: Option<&String>) -> Option<String> {
    let list: DevtoolsCombo<'_> = DevtoolsCombo {
      key,
      names,
      picked,
      empty: DevtoolsComboEmpty::Shown(Self::NONE),
      width: Self::LIST_WIDTH,
    };

    match list.show(ui) {
      Some(DevtoolsComboPick::Name(name)) => Some(name),
      Some(DevtoolsComboPick::Empty) | None => None,
    }
  }

  /// Draws the cycle picker with the cut toggle, the effect picker with a stop button, and why the last asked was
  /// refused.
  fn show_weather(&mut self, ui: &mut egui::Ui, asked: &mut Vec<DevtoolsWeatherRequest>) {
    let weather: &DevtoolsWeather = &self.weather;

    Self::show_reason(ui, weather.weather_unavailable.as_ref());
    ui.add_enabled_ui(weather.weather_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("cycle ");

        if let Some(name) = Self::show_list(ui, "devtools_weather_cycle", &weather.cycles, weather.cycle.as_ref()) {
          asked.push(DevtoolsWeatherRequest::Cycle {
            name,
            is_cut: self.is_cut,
          });
        }

        ui.checkbox(&mut self.is_cut, "cut");
      });
      ui.horizontal(|ui| {
        ui.label("effect");

        if let Some(name) = Self::show_list(ui, "devtools_weather_effect", &weather.effects, weather.effect.as_ref()) {
          asked.push(DevtoolsWeatherRequest::Effect(Some(name)));
        }

        if ui
          .add_enabled(weather.effect.is_some(), egui::Button::new("Stop"))
          .clicked()
        {
          asked.push(DevtoolsWeatherRequest::Effect(None));
        }
      });
      Self::show_refusal(ui, weather.weather_refusal.as_ref());
    });
  }

  /// Draws the forward-only time field and buttons for presets and the next keyframe.
  fn show_time(&mut self, ui: &mut egui::Ui, editing: Option<&DevtoolsDraft>, asked: &mut Vec<DevtoolsWeatherRequest>) {
    let weather: &DevtoolsWeather = &self.weather;

    Self::show_reason(ui, weather.time_unavailable.as_ref());
    ui.add_enabled_ui(weather.time_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("time of day");

        let field: DevtoolsField<'_> = DevtoolsField {
          key: Self::TIME_KEY,
          value: &weather.time_of_day,
          width: Self::TIME_WIDTH,
        };

        if let Some(time) = field.show(ui, editing, &mut self.editing) {
          asked.push(DevtoolsWeatherRequest::TimeOfDay(time));
        }

        let weak: egui::Color32 = ui.visuals().weak_text_color();

        ui.label(egui::RichText::new("forward only").color(weak));
      });
      Self::show_refusal(ui, weather.time_refusal.as_ref());
      ui.horizontal_wrapped(|ui| {
        for TimePreset { label, time } in Self::TIMES {
          if ui.button(format!("{label} {time}")).clicked() {
            asked.push(DevtoolsWeatherRequest::TimeOfDay(String::from(time)));
          }
        }

        if let Some(next) = &weather.next_keyframe
          && ui.button(format!("Next keyframe {next}")).clicked()
        {
          asked.push(DevtoolsWeatherRequest::TimeOfDay(next.clone()));
        }
      });
    });
  }

  /// Draws the time factor drag value, sent on release or Enter, with preset buttons; available when time of day is.
  fn show_factor(
    &mut self,
    ui: &mut egui::Ui,
    dragged: Option<&DevtoolsDragged>,
    asked: &mut Vec<DevtoolsWeatherRequest>,
  ) {
    let weather: &DevtoolsWeather = &self.weather;

    ui.add_enabled_ui(weather.time_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("time factor");

        let drag: DevtoolsDrag<'_> = DevtoolsDrag {
          key: Self::FACTOR_KEY,
          value: weather.time_factor.unwrap_or(1.0),
          range: Self::FACTOR_RANGE,
          speed: 1.0,
        };

        if let Some(factor) = drag.show(ui, dragged, &mut self.dragged) {
          asked.push(DevtoolsWeatherRequest::TimeFactor(factor));
        }

        for preset in Self::FACTORS {
          if ui.button(format!("x{preset}")).clicked() {
            asked.push(DevtoolsWeatherRequest::TimeFactor(preset));
          }
        }

        if let Some(current) = weather.time_factor {
          let weak: egui::Color32 = ui.visuals().weak_text_color();

          ui.label(egui::RichText::new(format!("now x{current}")).color(weak));
        }
      });
    });
  }

  /// Draws Pause or Resume and the step buttons, which pause at their end; usable during replays, since neither changes
  /// state.
  fn show_pace(&self, ui: &mut egui::Ui, asked: &mut Vec<DevtoolsWeatherRequest>) {
    let weather: &DevtoolsWeather = &self.weather;

    Self::show_reason(ui, weather.pace_unavailable.as_ref());
    ui.add_enabled_ui(weather.pace_unavailable.is_none(), |ui| {
      ui.horizontal_wrapped(|ui| {
        if ui.button(if weather.is_paused { "Resume" } else { "Pause" }).clicked() {
          asked.push(DevtoolsWeatherRequest::Pause(!weather.is_paused));
        }

        for ticks in Self::STEPS {
          if ui.button(format!("Step {ticks}")).clicked() {
            asked.push(DevtoolsWeatherRequest::Step(ticks));
          }
        }
      });
      Self::show_refusal(ui, weather.pace_refusal.as_ref());
    });
  }
}

impl DevtoolsPanel for DevtoolsWeatherPanel {
  fn get_kind(&self) -> DevtoolsPanelKind {
    DevtoolsPanelKind::Weather
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    // Kept only by the field or drag value held in this build, as the graphics panel's settings keep theirs.
    let editing: Option<DevtoolsDraft> = self.editing.take();
    let dragged: Option<DevtoolsDragged> = self.dragged.take();
    let mut asked: Vec<DevtoolsWeatherRequest> = Vec::new();

    DevtoolsSection::show(ui, "Now", true, |ui| {
      for line in &self.weather.now {
        ui.add(egui::Label::new(line.as_str()).extend());
      }
    });
    DevtoolsSection::show(ui, "Weather", true, |ui| self.show_weather(ui, &mut asked));
    DevtoolsSection::show(ui, "Time", true, |ui| {
      self.show_pace(ui, &mut asked);
      self.show_time(ui, editing.as_ref(), &mut asked);
      self.show_factor(ui, dragged.as_ref(), &mut asked);
    });
    DevtoolsSection::show(ui, "Mix", false, |ui| {
      DevtoolsTableView::show(ui, &self.weather.mix, "No weather reported yet");
    });

    for ask in asked {
      self.weather.ask(ask);
    }
  }
}

/// A time of day a button sets.
struct TimePreset {
  label: &'static str,
  time: &'static str,
}
