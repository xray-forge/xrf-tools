use xrf_math::glam::{Vec3, Vec4};
use xrf_renderer_contract::{RenderGrassSettings, RenderShadowSettings};

use crate::feature::scene::grass::cards::grass_card_build::GrassCardBuild;
use crate::feature::scene::grass::cards::grass_card_capacity::GrassCardCapacity;
use crate::feature::scene::grass::cards::grass_card_layout::GrassCardLayout;
use crate::feature::scene::grass::cards::grass_cards::GrassCards;
use crate::tests::shader::wgsl_probe::run_wgsl_probe;

// The largest chance `card_chance` gives from its 24 bits.
const CHANCE_MOST: f32 = 1.0 - 1.0 / 16_777_216.0;

fn thinned_from(cases: &[(f32, f32)], thin_from: f32) -> Option<Vec<f32>> {
  let probes: Vec<(Vec4, Vec4)> = cases
    .iter()
    .map(|(from_eye, chance)| (Vec4::new(*from_eye, *chance, thin_from, 0.0), Vec4::ZERO))
    .collect();
  let answered: Vec<Vec4> = run_wgsl_probe(
    "grass/card_thinning",
    "vec4<f32>(card_thinned(card_kept(probe.first.x, probe.first.z), probe.first.y), 0.0, 0.0, 0.0)",
    &probes,
  )?;

  Some(answered.iter().map(|answer| answer.x).collect())
}

fn thinned(cases: &[(f32, f32)]) -> Option<Vec<f32>> {
  thinned_from(cases, GrassCards::get_thin_from(false))
}

// A thinned traced card would change a reflection's look as the eye comes nearer.
#[test]
fn stands_every_traced_tuft_whole_however_far() {
  let cases: Vec<(f32, f32)> = [40.0, 60.0, 150.0]
    .iter()
    .flat_map(|from_eye| [0.5, 0.99, CHANCE_MOST].map(|chance| (*from_eye, chance)))
    .collect();
  let Some(answered) = thinned_from(&cases, GrassCards::get_thin_from(true)) else {
    return;
  };

  for (share, (from_eye, chance)) in answered.iter().zip(&cases) {
    assert!(*share == 1.0, "{chance} at {from_eye} m: {share}");
  }
}

#[test]
fn stands_every_tuft_whole_short_of_the_thinning() {
  let mut cases: Vec<(f32, f32)> = Vec::new();

  for from_eye in [0.0, 10.0, 39.9, GrassCards::THIN_FROM] {
    for chance in [0.0, 0.25, 0.5, 0.75, 0.9, 0.99, CHANCE_MOST] {
      cases.push((from_eye, chance));
    }
  }

  let Some(answered) = thinned(&cases) else {
    return;
  };

  for (share, (from_eye, chance)) in answered.iter().zip(&cases) {
    assert!(*share == 1.0, "{chance} at {from_eye} m: {share}");
  }
}

#[test]
fn thins_the_tufts_smoothly_past_where_the_thinning_starts() {
  const STEP: f32 = 0.25;
  let chances: [f32; 7] = [0.05, 0.1, 0.3, 0.5, 0.75, 0.9, 0.99];
  let distances: Vec<f32> = (0..=480).map(|step| 30.0 + step as f32 * STEP).collect();
  let cases: Vec<(f32, f32)> = chances
    .iter()
    .flat_map(|chance| distances.iter().map(move |from_eye| (*from_eye, *chance)))
    .collect();
  let Some(answered) = thinned(&cases) else {
    return;
  };

  for (row, chance) in answered.chunks(distances.len()).zip(chances) {
    for (index, pair) in row.windows(2).enumerate() {
      assert!(
        (pair[1] - pair[0]).abs() <= 0.1,
        "{chance} from {} m: {} to {}",
        distances[index],
        pair[0],
        pair[1]
      );
    }

    if chance <= 0.05 || chance >= 0.3 {
      assert_eq!(
        row[row.len() - 1],
        if chance <= 0.05 { 1.0 } else { 0.0 },
        "{chance} at 150 m"
      );
    }
  }
}

