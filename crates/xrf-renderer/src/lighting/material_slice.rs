/// Divisor that `gbuf_pack_hemi_mtl` applies to a material before it keeps 5 bits.
const PACKED_RANGE: f32 = 1.333_333_3;

/// Steps of a packed material over its range.
const PACKED_STEPS: f32 = 31.0;

/// Returns the slice of the material table for a texture's material, with the rounding of the DX10 engines' G-buffer.
pub(crate) fn material_slice(material: f32) -> f32 {
  // `apply_lmaterial`: the extended engine passes a material of five or more unchanged.
  let value: f32 = if material < 5.0 {
    (material + 0.5) / 4.0
  } else {
    material
  };
  let packed: u32 = ((value / PACKED_RANGE) * PACKED_STEPS) as u32 & 31;

  packed as f32 / PACKED_STEPS * PACKED_RANGE
}
