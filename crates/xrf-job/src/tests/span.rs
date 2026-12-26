use std::thread;
use std::time::Duration;

use crate::job::JobHandle;
use crate::span::{JobSpan, SpanRecord};

fn names(spans: &[JobSpan]) -> Vec<&str> {
  spans.iter().map(|span| span.name.as_str()).collect()
}

#[test]
fn records_a_span_around_its_work_and_answers_the_work() {
  let job: JobHandle = JobHandle::inert();
  let value: u32 = job.in_span("outer", || job.in_span("inner", || 7));
  let spans: Vec<JobSpan> = job.take_spans();

  assert_eq!(value, 7);
  assert_eq!(names(&spans), ["outer", "inner"]);
  assert!(spans[0].start <= spans[1].start);
  assert!(spans[0].duration >= spans[1].duration);
  assert!(job.take_spans().is_empty());
}

// A span and the one inside it may start at the same clock reading, and the inner one closes first.
#[test]
fn keeps_spans_the_clock_started_at_once_in_the_order_they_opened() {
  let record: SpanRecord = SpanRecord::default();
  let span = |name: &str| JobSpan {
    name: name.to_owned(),
    start: Duration::ZERO,
    duration: Duration::ZERO,
  };
  let (outer, inner): (u64, u64) = (record.open(), record.open());

  record.close(inner, span("inner"));
  record.close(outer, span("outer"));

  assert_eq!(names(&record.take()), ["outer", "inner"]);
}

#[test]
fn keeps_spans_closed_on_other_threads_in_the_order_they_started() {
  let job: JobHandle = JobHandle::inert();

  job.in_span("first", || ());
  thread::scope(|threads| {
    threads.spawn(|| job.without_progress().in_span("beside", || ()));
    threads.spawn(|| job.clone().in_span("beside", || ()));
  });

  let spans: Vec<JobSpan> = job.take_spans();

  assert_eq!(names(&spans), ["first", "beside", "beside"]);
  assert!(spans.windows(2).all(|pair| pair[0].start <= pair[1].start));
}

#[test]
fn records_a_handle_recording_apart_on_its_own() {
  let job: JobHandle = JobHandle::inert();
  let step: JobHandle = job.recording_spans();

  job.in_span("job", || ());
  step.in_span("step", || ());

  assert_eq!(names(&step.take_spans()), ["step"]);
  assert_eq!(names(&job.take_spans()), ["job"]);
}
