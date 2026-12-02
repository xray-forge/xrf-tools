use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::pending::Pending;

/// Lost reason of the tests' pending answers.
const LOST: &str = "the asked thread stopped";

/// Formats a number as the tests' answer.
fn describe(number: u32) -> String {
  format!("{number} came")
}

#[test]
fn answers_the_reply_mapped_once_it_came_and_none_before() {
  let (reply, answer) = mpsc::channel::<u32>();
  let mut pending: Pending<String> = Pending::new(answer, describe, LOST);
  let now: Instant = Instant::now();

  assert_eq!(pending.try_take(now), None);

  reply.send(4).expect("awaited");

  assert_eq!(pending.try_take(now), Some(Ok(String::from("4 came"))));
}

#[test]
fn answers_its_lost_reason_once_nothing_can_reply() {
  let (reply, answer) = mpsc::channel::<u32>();
  let mut pending: Pending<String> = Pending::new(answer, describe, LOST);

  drop(reply);

  assert_eq!(pending.try_take(Instant::now()), Some(Err(String::from(LOST))));
}

#[test]
fn answers_its_deadlines_reason_once_past_it_keeping_the_earlier_and_taking_an_answer_over_it() {
  let now: Instant = Instant::now();
  let (_reply, answer) = mpsc::channel::<u32>();
  let mut late: Pending<String> = Pending::new(answer, describe, LOST)
    .until(now + Duration::from_secs(2), "late")
    .until(now + Duration::from_secs(5), "later still");

  assert_eq!(late.get_deadline(), Some(now + Duration::from_secs(2)));
  assert_eq!(late.try_take(now + Duration::from_secs(1)), None);
  assert_eq!(
    late.try_take(now + Duration::from_secs(2)),
    Some(Err(String::from("late")))
  );

  // An answer that came is the answer, whenever it is polled.
  let (came, answer) = mpsc::channel::<u32>();
  let mut answered: Pending<String> = Pending::new(answer, describe, LOST).until(now, "late");

  came.send(1).expect("awaited");

  assert_eq!(
    answered.try_take(now + Duration::from_secs(9)),
    Some(Ok(String::from("1 came")))
  );
}
