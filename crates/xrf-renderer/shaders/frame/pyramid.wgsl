// Reduces a viewport's depth to a pyramid of the farthest depth under each texel, which occlusion tests read, or of the
// nearest, which reflected rays skip empty space by: with reversed depth the farthest is the smallest, the nearest the
// largest; and a rain shadow map to a pyramid of both, the lowest and the highest under each texel.
//
// A depth pyramid is reduced a tile at a time, as AMD's single-pass downsampler builds a mip chain: a workgroup a texel
// of a level, reducing the 64 by 64 texels six levels below it in workgroup memory and writing every level between as
// it goes. `cs_reduce_depth_tiles` reduces the depth into the first `TILE_LEVELS` levels, `cs_reduce_level_tiles` the
// last of those into up to six more, and so on to a single texel; nothing crosses workgroups within a dispatch, which
// WGSL's memory model would not order. A texel reduces the two by two under it, and the last of a level the third row
// or column the level below leaves where it is odd (a farthest-depth pyramid is a power of two each way and has none);
// a tile's last texel each way stands over the rest of its level, up to 63 texels of its second level.

#import "generated/frame/pyramid"

override IS_NEAREST_REDUCTION: bool = false;

const TILE_LEVELS: u32 = 7u;
const TILE_ROW: u32 = 64u;
const TILE_THREADS: u32 = 256u;

// A level's texels under the workgroup's tile, `TILE_ROW` a row.
var<workgroup> pyramid_tile: array<f32, 4096>;

// The depth the pyramid keeps of two: the nearest, the larger in reversed depth, or the farthest, the smaller.
fn pyramid_reduce(first: f32, second: f32) -> f32 {
  return select(min(first, second), max(first, second), IS_NEAREST_REDUCTION);
}

// The depth beyond every other, which a reduction starts from.
fn pyramid_start() -> f32 {
  return select(1.0, 0.0, IS_NEAREST_REDUCTION);
}

// The size of a tile's `level`, its first of size `base`.
fn tile_level_size(base: vec2<u32>, level: u32) -> vec2<u32> {
  return max(base >> vec2<u32>(level), vec2<u32>(1u));
}

// The last tile level a dispatch from a level of size `base` writes: a level for each halving of its larger side, at
// most the tile's.
fn tile_last_level(base: vec2<u32>) -> u32 {
  return min(TILE_LEVELS - 1u, firstLeadingBit(max(base.x, base.y)));
}

// The texels of a tile's `level` under its texel `top` of the tile's last level: from where it starts to where the
// next starts, or to the level's end for the last.
fn tile_span(base: vec2<u32>, top: vec2<u32>, level: u32) -> array<vec2<u32>, 2> {
  let side: u32 = 1u << (TILE_LEVELS - 1u - level);
  let is_last: vec2<bool> = top == tile_level_size(base, TILE_LEVELS - 1u) - 1u;

  return array<vec2<u32>, 2>(top * side, select((top + 1u) * side, tile_level_size(base, level), is_last));
}

// The texels of the level below a texel at `at` of a level of `size` reduces, the level below `below` in size: its two
// by two, and the third row or column the last takes where the level below is odd. At most three a side, so a gather
// loops to three and skips what lies past them: a compiler unrolls it and issues its loads at once.
fn tile_under(at: vec2<u32>, size: vec2<u32>, below: vec2<u32>) -> array<vec2<u32>, 2> {
  let start: vec2<u32> = min(at * 2u, below - 1u);

  return array<vec2<u32>, 2>(start, select(at * 2u + 2u, below, at == size - 1u));
}

// The depth a first-level texel at `at` keeps, the first level of `size`. A nearest-depth pyramid's first level is the
// depth's own size, so its texel at `at`. A farthest-depth pyramid's is a power of two each way within the depth, so a
// texel covers under two depth texels a side and touches at most three, which shifts find. They stay a loop: unrolled
// inside the gather's own, 81 guarded loads a texel cost more than they save.
fn reduce_depth_under(at: vec2<u32>, size: vec2<u32>, depth: vec2<u32>) -> f32 {
  if (IS_NEAREST_REDUCTION) {
    return textureLoad(source_depth, at, 0);
  }

  let shift: vec2<u32> = vec2<u32>(firstLeadingBit(size.x), firstLeadingBit(size.y));
  let start: vec2<u32> = (at * depth) >> shift;
  let end: vec2<u32> = min(((at + 1u) * depth + size - 1u) >> shift, depth);
  var reduced: f32 = pyramid_start();

  for (var y: u32 = start.y; y < end.y; y++) {
    for (var x: u32 = start.x; x < end.x; x++) {
      reduced = pyramid_reduce(reduced, textureLoad(source_depth, vec2<u32>(x, y), 0));
    }
  }

  return reduced;
}