// A refit holds only over the layout it was built in: the eye within its slot, the planting and the reach as they
// were.
#[test]
fn refits_the_cards_while_their_layout_stands() {
  const PLANTING_FRAMES: u32 = 3;
  let at = |x: f32, generation: u32| GrassCardLayout {
    slot: GrassCardLayout::get_slot(Vec3::new(x, 1.0, 5.0)),
    generation,
    ring_reach: 124,
    reach: 75.0,
  };
  let mut build: GrassCardBuild = GrassCardBuild::default();
  let advance = |build: &mut GrassCardBuild, layout: GrassCardLayout| {
    build.advance(layout, true, PLANTING_FRAMES);

    build.is_rebuilt()
  };

  // The first layout stands over a ring still planting: laid out anew until every slot is.
  for frame in 0..=PLANTING_FRAMES {
    assert!(advance(&mut build, at(4.0, 1)), "frame {frame}");
  }

  assert!(!advance(&mut build, at(4.9, 1)), "within the slot");
  assert_eq!(
    build.get_update_mode(),
    wgpu::AccelerationStructureUpdateMode::PreferUpdate
  );

  assert!(advance(&mut build, at(5.1, 1)), "the next slot");
  assert_eq!(build.get_update_mode(), wgpu::AccelerationStructureUpdateMode::Build);
  assert!(
    !advance(&mut build, at(5.2, 1)),
    "a step's row is planted the same frame"
  );

  for frame in 0..=PLANTING_FRAMES {
    assert!(advance(&mut build, at(5.2, 2)), "planted again, frame {frame}");
  }

  assert!(!advance(&mut build, at(5.2, 2)), "planted whole");

  // Another radius keeps each slot in another cell, so the ring plants every one again.
  let widened: GrassCardLayout = GrassCardLayout {
    ring_reach: 150,
    ..at(5.2, 2)
  };

  for frame in 0..=PLANTING_FRAMES {
    assert!(advance(&mut build, widened), "another radius, frame {frame}");
  }

  assert!(!advance(&mut build, widened), "planted whole at another radius");

  for frame in 0..=PLANTING_FRAMES {
    build.advance(at(5.2, 2), false, PLANTING_FRAMES);
    assert!(build.is_rebuilt(), "untraced, laid out every frame, frame {frame}");
  }

  assert!(advance(&mut build, at(5.2, 2)), "traced again");
  assert!(
    !advance(&mut build, at(5.2, 2)),
    "refit at once, planted whole while untraced"
  );
}

// Water coming into view makes the cards' structure over a ring planted long before: built once, not over every frame
// a whole planting takes.
#[test]
fn builds_the_cards_once_over_a_ring_planted_whole() {
  const PLANTING_FRAMES: u32 = 30;
  let at = |x: f32| GrassCardLayout {
    slot: GrassCardLayout::get_slot(Vec3::new(x, 1.0, 5.0)),
    generation: 1,
    ring_reach: 124,
    reach: 75.0,
  };
  let mut build: GrassCardBuild = GrassCardBuild::default();
  let mut x: f32 = 4.0;

  // Walked untraced for longer than the planting takes, a slot's step now and then.
  for _ in 0..=PLANTING_FRAMES {
    build.advance(at(x), false, PLANTING_FRAMES);
    x += 0.1;
  }

  let mut rebuilds = |is_forgotten: bool, x: f32| {
    if is_forgotten {
      build.forget();
    }

    (0..PLANTING_FRAMES)
      .filter(|_| {
        build.advance(at(x), true, PLANTING_FRAMES);

        build.is_rebuilt()
      })
      .count()
  };

  assert_eq!(rebuilds(false, x), 1, "traced from now on");
  assert_eq!(rebuilds(true, x), 1, "their structure made again");
  assert_eq!(
    rebuilds(false, x + 50.0),
    PLANTING_FRAMES as usize,
    "a jump the ring plants again after"
  );
}

