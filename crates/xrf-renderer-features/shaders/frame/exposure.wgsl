#import "common/lighting"

// `phase_luminance`: measures the frame's high part in 64x64 cells, then adapts the tonemap scale towards the middle
// grey for the next frame, as the engine's `s_tonemap`.

// The high part (`rt_Generic_1`): the scaled colour over `def_hdr`, the bloom's source.
#import "generated/frame/exposure"

const CELLS: u32 = 64u;
const CELL_SAMPLES: u32 = 4u;
const REDUCE: u32 = 256u;

var<workgroup> partial: array<f32, 256>;

// `bloom_luminance_1`: writes each cell's luminance as the bloom build holds it before its blur: twice the high part,
// clamped to 1 by its 8 bits, times `def_hdr`.
@compute @workgroup_size(64)
fn cs_measure(@builtin(global_invocation_id) id: vec3<u32>) {
  let index: u32 = id.x;

  if (index >= CELLS * CELLS) {
    return;
  }

  let size: vec2<f32> = vec2<f32>(textureDimensions(high));
  let cell: vec2<f32> = vec2<f32>(f32(index % CELLS), f32(index / CELLS));
  var total: f32 = 0.0;

  for (var sample: u32 = 0u; sample < CELL_SAMPLES * CELL_SAMPLES; sample++) {
    let offset: vec2<f32> = (vec2<f32>(f32(sample % CELL_SAMPLES), f32(sample / CELL_SAMPLES)) + 0.5)
      / f32(CELL_SAMPLES);
    let at: vec2<i32> = vec2<i32>((cell + offset) / f32(CELLS) * size);

    total += engine_metered(textureLoad(high, at, 0).rgb);
  }

  state.cells[index] = total / f32(CELL_SAMPLES * CELL_SAMPLES);
}

// `bloom_luminance_3`: averages the cells and moves the scale towards the one that brings them to the middle grey,
// clamped from 1/128 to 20 as the engine intends. A view that starts over takes the settled scale at once. The scale
// this frame's tonemap used is kept in `used`, for undoing it when the next frame reads this frame's colour.
@compute @workgroup_size(256)
fn cs_adapt(@builtin(local_invocation_index) index: u32) {
  var total: f32 = 0.0;

  for (var cell: u32 = index; cell < CELLS * CELLS; cell += REDUCE) {
    total += state.cells[cell];
  }

  partial[index] = total;
  workgroupBarrier();

  for (var stride: u32 = REDUCE / 2u; stride > 0u; stride /= 2u) {
    if (index < stride) {
      partial[index] += partial[index + stride];
    }

    workgroupBarrier();
  }

  if (index == 0u) {
    let luminance: f32 = partial[0] / f32(CELLS * CELLS);
    var scale: f32 = params.target_gray / (luminance * params.weight + params.floor_luminance);

    if (params.snap > 0.5) {
      scale = engine_settled_scale(
        luminance, state.adapted, params.target_gray, params.weight, params.floor_luminance,
      );
    }

    state.used = state.adapted;
    state.adapted = clamp(mix(state.adapted, scale, params.blend), 1.0 / 128.0, 20.0);
  }
}
