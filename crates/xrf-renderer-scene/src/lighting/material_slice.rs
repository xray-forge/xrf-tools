/// Divisor of a material before the G-buffer keeps 5 bits of it.
const PACKED_RANGE: f32 = 1.333_333_3;

/// Steps of a packed material over its range.
const PACKED_STEPS: f32 = 31.0;

/// Returns the slice of the material table for a texture's material, rounded as the G-buffer stores it.
pub fn material_slice(material: f32) -> f32 {
  // A material of five or more is a slice of its own and stays unchanged.
  let value: f32 = if material < 5.0 {
    (material + 0.5) / 4.0
  } else {
    material
  };
  let packed: u32 = ((value / PACKED_RANGE) * PACKED_STEPS) as u32 & 31;

  packed as f32 / PACKED_STEPS * PACKED_RANGE
}
