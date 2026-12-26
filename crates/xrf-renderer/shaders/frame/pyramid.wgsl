// Reduces a viewport's depth to a pyramid of the farthest depth under each texel, for occlusion tests, or of the
// nearest, for reflected rays to skip empty space. Depth is reversed, so the farthest is the smallest. A rain shadow
// map is reduced to a pyramid of both the lowest and the highest depth.
//
// A depth pyramid is reduced in tiles, as AMD's single-pass downsampler builds a mip chain. A workgroup covers one
// texel of a level: it reduces the 64x64 texels six levels below in workgroup memory and writes every level between.
// `cs_reduce_depth_tiles` fills the first `TILE_LEVELS` levels from the depth, and `cs_reduce_level_tiles` fills up to
// six more from the last, repeated down to a single texel. Workgroups of one dispatch share nothing, since WGSL's
// memory model would not order it.
//
// A texel reduces the 2x2 under it. The last texel of a level also takes the third row or column where the level below
// is odd; a farthest-depth pyramid is a power of two on each side and has none. The last tile on each side covers the
// rest of its level, up to 63 texels of its second level.

#import "generated/frame/pyramid"

override IS_NEAREST_REDUCTION: bool = false;

const TILE_LEVELS: u32 = 7u;
const TILE_ROW: u32 = 64u;
const TILE_THREADS: u32 = 256u;

// The current level's texels under the workgroup's tile, `TILE_ROW` per row.
var<workgroup> pyramid_tile: array<f32, 4096>;

// Returns the depth the pyramid keeps of two: the larger, nearest, or the smaller, farthest.
fn pyramid_reduce(first: f32, second: f32) -> f32 {
  return select(min(first, second), max(first, second), IS_NEAREST_REDUCTION);
}

// Returns the depth a reduction starts from, which any other replaces.
fn pyramid_start() -> f32 {
  return select(1.0, 0.0, IS_NEAREST_REDUCTION);
}

// Returns the size of a tile's `level`, where level 0 has size `base`.
fn tile_level_size(base: vec2<u32>, level: u32) -> vec2<u32> {
  return max(base >> vec2<u32>(level), vec2<u32>(1u));
}

// Returns the last tile level written from a level of size `base`: one per halving of its larger side, at most the
// tile's.
fn tile_last_level(base: vec2<u32>) -> u32 {
  return min(TILE_LEVELS - 1u, firstLeadingBit(max(base.x, base.y)));
}

// Returns the start and end of a tile's texels in `level`, for the tile at `top` of the last tile level. The last tile
// runs to the level's end.
fn tile_span(base: vec2<u32>, top: vec2<u32>, level: u32) -> array<vec2<u32>, 2> {
  let side: u32 = 1u << (TILE_LEVELS - 1u - level);
  let is_last: vec2<bool> = top == tile_level_size(base, TILE_LEVELS - 1u) - 1u;

  return array<vec2<u32>, 2>(top * side, select((top + 1u) * side, tile_level_size(base, level), is_last));
}

// Returns the start and end of the texels that texel `at` reduces in the level below: 2x2, or up to 3 on a side for the
// last texel over an odd size. Callers loop to three and skip what is past the end, so a compiler can unroll the loop
// and issue its loads together.
fn tile_under(at: vec2<u32>, size: vec2<u32>, below: vec2<u32>) -> array<vec2<u32>, 2> {
  let start: vec2<u32> = min(at * 2u, below - 1u);

  return array<vec2<u32>, 2>(start, select(at * 2u + 2u, below, at == size - 1u));
}

// Returns the depth kept by the first-level texel `at`. A nearest-depth pyramid's first level has the depth's own size.
// A farthest-depth pyramid's is a power of two on each side, no larger than the depth, so a texel touches at most three
// depth texels on a side, found by shifts. The loops stay rolled: unrolled inside the caller's, 81 guarded loads per
// texel cost more than they save.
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

// Reduces a tile's second level, held in `pyramid_tile`, into each next level up to `last`. A level is read whole
// before it is overwritten, so a thread holds up to four texels of the third level, which is at most 31 on a side. The
// loop has a constant bound and leaves early, so a compiler can unroll it and resolve each level's texture.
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

// Reduces the depth into the pyramid's first levels, one workgroup per texel of the last. The first two levels are
// built together, and the rest from the second.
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

// Reduces `source_level` into up to six levels above it, starting at `tile_level_1`, one workgroup per texel of the
// sixth. Tile levels past the pyramid's top are bound to a texel that nothing reads.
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

// Reduces a rain shadow map to its pyramid's first level at half size: the lowest and highest depth of each 2x2.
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

// Reduces a level of a rain shadow map's pyramid to the next at half size: the lowest and highest of each 2x2.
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
