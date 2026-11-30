use crate::panel::developer_combo::DeveloperCombo;
use crate::panel::developer_combo_empty::DeveloperComboEmpty;
use crate::panel::developer_combo_pick::DeveloperComboPick;
use crate::panel::developer_draft::DeveloperDraft;
use crate::panel::developer_drag::DeveloperDrag;
use crate::panel::developer_dragged::DeveloperDragged;
use crate::panel::developer_field::DeveloperField;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::developer_panel_kind::DeveloperPanelKind;
use crate::panel::developer_section::DeveloperSection;
use crate::panel::table::developer_table_view::DeveloperTableView;
use crate::panel::weather::developer_weather::DeveloperWeather;
use crate::panel::weather::developer_weather_ask::DeveloperWeatherAsk;

/// The weather and time panel: where the day, the game's ticks and the weather stand, then in sections a header opens
/// or shuts, the weather's cycle and effect to pick, the game's pause and steps, the time of day and the time factor
/// to set, and the mix the weather shows now.
/// Each control asks what the console sets; one that cannot be used now is drawn disabled under the reason why. It draws
/// a `DeveloperWeather` the game fills, and holds only what is being picked or typed: whether a cycle cuts over, the
/// time typed, the factor dragged.
#[derive(Debug, Default)]
pub struct DeveloperWeatherPanel {
  weather: DeveloperWeather,
  /// Whether a cycle picked takes over at once rather than fading.
  is_cut: bool,
  /// The time typed into its field while it had the keyboard in the last build.
  editing: Option<DeveloperDraft>,
  /// The time factor while it is dragged or typed, none otherwise, so it shows the game's between.
  dragged: Option<DeveloperDragged>,
}

impl DeveloperWeatherPanel {
  /// The width of the cycle's and the effect's lists, in points.
  const LIST_WIDTH: f32 = 240.0;

  /// What a list shows while nothing is picked; the effect's is stopped by its button, not picked.
  const NONE: &'static str = "none";

  /// The width of the time's field, in points: `hh:mm` and room to type.
  const TIME_WIDTH: f32 = 64.0;

  /// The times of day a button moves the game forward to: dawn, the morning Call of Pripyat starts in, noon, dusk and
  /// midnight.
  const TIMES: [(&'static str, &'static str); 5] = [
    ("Dawn", "05:00"),
    ("Morning", "09:00"),
    ("Noon", "12:00"),
    ("Dusk", "21:00"),
    ("Midnight", "00:00"),
  ];

  /// The time factors a button sets: real time, Call of Pripyat's own, and two faster to watch a day pass.
  const FACTORS: [f32; 4] = [1.0, 10.0, 100.0, 1000.0];

  /// The steps a button runs, in ticks: one, a tenth of a second and a second at the game's 100 ticks a second. The
  /// game's bar offers the same in its Time menu.
  pub const STEPS: [u64; 3] = [1, 10, 100];

  /// The time factors the drag reaches, as OpenXRay's weather editor drags them; another is the console's.
  const FACTOR_RANGE: std::ops::RangeInclusive<f32> = 1.0..=1000.0;

  /// What names the time's field among the panel's.
  const TIME_KEY: &'static str = "time_of_day";

  /// What names the time factor's drag value among the panel's.
  const FACTOR_KEY: &'static str = "time_factor";

  /// What the panel shows, for the game to fill and to take what it asked.
  pub fn get_weather_mut(&mut self) -> &mut DeveloperWeather {
    &mut self.weather
  }

  /// `reason`, weak, where a control below cannot be used now.
  fn show_reason(ui: &mut egui::Ui, reason: Option<&String>) {
    if let Some(reason) = reason {
      let weak: egui::Color32 = ui.visuals().weak_text_color();

      ui.label(egui::RichText::new(reason).color(weak));
    }
  }

  /// A list of `names` under `key`, `picked` shown as chosen and "none" while nothing is, answering the name clicked.
  fn show_list(ui: &mut egui::Ui, key: &str, names: &[String], picked: Option<&String>) -> Option<String> {
    let list: DeveloperCombo<'_> = DeveloperCombo {
      key,
      names,
      picked,
      empty: DeveloperComboEmpty::Shown(Self::NONE),
      width: Self::LIST_WIDTH,
    };

