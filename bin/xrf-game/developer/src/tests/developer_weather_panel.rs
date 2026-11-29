use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::weather::developer_weather::DeveloperWeather;
use crate::panel::weather::developer_weather_ask::DeveloperWeatherAsk;
use crate::panel::weather::developer_weather_panel::DeveloperWeatherPanel;

/// A screen tall enough to show every section open, as egui paints only what is in view.
const SCREEN: egui::Vec2 = egui::vec2(1600.0, 2000.0);

/// The weather a running game fills the panel with: two offered cycles, the second asked, an effect, the day at 09:12
/// at six game seconds a second, the next keyframe at 10:00.
fn create_weather() -> DeveloperWeather {
  let mut weather: DeveloperWeather = DeveloperWeather::default();

  weather.now = vec![String::from("Cycle w_rain1")];
  weather.cycles = vec![String::from("w_clear1"), String::from("w_rain1")];
  weather.cycle = Some(String::from("w_rain1"));
  weather.effects = vec![String::from("fx_rain")];
  weather.time_of_day = String::from("09:12");
  weather.time_factor = Some(6.0);
  weather.next_keyframe = Some(String::from("10:00"));
  weather
}

/// The panel drawn into its own egui context, frame by frame, as the layer draws it into a window.
struct Drawn {
  context: egui::Context,
  panel: DeveloperWeatherPanel,
  /// The texts the last frame painted and where.
  texts: Vec<(String, egui::Pos2)>,
}

impl Drawn {
  /// The panel showing `weather`, drawn once.
  fn new(weather: DeveloperWeather) -> Self {
    let mut panel: DeveloperWeatherPanel = DeveloperWeatherPanel::default();

    *panel.get_weather_mut() = weather;

    let context: egui::Context = egui::Context::default();

    context.all_styles_mut(|style| style.animation_time = 0.0);

    let mut drawn: Self = Self {
      context,
      panel,
      texts: Vec::new(),
    };

    drawn.run(Vec::new());
    drawn
  }

  /// Draws one frame given `events`, keeping the texts it painted.
  fn run(&mut self, events: Vec<egui::Event>) {
    let input: egui::RawInput = egui::RawInput {
      screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
      events,
      ..egui::RawInput::default()
    };
    let panel: &mut DeveloperWeatherPanel = &mut self.panel;
    let mut output: egui::FullOutput = self.context.run_ui(input, |ui| panel.show(ui));

    output.textures_delta.clear();
    self.texts = output
      .shapes
      .into_iter()
      .filter_map(|clipped| match clipped.shape {
        egui::Shape::Text(text) => Some((text.galley.text().to_owned(), text.pos)),
        _ => None,
      })
      .collect();
  }

  fn has_text(&self, text: &str) -> bool {
    self.texts.iter().any(|(painted, _)| painted == text)
  }

  /// Where the last frame painted `text`, a little into it.
  fn find(&self, text: &str) -> egui::Pos2 {
    self
      .texts
      .iter()
      .rev()
      .find(|(painted, _)| painted == text)
      .map(|(_, at)| *at + egui::vec2(4.0, 6.0))
      .unwrap_or_else(|| panic!("'{text}' is not painted: {:?}", self.texts))
  }

  /// Clicks the text `text` the last frame painted, pressed in one frame and let go in the next, then draws one more, as
  /// a list's popup shows the frame after the click that opens it.
  fn click(&mut self, text: &str) {
    let at: egui::Pos2 = self.find(text);
    let button = |pressed: bool| egui::Event::PointerButton {
      pos: at,
      button: egui::PointerButton::Primary,
      pressed,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![egui::Event::PointerMoved(at), button(true)]);
    self.run(vec![button(false)]);
    self.run(Vec::new());
  }

  /// Presses `key` and lets it go in one frame.
  fn press(&mut self, key: egui::Key) {
    let event = |pressed: bool| egui::Event::Key {
      key,
      physical_key: Some(key),
      pressed,
      repeat: false,
      modifiers: egui::Modifiers::NONE,
    };

    self.run(vec![event(true), event(false)]);
  }

  fn take_asked(&mut self) -> Vec<DeveloperWeatherAsk> {
    self.panel.get_weather_mut().take_asked()
  }
}

#[test]
fn shows_where_the_day_and_weather_stand_and_the_cycle_playing() {
  let drawn: Drawn = Drawn::new(create_weather());

  assert!(drawn.has_text("Cycle w_rain1"), "the now lines");
  assert!(drawn.has_text("w_rain1"), "the cycle playing in its list");
  assert!(drawn.has_text("now x6"), "the factor the day runs at");
  assert!(drawn.has_text("Next keyframe 10:00"));
  assert!(drawn.has_text("09:12"), "the time of day in its field");
}

#[test]
fn asks_the_cycle_picked_fading_or_cutting_over() {
  let mut drawn: Drawn = Drawn::new(create_weather());

  drawn.click("w_rain1");
  drawn.click("w_clear1");

  assert_eq!(
    drawn.take_asked(),
    [DeveloperWeatherAsk::Cycle {
      name: String::from("w_clear1"),
      is_cut: false
    }]
  );

  drawn.click("cut");
  drawn.click("w_rain1");
  drawn.click("w_clear1");

  assert_eq!(
    drawn.take_asked(),
    [DeveloperWeatherAsk::Cycle {
      name: String::from("w_clear1"),
      is_cut: true
    }]
  );
}

