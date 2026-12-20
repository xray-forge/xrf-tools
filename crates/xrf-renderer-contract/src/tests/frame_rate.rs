use std::time::Duration;

use crate::settings::render_frame_rate::RenderFrameRate;

fn capped(limit: Option<u32>, background_limit: Option<u32>) -> RenderFrameRate {
  RenderFrameRate {
    limit,
    background_limit,
    is_vsync: false,
  }
}

#[test]
fn draws_at_the_display_refresh_by_default() {
  let rate: RenderFrameRate = RenderFrameRate::default();

  assert!(rate.is_vsync);
  assert_eq!(rate.get_interval(), None);
  assert_eq!(rate.get_applied(true), rate);
}

#[test]
fn paces_a_cap_and_reads_a_cap_of_zero_as_none() {
  let zero = RenderFrameRate {
    limit: Some(0),
    background_limit: None,
    is_vsync: true,
  };

  assert_eq!(capped(Some(50), None).get_interval(), Some(Duration::from_millis(20)));
  assert_eq!(zero.get_interval(), None);
}

#[test]
fn draws_by_the_background_limit_only_in_the_background() {
  let rate: RenderFrameRate = capped(Some(144), Some(30));

  assert_eq!(rate.get_applied(false), rate);
  assert_eq!(rate.get_applied(true).limit, Some(30));
  assert_eq!(rate.get_applied(true).background_limit, Some(30));
}

#[test]
fn holds_the_background_limit_beneath_the_limit() {
  assert_eq!(capped(Some(20), Some(30)).get_applied(true).limit, Some(20));
  assert_eq!(capped(None, Some(30)).get_applied(true).limit, Some(30));
  assert_eq!(capped(Some(0), Some(30)).get_applied(true).limit, Some(30));
}

#[test]
fn paces_covered_frames_at_the_most_whatever_the_cap() {
  let rate: RenderFrameRate = RenderFrameRate {
    is_vsync: true,
    ..capped(Some(30), Some(15))
  };
  let covered: RenderFrameRate = rate.get_covered();

  assert_eq!(
    covered.get_interval(),
    capped(Some(RenderFrameRate::MOST), None).get_interval()
  );
  assert_eq!(covered.get_applied(true), covered, "no background limit holds it");
  assert!(covered.is_vsync, "presented as the cap's");
}

#[test]
fn draws_by_the_limit_in_the_background_without_a_background_limit() {
  assert_eq!(capped(Some(144), None).get_applied(true).limit, Some(144));
  assert_eq!(capped(Some(144), Some(0)).get_applied(true).limit, Some(144));
}

#[test]
fn reads_settings_stored_before_the_background_limit() {
  let rate: RenderFrameRate = serde_json::from_str(r#"{"limit":60,"isVsync":false}"#).unwrap();

  assert_eq!(rate, capped(Some(60), None));
}
