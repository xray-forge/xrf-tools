use crate::feature::lighting::shadows::cascades::cascade_draw::CascadeDraw;
use crate::feature::lighting::shadows::cascades::shadow_cascade_view::ShadowCascadeView;
use crate::feature::lighting::shadows::cascades::translucent_cadence::TranslucentCadence;
use crate::lighting::sun::sun_cascade::SunCascade;
use crate::pass::view::view_binding::ViewBinding;
use crate::scene::level::level_time::LevelTime;
use crate::tests::support::test_context::create_test_context;
use crate::tests::support::test_time::at;

/// Frames of a run at `rate` a second for two seconds, and which of two cascades each draws.
fn run(rate: f64, is_staggered: bool) -> Vec<[bool; 2]> {
  let mut cadence: TranslucentCadence = TranslucentCadence::default();
  let mut drawn_at: [Option<LevelTime>; 2] = [None; 2];

  (0..(rate * 2.0) as u32)
    .map(|frame| {
      let time: LevelTime = at(5.0 + f64::from(frame) / rate);

      cadence.follow(time, is_staggered);

      std::array::from_fn(|index| {
        let is_due: bool = cadence.is_due(index, drawn_at[index]);

        if is_due {
          drawn_at[index] = Some(time);
        }

        is_due
      })
    })
    .collect()
}

#[test]
fn draws_every_frame_while_skipping_one_would_fall_under_60_a_second() {
  for rate in [24.0, 60.0, 90.0, 112.0, 117.0] {
    assert!(
      run(rate, true).iter().all(|drawn| *drawn == [true; 2]),
      "{rate} frames a second"
    );
  }
}

#[test]
fn takes_turns_between_the_cascades_once_frames_come_fast_enough() {
  // A 120 Hz display runs a little short of its rate.
  for rate in [119.88, 124.0, 144.0] {
    let settled: Vec<[bool; 2]> = run(rate, true).split_off(4);

    assert!(
      settled.iter().all(|drawn| drawn[0] != drawn[1]),
      "{rate} frames a second: one cascade a frame"
    );
    assert!(
      settled.windows(2).all(|frames| frames[0] != frames[1]),
      "{rate} frames a second: each every other frame"
    );
  }
}

#[test]
fn keeps_60_draws_a_second_at_any_rate() {
  for rate in [60.0, 100.0, 119.88, 130.0, 165.0, 200.0, 240.0, 360.0] {
    for index in 0..2 {
      let drawn: usize = run(rate, true).iter().filter(|drawn| drawn[index]).count();

      assert!(drawn >= 117, "{rate} frames a second: {drawn} draws in two seconds");
    }
  }
}

#[test]
fn draws_every_frame_with_staggering_off() {
  assert!(run(240.0, false).iter().all(|drawn| *drawn == [true; 2]));
}

#[test]
fn draws_a_missing_old_or_later_layer_off_its_turn() {
  let mut cadence: TranslucentCadence = TranslucentCadence::default();

  for frame in 0..100 {
    cadence.follow(at(f64::from(frame) / 240.0), true);
  }

  let now: f64 = 99.0 / 240.0;
  let resting: usize = (0..2)
    .find(|index| !cadence.is_due(*index, Some(at(now - 1.0 / 240.0))))
    .expect("a cascade off its turn");

  assert!(cadence.is_due(resting, None), "never drawn");
  assert!(
    cadence.is_due(resting, Some(at(now - 0.02))),
    "kept over a sixtieth of a second"
  );
  assert!(cadence.is_due(resting, Some(at(now + 1.0))), "the clock jumped back");
}

#[test]
fn a_cascade_s_layer_outlasts_its_map_only_at_the_same_fit() {
  let Some(context) = create_test_context("to hold a cascade") else {
    return;
  };
  let layout: wgpu::BindGroupLayout = ViewBinding::create_layout(&context.device);
  let mut cascade: ShadowCascadeView = ShadowCascadeView::new(&context.device, &layout, 0);
  let held: SunCascade = SunCascade::default();
  let mut moved: SunCascade = held;
  let drawn: Option<LevelTime> = Some(at(1.0));

  moved.version += 1;

  cascade.drawn_translucent = drawn;
  cascade.note_drawn(CascadeDraw::Swaying, held, 1, at(1.0), (false, false));
  assert_eq!(
    cascade.drawn_translucent, drawn,
    "its trees drawn again at the same fit"
  );

  cascade.note_drawn(CascadeDraw::Static, moved, 1, at(1.0), (false, false));
  assert_eq!(cascade.drawn_translucent, None, "its map drawn at a new fit");

  cascade.drawn_translucent = drawn;
  cascade.abandon();
  assert_eq!(cascade.drawn_translucent, None, "a frame not submitted");

  cascade.drawn_translucent = drawn;
  cascade.release(0);
  assert_eq!(cascade.drawn_translucent, None, "released");
}
