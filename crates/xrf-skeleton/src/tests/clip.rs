//! Times of a clip, and tracks held in memory.

use crate::{Clip, ClipTrack, ClipTrackSource};

fn clip(frame_rate: f32) -> Clip {
  Clip {
    name: String::from("walk"),
    frame_rate,
    frame_count: 48,
    speed: 2.0,
    blend_in_rate: 1.0,
    blend_out_rate: 1.0,
    is_looped: true,
    mask: None,
    marks: Vec::new(),
  }
}

#[test]
fn times_a_clip_by_its_own_frame_rate_whatever_its_speed() {
  assert_eq!(clip(24.0).get_length(), 2.0);
  assert_eq!(clip(60.0).get_length(), 48.0 * (1.0 / 60.0));
  assert_eq!(clip(24.0).get_frame_time(12), 0.5);
}

#[test]
fn reads_the_tracks_of_a_clip_and_refuses_one_it_lacks() {
  let tracks: Vec<Vec<ClipTrack>> = vec![vec![ClipTrack::default(); 2]];

  assert_eq!(tracks.read_tracks(0).expect("the only clip").len(), 2);
  assert!(tracks.read_tracks(1).is_err());
}
