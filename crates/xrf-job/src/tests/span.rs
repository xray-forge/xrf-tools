use std::thread;

use crate::job::JobHandle;
use crate::span::JobSpan;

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
