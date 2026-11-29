use std::time::Duration;

use crate::panel::audio::developer_audio::DeveloperAudio;
use crate::panel::audio::developer_audio_ask::DeveloperAudioAsk;
use crate::panel::audio::developer_audio_panel::DeveloperAudioPanel;
use crate::panel::audio::developer_volume::DeveloperVolume;
use crate::panel::developer_answer_age::DeveloperAnswerAge;
use crate::panel::developer_panel::DeveloperPanel;
use crate::panel::table::developer_table::DeveloperTable;
use crate::panel::table::developer_table_column::DeveloperTableColumn;

/// The texts one build of `panel` in `context` paints after `events`, with the rectangle each was painted in, over a
/// screen tall enough for every section.
fn paint(
  panel: &mut DeveloperAudioPanel,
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

/// The texts one build of `panel` in `context` paints.
fn paint_texts(panel: &mut DeveloperAudioPanel, context: &egui::Context) -> Vec<String> {
  paint(panel, context, Vec::new())
    .into_iter()
    .map(|(text, _)| text)
    .collect()
}

/// Clicks the text `title` a build of `panel` paints, the last painted where several are (a popup's over its button),
/// over the two builds a click takes.
fn click(panel: &mut DeveloperAudioPanel, context: &egui::Context, title: &str) {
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

/// A panel showing `audio`.
fn create_panel(audio: DeveloperAudio) -> DeveloperAudioPanel {
  let mut panel: DeveloperAudioPanel = DeveloperAudioPanel::default();

  *panel.get_audio_mut() = audio;
  panel
}

/// A level's sound as the game fills it: heard, one voice, a track, a channel, the mixer and the acoustics.
fn create_audio() -> DeveloperAudio {
  let mut voices: DeveloperTable = DeveloperTable::new(vec![
    DeveloperTableColumn::text("sound"),
    DeveloperTableColumn::number("gain"),
  ]);
  let mut channels: DeveloperTable = DeveloperTable::new(vec![
    DeveloperTableColumn::text("channel"),
    DeveloperTableColumn::number("next s"),
  ]);

  voices.push(vec![String::from("ambient\\wind1"), String::from("0.50")]);
  channels.push(vec![String::from("zaton_day"), String::from("3.0")]);

  let mut audio: DeveloperAudio = DeveloperAudio::default();

  audio.answer = Some(DeveloperAnswerAge::Answered {
    age: Duration::from_millis(100),
  });
  audio.unheard = Some(String::from("The audio has not taken scene 1 yet"));
  audio.listener = vec![String::from("Heard from this view")];
  audio.voices = voices;
  audio.unlisted = Some(String::from("3 quieter voices not listed"));
  audio.music = vec![String::from("Track zaton_1 at 0:12 of 3:00")];
  audio.channels = channels;
  audio.mixer = vec![String::from("Real voices 1 of 1024 targets")];
  audio.refused = vec![String::from("missing\\sound: not found")];
  audio.acoustics = vec![String::from("The acoustics run")];
  audio
}

/// Nothing heard, as with no game: only the volumes, and why nothing else shows.
fn create_absent(volumes: Vec<DeveloperVolume>) -> DeveloperAudio {
  let mut audio: DeveloperAudio = DeveloperAudio::default();

  audio.volumes = volumes;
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
    "Track zaton_1",
    "zaton_day",
    "Real voices",
    "missing\\sound",
    "The acoustics run",
  ] {
    assert!(!has(&painted, text), "'{text}' shut away in {painted:?}");
  }
}

#[test]
fn shows_a_shut_section_once_its_header_is_clicked() {
  let mut panel: DeveloperAudioPanel = create_panel(create_audio());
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
    "Track zaton_1 at 0:12 of 3:00",
    "zaton_day",
  ] {
    assert!(has(&painted, text), "'{text}' in {painted:?}");
  }
}

