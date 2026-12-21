use std::time::Duration;

use xrf_setting_schema::{SettingField, SettingKind, SettingNumber, SettingValue};

use crate::panel::audio::devtools_audio::DevtoolsAudio;
use crate::panel::audio::devtools_audio_panel::DevtoolsAudioPanel;
use crate::panel::audio::devtools_audio_request::DevtoolsAudioRequest;
use crate::panel::devtools_answer_age::DevtoolsAnswerAge;
use crate::panel::devtools_panel::DevtoolsPanel;
use crate::panel::settings::devtools_setting::DevtoolsSetting;
use crate::panel::settings::devtools_setting_reference::DevtoolsSettingReference;
use crate::panel::table::devtools_table::DevtoolsTable;
use crate::panel::table::devtools_table_column::DevtoolsTableColumn;

/// Returns the texts and rects one build of `panel` in `context` paints after `events`, on a screen tall enough for
/// every section.
fn paint(
  panel: &mut DevtoolsAudioPanel,
  context: &egui::Context,
  events: Vec<egui::Event>,
) -> Vec<(String, egui::Rect)> {
  let input: egui::RawInput = egui::RawInput {
    screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1600.0, 2000.0))),
    events,
    ..egui::RawInput::default()
  };
  let mut output: egui::FullOutput = context.run_ui(input, |ui| {
    // As the panels' windows set it.
    ui.style_mut().override_text_style = Some(egui::TextStyle::Monospace);
    panel.show(ui);
  });

  output.textures_delta.clear();
  output
    .shapes
    .into_iter()
    .filter_map(|clipped| match clipped.shape {
      egui::Shape::Text(text) => Some((
        text.galley.text().to_owned(),
        text.galley.rect.translate(text.pos.to_vec2()),
      )),
      _ => None,
    })
    .collect()
}

/// Returns the texts one build of `panel` paints.
fn paint_texts(panel: &mut DevtoolsAudioPanel, context: &egui::Context) -> Vec<String> {
  paint(panel, context, Vec::new())
    .into_iter()
    .map(|(text, _)| text)
    .collect()
}