    match list.show(ui) {
      Some(DeveloperComboPick::Name(name)) => Some(name),
      Some(DeveloperComboPick::Empty) | None => None,
    }
  }

  /// The cycle the level offers to pick, the one asked shown, beside whether it cuts over; the effect to pick, beside a
  /// button that stops the one playing.
  fn show_weather(&mut self, ui: &mut egui::Ui, asked: &mut Vec<DeveloperWeatherAsk>) {
    let weather: &DeveloperWeather = &self.weather;

    Self::show_reason(ui, weather.weather_unavailable.as_ref());
    ui.add_enabled_ui(weather.weather_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("cycle ");

        if let Some(name) = Self::show_list(ui, "developer_weather_cycle", &weather.cycles, weather.cycle.as_ref()) {
          asked.push(DeveloperWeatherAsk::Cycle {
            name,
            is_cut: self.is_cut,
          });
        }

        ui.checkbox(&mut self.is_cut, "cut");
      });
      ui.horizontal(|ui| {
        ui.label("effect");

        if let Some(name) = Self::show_list(
          ui,
          "developer_weather_effect",
          &weather.effects,
          weather.effect.as_ref(),
        ) {
          asked.push(DeveloperWeatherAsk::Effect(Some(name)));
        }

        if ui
          .add_enabled(weather.effect.is_some(), egui::Button::new("Stop"))
          .clicked()
        {
          asked.push(DeveloperWeatherAsk::Effect(None));
        }
      });
    });
  }

  /// The time of day to type, forward only, and the buttons moving to a preset or to the next keyframe.
  fn show_time(&mut self, ui: &mut egui::Ui, editing: Option<&DeveloperDraft>, asked: &mut Vec<DeveloperWeatherAsk>) {
    let weather: &DeveloperWeather = &self.weather;

    Self::show_reason(ui, weather.time_unavailable.as_ref());
    ui.add_enabled_ui(weather.time_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("time of day");

        let field: DeveloperField<'_> = DeveloperField {
          key: Self::TIME_KEY,
          value: &weather.time_of_day,
          width: Self::TIME_WIDTH,
        };

        if let Some(time) = field.show(ui, editing, &mut self.editing) {
          asked.push(DeveloperWeatherAsk::TimeOfDay(time));
        }

        let weak: egui::Color32 = ui.visuals().weak_text_color();

        ui.label(egui::RichText::new("forward only").color(weak));
      });
      ui.horizontal_wrapped(|ui| {
        for (label, time) in Self::TIMES {
          if ui.button(format!("{label} {time}")).clicked() {
            asked.push(DeveloperWeatherAsk::TimeOfDay(String::from(time)));
          }
        }

        if let Some(next) = &weather.next_keyframe
          && ui.button(format!("Next keyframe {next}")).clicked()
        {
          asked.push(DeveloperWeatherAsk::TimeOfDay(next.clone()));
        }
      });
    });
  }

  /// The time factor to drag or type, sent once the drag ends or the typing is entered, and its preset buttons beside
  /// the factor the day runs at; usable as the time of day is.
  fn show_factor(
    &mut self,
    ui: &mut egui::Ui,
    dragged: Option<&DeveloperDragged>,
    asked: &mut Vec<DeveloperWeatherAsk>,
  ) {
    let weather: &DeveloperWeather = &self.weather;

    ui.add_enabled_ui(weather.time_unavailable.is_none(), |ui| {
      ui.horizontal(|ui| {
        ui.label("time factor");

        let drag: DeveloperDrag<'_> = DeveloperDrag {
          key: Self::FACTOR_KEY,
          value: weather.time_factor.unwrap_or(1.0),
          range: Self::FACTOR_RANGE,
          speed: 1.0,
        };

        if let Some(factor) = drag.show(ui, dragged, &mut self.dragged) {
          asked.push(DeveloperWeatherAsk::TimeFactor(factor));
        }

        for preset in Self::FACTORS {
          if ui.button(format!("x{preset}")).clicked() {
            asked.push(DeveloperWeatherAsk::TimeFactor(preset));
          }
        }

        if let Some(current) = weather.time_factor {
          let weak: egui::Color32 = ui.visuals().weak_text_color();

          ui.label(egui::RichText::new(format!("now x{current}")).color(weak));
        }
      });
    });
  }

  /// Pause, or Resume while the game is paused, beside the steps, each pausing the game where it ends; usable while a
  /// replay plays, as neither changes the game's state.
  fn show_pace(&self, ui: &mut egui::Ui, asked: &mut Vec<DeveloperWeatherAsk>) {
    let weather: &DeveloperWeather = &self.weather;

    Self::show_reason(ui, weather.pace_unavailable.as_ref());
    ui.add_enabled_ui(weather.pace_unavailable.is_none(), |ui| {
      ui.horizontal_wrapped(|ui| {
        if ui.button(if weather.is_paused { "Resume" } else { "Pause" }).clicked() {
          asked.push(DeveloperWeatherAsk::Pause(!weather.is_paused));
        }

        for ticks in Self::STEPS {
          if ui.button(format!("Step {ticks}")).clicked() {
            asked.push(DeveloperWeatherAsk::Step(ticks));
          }
        }
      });
    });
  }
}

impl DeveloperPanel for DeveloperWeatherPanel {
  fn get_kind(&self) -> DeveloperPanelKind {
    DeveloperPanelKind::Weather
  }

  fn show(&mut self, ui: &mut egui::Ui) {
    // Kept only by the field or drag value held in this build, as the graphics panel's settings keep theirs.
    let editing: Option<DeveloperDraft> = self.editing.take();
    let dragged: Option<DeveloperDragged> = self.dragged.take();
    let mut asked: Vec<DeveloperWeatherAsk> = Vec::new();

    DeveloperSection::show(ui, "Now", true, |ui| {
      for line in &self.weather.now {
        ui.add(egui::Label::new(line.as_str()).extend());
      }
    });
    DeveloperSection::show(ui, "Weather", true, |ui| self.show_weather(ui, &mut asked));
    DeveloperSection::show(ui, "Time", true, |ui| {
      self.show_pace(ui, &mut asked);
      self.show_time(ui, editing.as_ref(), &mut asked);
      self.show_factor(ui, dragged.as_ref(), &mut asked);
    });
    DeveloperSection::show(ui, "Mix", false, |ui| {
      DeveloperTableView::show(ui, &self.weather.mix, "No weather reported yet");
    });

    for ask in asked {
      self.weather.ask(ask);
    }
  }
}
