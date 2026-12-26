use xrf_renderer_contract::{RenderEventSink, RenderSettleReport, RenderViewportEvent};

use crate::renderer::icon_renderer_sink::IconRendererSink;

#[test]
fn a_failure_stands_for_every_icon_until_the_renderer_recovers() {
  let sink: IconRendererSink = IconRendererSink::default();
  let failure: Option<String> = Some(String::from("no GPU"));

  RenderEventSink::send(
    &sink,
    RenderViewportEvent::Failure {
      message: String::from("no GPU"),
    },
  );
  assert_eq!(sink.get_failure(), failure);

  // A scene still reports events while its window cannot be drawn.
  RenderEventSink::send(
    &sink,
    RenderViewportEvent::Settle {
      report: RenderSettleReport::default(),
    },
  );
  assert_eq!(sink.get_failure(), failure);

  RenderEventSink::send(&sink, RenderViewportEvent::Recovery);
  assert_eq!(sink.get_failure(), None);
}
