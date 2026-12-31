use xrf_engine_target::XrayEngine;
use xrf_environment::WeatherDescriptor;
use xrf_renderer_contract::{RenderEventSink, RenderViewportEvent};
use xrf_world::{WorldEventSink, WorldViewportEvent, WorldWeatherReport};

use crate::renderer::LevelMapRendererSink;
use crate::tests::fixtures::new_keyframe;

#[test]
fn a_failure_stands_until_the_renderer_recovers() {
  let sink: LevelMapRendererSink = LevelMapRendererSink::default();

  RenderEventSink::send(
    &sink,
    RenderViewportEvent::Failure {
      message: String::from("no GPU"),
    },
  );
  assert_eq!(sink.get_failure().as_deref(), Some("no GPU"));

  RenderEventSink::send(&sink, RenderViewportEvent::Recovery);
  assert_eq!(sink.get_failure(), None);
}

#[test]
fn a_weather_plays_from_its_report_until_the_next_level() {
  let sink: LevelMapRendererSink = LevelMapRendererSink::default();

  WorldEventSink::send(&sink, WorldViewportEvent::Weather { report: None });
  assert!(!sink.is_weather_playing());

  WorldEventSink::send(
    &sink,
    WorldViewportEvent::Weather {
      report: Some(WorldWeatherReport {
        time: 0.0,
        between: [0.0; 2],
        weight: 0.0,
        effect: None,
        modifiers: 0,
        current: Box::new(WeatherDescriptor::new(&new_keyframe(), XrayEngine::Vanilla)),
        ambient: None,
      }),
    },
  );
  assert!(sink.is_weather_playing());

  sink.forget_weather();
  assert!(!sink.is_weather_playing());
}