fn tile_store(level: u32, at: vec2<u32>, reduced: f32) {
  let value: vec4<f32> = vec4<f32>(reduced, 0.0, 0.0, 0.0);

  switch (level) {
    case 1u: { textureStore(tile_level_1, at, value); }
    case 2u: { textureStore(tile_level_2, at, value); }
    case 3u: { textureStore(tile_level_3, at, value); }
    case 4u: { textureStore(tile_level_4, at, value); }
    case 5u: { textureStore(tile_level_5, at, value); }
    default: { textureStore(tile_level_6, at, value); }
  }
}

// Reduces a tile's second level, held in `pyramid_tile`, into each next up to `last`, read whole before any of it is
// written over: a thread holds at most four of the third level's texels, 31 a side. The loop runs to the tile's last
// level and leaves early, so a compiler unrolls it and picks each level's texture as it does.
fn reduce_tile_levels(base: vec2<u32>, top: vec2<u32>, thread: u32, last: u32) {
  for (var level: u32 = 2u; level < TILE_LEVELS; level++) {
    if (level > last) {
      break;
    }

    let below: array<vec2<u32>, 2> = tile_span(base, top, level - 1u);
    let span: array<vec2<u32>, 2> = tile_span(base, top, level);
    let count: vec2<u32> = span[1] - span[0];
    let size: vec2<u32> = tile_level_size(base, level);
    let size_below: vec2<u32> = tile_level_size(base, level - 1u);
    var held: array<f32, 4>;

    workgroupBarrier();

    for (var slot: u32 = 0u; slot < 4u; slot++) {
      let index: u32 = thread + slot * TILE_THREADS;

      if (index < count.x * count.y) {
        let at: vec2<u32> = span[0] + vec2<u32>(index % count.x, index / count.x);
        let under: array<vec2<u32>, 2> = tile_under(at, size, size_below);
        var reduced: f32 = pyramid_start();

        for (var y: u32 = 0u; y < 3u; y++) {
          for (var x: u32 = 0u; x < 3u; x++) {
            let texel: vec2<u32> = under[0] + vec2<u32>(x, y);
            let local: vec2<u32> = texel - below[0];

            if (all(texel < under[1])) {
              reduced = pyramid_reduce(reduced, pyramid_tile[local.y * TILE_ROW + local.x]);
            }
          }
        }

        held[slot] = reduced;
      }
    }

    workgroupBarrier();

    for (var slot: u32 = 0u; slot < 4u; slot++) {
      let index: u32 = thread + slot * TILE_THREADS;

      if (index < count.x * count.y) {
        let local: vec2<u32> = vec2<u32>(index % count.x, index / count.x);

        pyramid_tile[local.y * TILE_ROW + local.x] = held[slot];
        tile_store(level, span[0] + local, held[slot]);
      }
    }
  }
}

// The depth into the pyramid's first levels, a workgroup a texel of the last: the first level from the depth and the
// second from those texels at once, then the rest from the second.
@compute @workgroup_size(16, 16)
fn cs_reduce_depth_tiles(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) thread: u32) {
  let top: vec2<u32> = group.xy;
  let base: vec2<u32> = textureDimensions(tile_level_0);
  let depth: vec2<u32> = textureDimensions(source_depth);
  let first: array<vec2<u32>, 2> = tile_span(base, top, 1u);
  let count: vec2<u32> = first[1] - first[0];
  let size: vec2<u32> = tile_level_size(base, 1u);

  for (var index: u32 = thread; index < count.x * count.y; index += TILE_THREADS) {
    let local: vec2<u32> = vec2<u32>(index % count.x, index / count.x);
    let at: vec2<u32> = first[0] + local;
    let under: array<vec2<u32>, 2> = tile_under(at, size, base);
    var reduced: f32 = pyramid_start();

    for (var y: u32 = 0u; y < 3u; y++) {
      for (var x: u32 = 0u; x < 3u; x++) {
        let texel: vec2<u32> = under[0] + vec2<u32>(x, y);

        if (all(texel < under[1])) {
          let first_level: f32 = reduce_depth_under(texel, base, depth);

          textureStore(tile_level_0, texel, vec4<f32>(first_level, 0.0, 0.0, 0.0));
          reduced = pyramid_reduce(reduced, first_level);
        }
      }
    }

    textureStore(tile_level_1, at, vec4<f32>(reduced, 0.0, 0.0, 0.0));
    pyramid_tile[local.y * TILE_ROW + local.x] = reduced;
  }

  reduce_tile_levels(base, top, thread, tile_last_level(base));
}