/// Clicks painted `title` over two builds, using the last painted when several exist, such as a popup over its button.
fn click(panel: &mut DevtoolsAudioPanel, context: &egui::Context, title: &str) {
  let at: egui::Pos2 = paint(panel, context, Vec::new())
    .into_iter()
    .rev()
    .find(|(text, _)| text == title)
    .map(|(_, rect)| rect.center())
    .expect("the title is painted");
  let press = |pressed: bool| egui::Event::PointerButton {
    pos: at,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  paint(panel, context, vec![egui::Event::PointerMoved(at), press(true)]);
  paint(panel, context, vec![press(false)]);
}

/// Creates a panel showing `audio`.
fn create_panel(audio: DevtoolsAudio) -> DevtoolsAudioPanel {
  let mut panel: DevtoolsAudioPanel = DevtoolsAudioPanel::default();

  *panel.get_audio_mut() = audio;
  panel
}

/// Creates heard level sound: one voice, a track, a channel, the mixer and acoustics.
fn create_audio() -> DevtoolsAudio {
  let mut voices: DevtoolsTable = DevtoolsTable::new(vec![
    DevtoolsTableColumn::text("sound"),
    DevtoolsTableColumn::number("gain"),
  ]);
  let mut channels: DevtoolsTable = DevtoolsTable::new(vec![
    DevtoolsTableColumn::text("channel"),
    DevtoolsTableColumn::number("next s"),
  ]);

  voices.push(vec![String::from("ambient\\wind1"), String::from("0.50")]);
  channels.push(vec![String::from("shore_day"), String::from("3.0")]);

  let mut audio: DevtoolsAudio = DevtoolsAudio::default();

  audio.answer = Some(DevtoolsAnswerAge::Answered {
    age: Duration::from_millis(100),
  });
  audio.unheard = Some(String::from("The audio has not taken scene 1 yet"));
  audio.listener = vec![String::from("Heard from this view")];
  audio.voices = voices;
  audio.unlisted = Some(String::from("3 quieter voices not listed"));
  audio.music = vec![String::from("Track shore_1 at 0:12 of 3:00")];
  audio.channels = channels;
  audio.mixer = vec![String::from("Real voices 1 of 1024 targets")];
  audio.findings = vec![String::from("missing\\sound: not found")];
  audio.acoustics = vec![String::from("The acoustics run")];
  audio
}

/// Creates silent audio as without a game: settings and the absence reason only.
fn create_absent(settings: Vec<DevtoolsSetting>) -> DevtoolsAudio {
  let mut audio: DevtoolsAudio = DevtoolsAudio::default();

  audio.settings = settings;
  audio.absent = Some(String::from("No game runs yet: the level is still opening"));
  audio
}

fn has(painted: &[String], text: &str) -> bool {
  painted.iter().any(|painted| painted.contains(text))
}

#[test]
fn opens_with_the_listener_and_the_voices_the_rest_under_their_headers() {
  let painted: Vec<String> = paint_texts(&mut create_panel(create_audio()), &egui::Context::default());

  for text in [
    "Answered 0.1 s ago",
    "The audio has not taken scene 1 yet",
    "Heard from this view",
    "ambient\\wind1",
    "3 quieter voices not listed",
    "Music and ambient",
    "Mixer",
    "Acoustics",
  ] {
    assert!(has(&painted, text), "'{text}' in {painted:?}");
  }

  for text in [
    "Track shore_1",
    "shore_day",
    "Real voices",
    "missing\\sound",
    "The acoustics run",
  ] {
    assert!(!has(&painted, text), "'{text}' shut away in {painted:?}");
  }
}

#[test]
fn shows_a_shut_section_once_its_header_is_clicked() {
  let mut panel: DevtoolsAudioPanel = create_panel(create_audio());
  let context: egui::Context = egui::Context::default();

  click(&mut panel, &context, "Mixer");
  click(&mut panel, &context, "Music and ambient");

  // A header opens its body over several builds, as egui animates it.
  for _ in 0..30 {
    paint(&mut panel, &context, Vec::new());
  }

  let painted: Vec<String> = paint_texts(&mut panel, &context);

  for text in [
    "Real voices 1 of 1024 targets",
    "missing\\sound: not found",
    "Track shore_1 at 0:12 of 3:00",
    "shore_day",
  ] {
    assert!(has(&painted, text), "'{text}' in {painted:?}");
  }
}

#[test]
fn wraps_a_long_refusal_at_the_width_the_short_lines_and_tables_take() {
  let reason: String = "the file cannot be decoded ".repeat(12);
  let mut audio: DevtoolsAudio = create_audio();

  audio.findings = vec![format!("missing\\sound: {reason}")];

  let mut panel: DevtoolsAudioPanel = create_panel(audio);
  let context: egui::Context = egui::Context::default();

  click(&mut panel, &context, "Mixer");

  for _ in 0..30 {
    paint(&mut panel, &context, Vec::new());
  }

  let painted: Vec<(String, egui::Rect)> = paint(&mut panel, &context, Vec::new());
  let width = |start: &str| {
    painted
      .iter()
      .find(|(text, _)| text.starts_with(start))
      .map(|(_, rect)| rect.width())
      .expect("painted")
  };

  assert!(
    width("missing\\sound") <= width("Real voices") + 1.0,
    "wrapped within the widest short line: {painted:?}"
  );
  assert!(
    width("missing\\sound") > width("sound "),
    "as wide as that line, not narrower"
  );
}

/// Returns the audio setting at `path` holding `value`, a fraction between 0 and 1.
fn create_share(path: &str, value: f32) -> DevtoolsSetting {
  DevtoolsSetting {
    path: path.to_owned(),
    value: Some(SettingValue::Fraction(value)),
    reference: DevtoolsSettingReference {
      label: String::from("High preset"),
      value: Some(SettingValue::Fraction(value)),
    },
    choices: Vec::new(),
    field: SettingField::from(SettingKind::Number(SettingNumber {
      min: 0.0,
      max: 1.0,
      is_integer: false,
      recommended: None,
      wasted_above: None,
    })),
  }
}

#[test]
fn asks_a_setting_once_its_slider_is_released_drawing_each_by_its_path() {
  let mut panel: DevtoolsAudioPanel = create_panel(create_absent(vec![
    create_share("audio.volumes.master", 1.0),
    create_share("audio.background", 0.5),
  ]));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);

  let painted: Vec<(String, egui::Rect)> = paint(&mut panel, &context, Vec::new());

  assert!(
    painted.iter().any(|(text, _)| text == "audio.background"),
    "each setting under its path: {painted:?}"
  );

  // The slider's rail ends just before its value; dragged from there to far past its least end.
  let from: egui::Pos2 = painted
    .iter()
    .find(|(text, _)| text == "0.50")
    .map(|(_, rect)| rect.left_center() + egui::vec2(-12.0, 0.0))
    .unwrap_or_else(|| panic!("the background share's slider is drawn: {painted:?}"));
  let to: egui::Pos2 = egui::pos2(0.0, from.y);
  let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  paint(
    &mut panel,
    &context,
    vec![egui::Event::PointerMoved(from), button(from, true)],
  );
  paint(
    &mut panel,
    &context,
    vec![egui::Event::PointerMoved(from + egui::vec2(-20.0, 0.0))],
  );
  paint(&mut panel, &context, vec![egui::Event::PointerMoved(to)]);

  assert!(
    panel.get_audio_mut().take_asked().is_empty(),
    "nothing is asked during the drag"
  );

  paint(&mut panel, &context, vec![button(to, false)]);

  assert_eq!(
    panel.get_audio_mut().take_asked(),
    [DevtoolsAudioRequest::Setting {
      path: String::from("audio.background"),
      value: Some(SettingValue::Fraction(0.0)),
    }]
  );
}