// A layout holds what comes within reach before the next: the eye moves its lead at most within a slot.
#[test]
fn leads_the_eye_across_its_slot() {
  let corner: Vec3 = Vec3::new(1.0, 1.0, 1.0);
  let across: Vec3 = Vec3::splat(2.999);

  assert_eq!(GrassCardLayout::get_slot(corner), GrassCardLayout::get_slot(across));
  assert!(corner.distance(across) <= GrassCardLayout::get_lead());
}

// The cards hold more than their tufts asked, as a power of two, and grow the frame more is asked.
#[test]
fn sizes_the_cards_to_what_their_tufts_ask() {
  let mut capacity: GrassCardCapacity = GrassCardCapacity::default();
  let least: u32 = capacity.fit(0, 0, true);

  assert_eq!(least, 16_384);

  let grown: u32 = capacity.fit(least, 40_000, true);

  assert_eq!(grown, 65_536);
  assert_eq!(capacity.fit(grown, 36_000, true), grown);
}

// Cards the cascades alone draw ask for far less than the traced ones, so their capacity outlives water leaving sight;
// it shrinks only where the traced cards ask for less for long.
#[test]
fn the_cards_shrink_only_once_traced_ones_long_ask_for_less() {
  let mut capacity: GrassCardCapacity = GrassCardCapacity::default();
  let grown: u32 = capacity.fit(0, 40_000, true);

  for _ in 0..GrassCardCapacity::SHRINK_FRAMES * 2 {
    assert_eq!(capacity.fit(grown, 1_000, false), grown, "untraced");
  }

  for _ in 1..GrassCardCapacity::SHRINK_FRAMES {
    assert_eq!(capacity.fit(grown, 20_000, true), grown, "traced, not yet for long");
  }

  assert_eq!(capacity.fit(grown, 40_000, true), grown, "asked for again");

  for _ in 1..GrassCardCapacity::SHRINK_FRAMES {
    assert_eq!(capacity.fit(grown, 20_000, true), grown, "counted anew");
  }

  assert_eq!(capacity.fit(grown, 20_000, true), 32_768);
}

// The water's rays meet the cards there rather than walking the grass's layers.
#[test]
fn stands_every_traced_tuft_whole_as_far_as_the_fade() {
  for shadow_radius in [5.0, 20.0, 45.0, 50.0, 60.0, 75.0, 100.0, 150.0] {
    let grass: RenderGrassSettings = RenderGrassSettings {
      shadow_radius,
      ..RenderGrassSettings::default()
    };
    let (reach, fade): (f32, f32) = GrassCards::get_reach(&grass, None);

    assert_eq!(GrassCards::get_whole_reach(&grass), reach - fade, "{shadow_radius}");
  }
}

// Drawn into the cascades alone, the cards stand no further than the last cascade's width they shadow.
#[test]
fn stands_the_cards_no_further_than_the_cascades_they_shadow() {
  let grass: RenderGrassSettings = RenderGrassSettings::default();
  let mut shadows: RenderShadowSettings = RenderShadowSettings::default();

  assert_eq!(shadows.get_reach(2), Some(40.0));
  assert_eq!(shadows.get_reach(1), Some(20.0));
  assert_eq!(shadows.get_reach(0), None);
  assert_eq!(GrassCards::get_reach(&grass, None).0, grass.shadow_radius);
  assert_eq!(
    GrassCards::get_reach(&grass, Some(40.0)).0,
    40.0_f32.min(grass.shadow_radius)
  );

  shadows.cascades = vec![30.0];
  assert_eq!(shadows.get_reach(2), Some(30.0));

  shadows.cascades.clear();
  assert_eq!(shadows.get_reach(2), None);
}