#[test]
fn asks_an_effect_picked_and_its_stop_only_while_one_plays() {
  let mut drawn: Drawn = Drawn::new(create_weather());

  drawn.click("Stop");

  assert!(drawn.take_asked().is_empty(), "nothing plays to stop");

  drawn.click("none");
  drawn.click("fx_rain");

  assert_eq!(
    drawn.take_asked(),
    [DeveloperWeatherAsk::Effect(Some(String::from("fx_rain")))]
  );

  drawn.panel.get_weather_mut().effect = Some(String::from("fx_rain"));
  drawn.run(Vec::new());
  drawn.click("Stop");

  assert_eq!(drawn.take_asked(), [DeveloperWeatherAsk::Effect(None)]);
}

#[test]
fn asks_a_time_by_preset_by_the_next_keyframe_and_by_its_field() {
  let mut drawn: Drawn = Drawn::new(create_weather());

  drawn.click("Dusk 21:00");
  drawn.click("Next keyframe 10:00");

  assert_eq!(
    drawn.take_asked(),
    [
      DeveloperWeatherAsk::TimeOfDay(String::from("21:00")),
      DeveloperWeatherAsk::TimeOfDay(String::from("10:00"))
    ]
  );

  drawn.click("09:12");
  drawn.press(egui::Key::End);

  for _ in 0..5 {
    drawn.press(egui::Key::Backspace);
  }

  drawn.run(vec![egui::Event::Text(String::from("22:30"))]);

  assert!(drawn.take_asked().is_empty(), "nothing is asked while typing");
  assert!(
    drawn.has_text("22:30"),
    "the draft kept while the field has the keyboard"
  );

  drawn.press(egui::Key::Enter);

  assert_eq!(
    drawn.take_asked(),
    [DeveloperWeatherAsk::TimeOfDay(String::from("22:30"))]
  );
}

#[test]
fn asks_a_factor_by_preset_and_by_a_drag_once_it_ends() {
  let mut drawn: Drawn = Drawn::new(create_weather());

  drawn.click("x100");

  assert_eq!(drawn.take_asked(), [DeveloperWeatherAsk::TimeFactor(100.0)]);

  let at: egui::Pos2 = drawn.find("6");
  let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  drawn.run(vec![egui::Event::PointerMoved(at), button(at, true)]);

  for step in 1..=4 {
    drawn.run(vec![egui::Event::PointerMoved(
      at + egui::vec2(10.0 * step as f32, 0.0),
    )]);
  }

  assert!(drawn.take_asked().is_empty(), "nothing is asked during the drag");

  drawn.run(vec![button(at + egui::vec2(40.0, 0.0), false)]);

  let asked: Vec<DeveloperWeatherAsk> = drawn.take_asked();

  assert_eq!(asked.len(), 1, "one ask once the drag ends: {asked:?}");
  assert!(
    matches!(asked[0], DeveloperWeatherAsk::TimeFactor(factor) if factor > 6.0),
    "{asked:?}"
  );
}

#[test]
fn draws_the_time_disabled_under_its_reason_while_it_cannot_be_set() {
  let mut weather: DeveloperWeather = create_weather();

  weather.time_unavailable = Some(String::from("A replay plays: the recording sets the time"));

  let mut drawn: Drawn = Drawn::new(weather);

  assert!(drawn.has_text("A replay plays: the recording sets the time"));

  drawn.click("Dusk 21:00");
  drawn.click("x100");
  drawn.click("w_rain1");
  drawn.click("w_clear1");

  assert_eq!(
    drawn.take_asked(),
    [DeveloperWeatherAsk::Cycle {
      name: String::from("w_clear1"),
      is_cut: false
    }],
    "the weather still picked, the time not"
  );
}

#[test]
fn asks_a_pause_its_resume_and_each_step() {
  let mut drawn: Drawn = Drawn::new(create_weather());

  drawn.click("Pause");
  drawn.click("Step 1");
  drawn.click("Step 10");
  drawn.click("Step 100");

  assert_eq!(
    drawn.take_asked(),
    [
      DeveloperWeatherAsk::Pause(true),
      DeveloperWeatherAsk::Step(1),
      DeveloperWeatherAsk::Step(10),
      DeveloperWeatherAsk::Step(100)
    ]
  );

  drawn.panel.get_weather_mut().is_paused = true;
  drawn.run(Vec::new());

  assert!(!drawn.has_text("Pause"), "the button lets the pause go while it holds");

  drawn.click("Resume");

  assert_eq!(drawn.take_asked(), [DeveloperWeatherAsk::Pause(false)]);
}

#[test]
fn draws_the_pace_disabled_under_its_reason_while_no_game_runs_and_live_while_a_replay_plays() {
  let reason: &str = "No game runs yet: the level is still opening";
  let mut weather: DeveloperWeather = create_weather();

  weather.pace_unavailable = Some(String::from(reason));

  let mut drawn: Drawn = Drawn::new(weather);

  drawn.click("Pause");
  drawn.click("Step 10");

  assert!(drawn.take_asked().is_empty());

  // A replay sets the time, not the pace: the time's reason leaves the pace usable.
  let mut weather: DeveloperWeather = create_weather();

  weather.time_unavailable = Some(String::from("A replay plays: the recording sets the time"));

  let mut drawn: Drawn = Drawn::new(weather);

  drawn.click("Step 10");

  assert_eq!(drawn.take_asked(), [DeveloperWeatherAsk::Step(10)]);
}

#[test]
fn draws_the_weather_disabled_under_its_reason_while_no_game_runs() {
  let reason: &str = "No game runs yet: the level is still opening";
  let mut weather: DeveloperWeather = create_weather();

  weather.weather_unavailable = Some(String::from(reason));
  weather.time_unavailable = Some(String::from(reason));
  weather.cycle = None;

  let mut drawn: Drawn = Drawn::new(weather);

  assert!(drawn.has_text(reason));

  drawn.click("none");

  assert!(!drawn.has_text("w_clear1"), "a disabled list does not open");
  assert!(drawn.take_asked().is_empty());
}