#[test]
fn wraps_a_long_refusal_at_the_width_the_short_lines_and_tables_take() {
  let reason: String = "the file cannot be decoded ".repeat(12);
  let mut audio: DeveloperAudio = create_audio();

  audio.refused = vec![format!("missing\\sound: {reason}")];

  let mut panel: DeveloperAudioPanel = create_panel(audio);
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

#[test]
fn asks_a_volume_once_its_drag_ends_and_shows_the_settings_value_after() {
  let mut panel: DeveloperAudioPanel = create_panel(create_absent(vec![
    DeveloperVolume {
      name: String::from("master"),
      value: 1.0,
    },
    DeveloperVolume {
      name: String::from("music"),
      value: 0.5,
    },
  ]));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);

  let painted: Vec<(String, egui::Rect)> = paint(&mut panel, &context, Vec::new());
  let at: egui::Pos2 = painted
    .iter()
    .find(|(text, _)| text.starts_with("0.5"))
    .map(|(_, rect)| rect.center())
    .unwrap_or_else(|| panic!("the music volume is drawn: {painted:?}"));
  let button = |pos: egui::Pos2, pressed: bool| egui::Event::PointerButton {
    pos,
    button: egui::PointerButton::Primary,
    pressed,
    modifiers: egui::Modifiers::NONE,
  };

  assert!(
    painted.iter().any(|(text, _)| text == "music "),
    "the names in one column: {painted:?}"
  );

  paint(
    &mut panel,
    &context,
    vec![egui::Event::PointerMoved(at), button(at, true)],
  );

  for step in 1..=4 {
    paint(
      &mut panel,
      &context,
      vec![egui::Event::PointerMoved(at + egui::vec2(10.0 * step as f32, 0.0))],
    );
  }

  assert!(
    panel.get_audio_mut().take_asked().is_empty(),
    "nothing is asked during the drag"
  );

  paint(&mut panel, &context, vec![button(at + egui::vec2(40.0, 0.0), false)]);

  let asked: Vec<DeveloperAudioAsk> = panel.get_audio_mut().take_asked();

  assert_eq!(asked.len(), 1, "one ask once the drag ends: {asked:?}");
  assert!(
    matches!(&asked[0], DeveloperAudioAsk::Volume { name, value } if name == "music" && *value > 0.5),
    "{asked:?}"
  );
}

/// The level's sound with two tracks to pick from, the schedule picking, or none to pick for `unavailable`'s reason.
fn create_music(unavailable: Option<&str>) -> DeveloperAudio {
  let mut audio: DeveloperAudio = create_audio();

  audio.tracks = vec![String::from("zaton_1"), String::from("zaton_2")];
  audio.music_unavailable = unavailable.map(String::from);
  audio
}

#[test]
fn asks_a_track_picked_from_its_list_and_auto_for_the_schedule() {
  let mut panel: DeveloperAudioPanel = create_panel(create_music(None));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);
  click(&mut panel, &context, "Music and ambient");
  click(&mut panel, &context, "auto");
  click(&mut panel, &context, "zaton_2");

  assert_eq!(
    panel.get_audio_mut().take_asked(),
    [DeveloperAudioAsk::Track(Some(String::from("zaton_2")))]
  );

  panel.get_audio_mut().chosen = Some(String::from("zaton_2"));
  click(&mut panel, &context, "zaton_2");
  click(&mut panel, &context, "auto");

  assert_eq!(panel.get_audio_mut().take_asked(), [DeveloperAudioAsk::Track(None)]);
}

#[test]
fn draws_the_track_list_disabled_under_the_reason_while_none_can_be_picked() {
  let mut panel: DeveloperAudioPanel = create_panel(create_music(Some("No game runs yet: the level is still opening")));
  let context: egui::Context = egui::Context::default();

  context.all_styles_mut(|style| style.animation_time = 0.0);
  click(&mut panel, &context, "Music and ambient");
  click(&mut panel, &context, "auto");

  let painted: Vec<String> = paint_texts(&mut panel, &context);

  assert!(has(&painted, "No game runs yet"), "{painted:?}");
  assert!(!has(&painted, "zaton_2"), "the list does not open: {painted:?}");
  assert!(panel.get_audio_mut().take_asked().is_empty());
}

#[test]
fn says_why_nothing_shows_and_no_section_while_no_level_is_heard() {
  let painted: Vec<String> = paint_texts(&mut create_panel(create_absent(Vec::new())), &egui::Context::default());

  assert!(has(&painted, "No game runs yet"));
  assert!(!has(&painted, "Listener"), "{painted:?}");
  assert!(!has(&painted, "Answered"), "no read made: {painted:?}");
}