// A level, `source_level`, into up to six above it, a workgroup a texel of the sixth: its next in `tile_level_1` and
// so on; tile levels past the pyramid's top are bound to a texel nothing reads.
@compute @workgroup_size(16, 16)
fn cs_reduce_level_tiles(@builtin(workgroup_id) group: vec3<u32>, @builtin(local_invocation_index) thread: u32) {
  let top: vec2<u32> = group.xy;
  let base: vec2<u32> = textureDimensions(source_level);
  let first: array<vec2<u32>, 2> = tile_span(base, top, 1u);
  let count: vec2<u32> = first[1] - first[0];
  let size: vec2<u32> = tile_level_size(base, 1u);

  for (var index: u32 = thread; index < count.x * count.y; index += TILE_THREADS) {
    let local: vec2<u32> = vec2<u32>(index % count.x, index / count.x);
    let at: vec2<u32> = first[0] + local;
    let under: array<vec2<u32>, 2> = tile_under(at, size, base);
    var reduced: f32 = pyramid_start();

    for (var y: u32 = 0u; y < 3u; y++) {
      for (var x: u32 = 0u; x < 3u; x++) {
        let texel: vec2<u32> = under[0] + vec2<u32>(x, y);

        if (all(texel < under[1])) {
          reduced = pyramid_reduce(reduced, textureLoad(source_level, texel, 0).x);
        }
      }
    }

    textureStore(tile_level_1, at, vec4<f32>(reduced, 0.0, 0.0, 0.0));
    pyramid_tile[local.y * TILE_ROW + local.x] = reduced;
  }

  reduce_tile_levels(base, top, thread, tile_last_level(base));
}

// A rain shadow map's first level, half its size: each texel the lowest and the highest depth of the two by two under
// it.
@compute @workgroup_size(8, 8)
fn cs_reduce_cover(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec2<u32> = textureDimensions(cover_level);

  if (id.x >= size.x || id.y >= size.y) {
    return;
  }

  let at: vec2<u32> = id.xy * 2u;
  let first: f32 = textureLoad(source_depth, at, 0);
  let second: f32 = textureLoad(source_depth, at + vec2<u32>(1u, 0u), 0);
  let third: f32 = textureLoad(source_depth, at + vec2<u32>(0u, 1u), 0);
  let fourth: f32 = textureLoad(source_depth, at + 1u, 0);

  textureStore(cover_level, id.xy, vec4<f32>(
    min(min(first, second), min(third, fourth)),
    max(max(first, second), max(third, fourth)),
    0.0,
    0.0,
  ));
}

// A level of a rain shadow map's pyramid into the next, half its size: the lowest and the highest of the two by two
// under each texel.
@compute @workgroup_size(8, 8)
fn cs_reduce_cover_level(@builtin(global_invocation_id) id: vec3<u32>) {
  let size: vec2<u32> = textureDimensions(cover_level);

  if (id.x >= size.x || id.y >= size.y) {
    return;
  }

  let at: vec2<u32> = id.xy * 2u;
  let first: vec2<f32> = textureLoad(cover_source, at, 0).xy;
  let second: vec2<f32> = textureLoad(cover_source, at + vec2<u32>(1u, 0u), 0).xy;
  let third: vec2<f32> = textureLoad(cover_source, at + vec2<u32>(0u, 1u), 0).xy;
  let fourth: vec2<f32> = textureLoad(cover_source, at + 1u, 0).xy;

  textureStore(cover_level, id.xy, vec4<f32>(
    min(min(first.x, second.x), min(third.x, fourth.x)),
    max(max(first.y, second.y), max(third.y, fourth.y)),
    0.0,
    0.0,
  ));
}
