//! What a cascade's cull of the movable rows reads: its kept lists are drawn only while every input is as culled.

use xrf_math::glam::{Mat4, Vec3, Vec4};

use crate::feature::scene::drawable::movable::movable_cull_key::MovableCullKey;

fn culled() -> MovableCullKey {
  MovableCullKey {
    view_projection: Mat4::from_translation(Vec3::new(1.0, 2.0, 3.0)),
    row_count: 40,
    batch_count: 12,
    glod_start: 0.5,
    glod_end: 0.1,
    discard_below: 0.01,
    lod_origin: Vec4::new(5.0, 2.0, -3.0, 1.0),
    contents: 9,
    list_bytes: 4096,
    lists: 3,
    movable_contents: 30,
  }
}

fn is_held(key: MovableCullKey) -> bool {
  key.is_held_by(&culled(), |_| false)
}

#[test]
fn holds_while_every_input_is_as_culled_and_nothing_moved_where_it_reaches() {
  assert!(is_held(culled()));
  assert!(
    is_held(MovableCullKey {
      movable_contents: 31,
      ..culled()
    }),
    "a movable change elsewhere"
  );
  assert!(culled().is_held_by(&culled(), |since| {
    assert_eq!(since, 30, "asked since the cull ran");

    false
  }));
}

#[test]
fn culls_again_once_a_movable_change_reaches_its_view() {
  assert!(!culled().is_held_by(&culled(), |_| true));
}

#[test]
fn culls_again_once_any_input_it_reads_changed() {
  let changed: [(&str, MovableCullKey); 10] = [
    (
      "the cascade's fit",
      MovableCullKey {
        view_projection: Mat4::IDENTITY,
        ..culled()
      },
    ),
    (
      "the rows",
      MovableCullKey {
        row_count: 41,
        ..culled()
      },
    ),
    (
      "the draw lists",
      MovableCullKey {
        batch_count: 13,
        ..culled()
      },
    ),
    (
      "the detail bands' start",
      MovableCullKey {
        glod_start: 0.6,
        ..culled()
      },
    ),
    (
      "the detail bands' end",
      MovableCullKey {
        glod_end: 0.2,
        ..culled()
      },
    ),
    (
      "the discard",
      MovableCullKey {
        discard_below: 0.02,
        ..culled()
      },
    ),
    (
      "the eye the detail is measured from",
      MovableCullKey {
        lod_origin: Vec4::new(5.0, 2.0, -2.0, 1.0),
        ..culled()
      },
    ),
    (
      "the scene's contents",
      MovableCullKey {
        contents: 10,
        ..culled()
      },
    ),
    (
      "the lists' size",
      MovableCullKey {
        list_bytes: 8192,
        ..culled()
      },
    ),
    ("the lists made anew", MovableCullKey { lists: 4, ..culled() }),
  ];

  for (input, key) in changed {
    assert!(!is_held(key), "{input}");
  }
}
