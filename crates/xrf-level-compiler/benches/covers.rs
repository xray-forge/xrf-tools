//! What mixing an AI map node's covers costs, over a map made here.
//!
//! A map of 400² cells 0.7 m apart, 280 m a side, with 1,300 blocks of one to eight cells a side missing, as buildings
//! and trees leave a shipped level's: the nodes beside each block's ends stand at corners, and a node finds a few hundred
//! of them within 30 m, as on `jupiter`. A thousand nodes spread over the map are mixed on one thread.
//!
//! - **Nearest.** The corners within reach, in the engine's order.
//! - **Mix.** The whole of a node: those corners, the straight walk to each, and the covers of the ones reached.

use std::hint::black_box;

use xrf_bench::{Criterion, Throughput, bench_main};
use xrf_level_compiler::{AiCoverCorner, AiCoverMixScratch, AiCoverMixer, AiCoverNode, AiNodeCovers};
use xrf_math::Vector3d;
use xrf_testing::SyntheticNoise;

/// Cells a side of the map.
const SIDE: u32 = 400;

/// A cell's side, xrAI's default patch.
const PATCH: f32 = 0.7;

/// Blocks missing from the map.
const BLOCKS: u32 = 1_300;

/// Nodes mixed a measurement.
const MIXED: usize = 1_000;

fn nodes() -> Vec<AiCoverNode> {
  let side: usize = SIDE as usize;
  let mut is_missing: Vec<bool> = vec![false; side * side];

  for block in 0..BLOCKS {
    let random = |field: u32, most: u32| (SyntheticNoise::hash(block, field) % most) as usize;
    let (x, z): (usize, usize) = (random(0, SIDE), random(1, SIDE));

    for across in x..(x + 1 + random(2, 8)).min(side) {
      for along in z..(z + 1 + random(3, 8)).min(side) {
        is_missing[across * side + along] = true;
      }
    }
  }

  let mut next: u32 = 0;
  let places: Vec<u32> = is_missing
    .iter()
    .map(|is_missing| {
      if *is_missing {
        return AiCoverNode::NO_LINK;
      }

      next += 1;
      next - 1
    })
    .collect();
  let link = |x: i64, z: i64| {
    if (0..i64::from(SIDE)).contains(&x) && (0..i64::from(SIDE)).contains(&z) {
      places[x as usize * side + z as usize]
    } else {
      AiCoverNode::NO_LINK
    }
  };

  (0..i64::from(SIDE))
    .flat_map(|x| (0..i64::from(SIDE)).map(move |z| (x, z)))
    .filter(|(x, z)| link(*x, *z) != AiCoverNode::NO_LINK)
    .map(|(x, z)| AiCoverNode {
      links: [link(x - 1, z), link(x, z + 1), link(x + 1, z), link(x, z - 1)],
      position: Vector3d::new(x as f32 * PATCH, 0.0, z as f32 * PATCH),
    })
    .collect()
}

/// The nodes missing a link on a side that a neighbour across it has, or two links side by side.
fn corners(nodes: &[AiCoverNode]) -> Vec<AiCoverCorner> {
  let is_linked = |link: u32| link != AiCoverNode::NO_LINK;

  nodes
    .iter()
    .zip(0..)
    .filter(|(node, _)| {
      (0..4).any(|side| {
        !is_linked(node.links[side])
          && [(side + 1) % 4, (side + 3) % 4].into_iter().any(|across| {
            let neighbour: u32 = node.links[across];

            !is_linked(neighbour) || is_linked(nodes[neighbour as usize].links[side])
          })
      })
    })
    .map(|(_, node)| AiCoverCorner {
      node,
      covers: AiNodeCovers {
        high: [0.75, 0.5, 0.25, 0.5],
        low: [0.5, 0.25, 0.25, 0.25],
      },
    })
    .collect()
}

fn bench_covers(criterion: &mut Criterion) {
  let nodes: Vec<AiCoverNode> = nodes();
  let corners: Vec<AiCoverCorner> = corners(&nodes);
  let mixer: AiCoverMixer<'_> =
    AiCoverMixer::new(&nodes, corners.iter().copied(), PATCH).expect("the map holds nodes to mix");
  let mixed: Vec<u32> = (0..nodes.len() as u32)
    .step_by(nodes.len() / MIXED)
    .take(MIXED)
    .collect();
  let mut found: Vec<u32> = Vec::new();
  let mut scratch: AiCoverMixScratch = AiCoverMixScratch::default();
  let near: usize = mixed
    .iter()
    .map(|node| {
      mixer.find_nearest(*node, &mut found);
      found.len()
    })
    .sum();

  assert!(
    (200..800).contains(&(near / MIXED)),
    "a node finds as many corners as on a shipped level: {}",
    near / MIXED
  );
  assert!(
    mixed
      .iter()
      .filter(|node| mixer.mix(**node, &mut scratch).high != [1.0; 4])
      .count()
      > MIXED * 9 / 10,
    "nearly every node walks to a corner"
  );

  let mut group = criterion.benchmark_group("covers");

  group.sample_size(20);
  group.throughput(Throughput::Elements(MIXED as u64));
  group.bench_function("nearest", |bencher| {
    bencher.iter(|| {
      for node in &mixed {
        mixer.find_nearest(black_box(*node), &mut found);
        black_box(&found);
      }
    });
  });
  group.bench_function("mix", |bencher| {
    bencher.iter(|| {
      for node in &mixed {
        black_box(mixer.mix(black_box(*node), &mut scratch));
      }
    });
  });
  group.finish();
}

bench_main!(bench_covers);
