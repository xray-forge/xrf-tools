use std::cell::Cell;
use std::time::{Duration, Instant};

use xrf_audio::AudioServer;
use xrf_renderer_contract::RenderSceneId;
use xrf_world::{WorldMusicCommand, WorldSceneSound, WorldSoundReport};

use crate::fixtures::fixture_presentation::silent_audio;
use crate::sound::game_sound_heard::GameSoundHeard;
use crate::sound::game_sound_read::GameSoundRead;
use crate::sound::game_sound_view::GameSoundView;
use crate::tests::fixtures::StubView;

/// View double showing heard scene 3 and counting queries.
#[derive(Default)]
struct CountingView {
  asked: Cell<u32>,
}

impl GameSoundView for CountingView {
  fn report_sound(&self) -> Option<WorldSceneSound> {
    self.asked.set(self.asked.get() + 1);

    Some(WorldSceneSound {
      scene: RenderSceneId(3),
      report: WorldSoundReport {
        is_audible: true,
        ..WorldSoundReport::default()
      },
    })
  }

  fn play_music(&self, _: &WorldMusicCommand) -> bool {
    false
  }
}

#[test]
fn reads_at_once_then_not_again_until_its_period_passed() {
  let view: CountingView = CountingView::default();
  let audio: AudioServer = silent_audio();
  let mut read: GameSoundRead = GameSoundRead::every(Duration::from_millis(250));
  let start: Instant = Instant::now();

  assert_eq!(read.get_age(start), None, "nothing read yet");
  assert!(read.read_if_due(&view, &audio, start));
  assert!(!read.read_if_due(&view, &audio, start + Duration::from_millis(249)));
  assert_eq!(view.asked.get(), 1, "the world is not asked again within the period");
  assert_eq!(
    read.get_age(start + Duration::from_millis(100)),
    Some(Duration::from_millis(100))
  );
  assert!(read.read_if_due(&view, &audio, start + Duration::from_millis(250)));
  assert_eq!(view.asked.get(), 2);
}

#[test]
fn keeps_the_worlds_report_and_says_the_audio_has_not_taken_its_scene() {
  let mut read: GameSoundRead = GameSoundRead::every(Duration::from_millis(250));

  read.read_if_due(&CountingView::default(), &silent_audio(), Instant::now());

  let heard: &GameSoundHeard = read.get_heard();

  assert!(heard.report.as_ref().is_some_and(|report| report.is_audible));
  assert_eq!(heard.unheard.as_deref(), Some("The audio has not taken scene 3 yet"));
  assert_eq!(
    heard.report.as_ref().and_then(|report| report.mixer_load),
    None,
    "nothing of the audio's joined"
  );
}

#[test]
fn says_the_audio_did_not_answer_once_its_control_ended() {
  let audio: AudioServer = silent_audio();
  let mut read: GameSoundRead = GameSoundRead::every(Duration::from_millis(250));

  audio.shut_down();
  read.read_if_due(&CountingView::default(), &audio, Instant::now());

  let unheard: &str = read.get_heard().unheard.as_deref().unwrap_or_default();

  assert!(unheard.starts_with("The audio did not answer"), "{unheard}");
  assert!(read.get_heard().report.is_some(), "the world's side still shows");
}

#[test]
fn finds_no_report_where_the_view_shows_no_level() {
  let mut read: GameSoundRead = GameSoundRead::every(Duration::from_millis(250));

  read.read_if_due(&StubView, &silent_audio(), Instant::now());

  assert_eq!(*read.get_heard(), GameSoundHeard::default());
}