/// Creates level sound with two tracks under schedule control, or none pickable for `unavailable`.
fn create_music(unavailable: Option<&str>) -> DevtoolsAudio {
  let mut audio: DevtoolsAudio = create_audio();

  audio.tracks = vec![String::from("shore_1"), String::from("shore_2")];
  audio.music_unavailable = unavailable.map(String::from);
  audio
}

#[test]
fn asks_a_track_picked_from_its_list_and_auto_for_the_schedule() {
  let mut panel: DevtoolsAudioPanel = create_panel(create_music(None));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);
  click(&mut panel, &context, "Music and ambient");
  click(&mut panel, &context, "auto");
  click(&mut panel, &context, "shore_2");

  assert_eq!(
    panel.get_audio_mut().take_asked(),
    [DevtoolsAudioRequest::Track(Some(String::from("shore_2")))]
  );

  panel.get_audio_mut().chosen = Some(String::from("shore_2"));
  click(&mut panel, &context, "shore_2");
  click(&mut panel, &context, "auto");

  assert_eq!(panel.get_audio_mut().take_asked(), [DevtoolsAudioRequest::Track(None)]);
}

#[test]
fn draws_the_track_list_disabled_under_the_reason_while_none_can_be_picked() {
  let mut panel: DevtoolsAudioPanel = create_panel(create_music(Some("No game runs yet: the level is still opening")));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);
  click(&mut panel, &context, "Music and ambient");
  click(&mut panel, &context, "auto");

  let painted: Vec<String> = paint_texts(&mut panel, &context);

  assert!(has(&painted, "No game runs yet"), "{painted:?}");
  assert!(!has(&painted, "shore_2"), "the list does not open: {painted:?}");
  assert!(panel.get_audio_mut().take_asked().is_empty());
}

#[test]
fn draws_why_a_track_picked_was_refused_under_the_list_left_live() {
  let mut audio: DevtoolsAudio = create_music(None);

  audio.music_refusal = Some(String::from("track is one word, not 'shore 3'"));

  let mut panel: DevtoolsAudioPanel = create_panel(audio);
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);
  click(&mut panel, &context, "Music and ambient");

  let painted: Vec<String> = paint_texts(&mut panel, &context);

  assert!(has(&painted, "track is one word, not 'shore 3'"), "{painted:?}");

  click(&mut panel, &context, "auto");
  click(&mut panel, &context, "shore_2");

  assert_eq!(
    panel.get_audio_mut().take_asked(),
    [DevtoolsAudioRequest::Track(Some(String::from("shore_2")))],
    "a refusal shown leaves the list live"
  );
}

#[test]
fn says_why_nothing_shows_and_no_section_while_no_level_is_heard() {
  let painted: Vec<String> = paint_texts(&mut create_panel(create_absent(Vec::new())), &egui::Context::default());

  assert!(has(&painted, "No game runs yet"));
  assert!(!has(&painted, "Listener"), "{painted:?}");
  assert!(!has(&painted, "Answered"), "no read made: {painted:?}");
}
