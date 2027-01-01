use std::ops::Range;

use crate::feature::weather::sky::prefilter::sky_refill_parts::SkyRefillParts;

const LEVELS: usize = 9;
const GRANTS: [&[u32]; 5] = [&[9], &[1; 9], &[3, 2, 4], &[5, 1, 1, 2], &[6, 1, 1, 1]];

/// Asserts that a mip past the second blurs only a complete mip before it, as a frame fills its mips in order.
fn fill(grants: &[u32], is_cut: bool) -> Vec<[u32; 6]> {
  let mut filled: Vec<[u32; 6]> = vec![[0; 6]; LEVELS];
  let mut first: u32 = 0;

  for count in grants.iter().copied() {
    let parts: SkyRefillParts = SkyRefillParts { first, count, is_cut };

    for level in 0..LEVELS {
      let faces: Range<u32> = parts.get_faces(level);

      if level > 1 && !faces.is_empty() {
        assert!(
          filled[level - 1].iter().all(|times| *times == 1),
          "{grants:?}: mip {level} blurred before the mip it reads is whole"
        );
      }

      for face in faces {
        filled[level][face as usize] += 1;
      }
    }

    first += count;
  }

  filled
}

#[test]
fn fills_every_face_of_every_mip_past_the_probe_once_from_a_whole_mip_before_it() {
  for grants in GRANTS {
    let filled: Vec<[u32; 6]> = fill(grants, true);

    // The probe fills the first mip, the refill every later face once.
    assert_eq!(filled[0], [0; 6], "{grants:?}");
    assert!(filled[1..].iter().all(|faces| *faces == [1; 6]), "{grants:?}");
  }
}

#[test]
fn fills_no_part_with_more_than_a_face_of_the_second_mip() {
  let texels: Vec<u32> = (0..SkyRefillParts::PARTS)
    .map(|first| {
      (1..LEVELS)
        .map(|level| {
          let size: u32 = 256 >> level;

          let part: SkyRefillParts = SkyRefillParts {
            first,
            count: 1,
            is_cut: true,
          };

          part.get_faces(level).len() as u32 * size * size
        })
        .sum()
    })
    .collect();

  let (last, before): (&u32, &[u32]) = texels.split_last().expect("a refill has parts");

  assert!(
    before.iter().all(|it| (14_000..=128 * 128).contains(it)),
    "about a second-mip face each: {texels:?}"
  );
  // Its passes cost more than its texels, so it shares its frame with no larger mip.
  assert!(*last < 128 * 128 / 4, "the smallest mips alone: {texels:?}");
}

#[test]
fn fills_a_refill_whole_where_the_sky_fills_the_first_mip() {
  assert!(fill(&[1], false).iter().all(|faces| *faces == [1; 6]));
}
