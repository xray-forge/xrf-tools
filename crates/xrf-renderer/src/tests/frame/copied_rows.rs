use crate::frame::readback::copied_rows::CopiedRows;

/// A copy of `texels`, two a row, its rows padded with bytes no reader may take.
fn copy(rows: CopiedRows, texels: &[[u8; 4]]) -> Vec<u8> {
  texels
    .as_chunks::<2>()
    .0
    .iter()
    .flat_map(|row| {
      let mut line: Vec<u8> = row.as_flattened().to_vec();

      line.resize(rows.get_stride() as usize, 0xAA);

      line
    })
    .collect()
}

#[test]
fn reads_the_texels_past_their_rows_padding_and_a_picture_opaque_and_red_first() {
  let rows: CopiedRows = CopiedRows::new((2, 2));
  let copied: Vec<u8> = copy(rows, &[[1, 2, 3, 0], [4, 5, 6, 7], [8, 9, 10, 11], [12, 13, 14, 255]]);

  assert_eq!(
    rows.read(&copied),
    [1, 2, 3, 0, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 255]
  );
  assert_eq!(rows.read_alpha(&copied), [0, 7, 11, 255]);
  assert_eq!(
    rows.read_opaque(&copied, wgpu::TextureFormat::Rgba8Unorm),
    [1, 2, 3, 255, 4, 5, 6, 255, 8, 9, 10, 255, 12, 13, 14, 255]
  );
  assert_eq!(
    rows.read_opaque(&copied, wgpu::TextureFormat::Bgra8Unorm),
    [3, 2, 1, 255, 6, 5, 4, 255, 10, 9, 8, 255, 14, 13, 12, 255]
  );
}

#[test]
fn reads_rows_that_carry_no_padding_as_one_copy() {
  // 64 texels make a row of 256 bytes, what copies align to.
  let rows: CopiedRows = CopiedRows::new((64, 2));
  let copied: Vec<u8> = (0..rows.get_stride() * 2).map(|byte| byte as u8).collect();

  assert_eq!(rows.get_stride(), 64 * 4);
  assert_eq!(rows.read(&copied), copied);
}

#[test]
fn covers_a_picture_where_anything_stands_before_the_far_plane() {
  let rows: CopiedRows = CopiedRows::new((2, 2));
  let depth: Vec<u8> = copy(rows, &[0.0_f32, 1.0, 1e-6, 0.0].map(f32::to_le_bytes));
  let mut pixels: Vec<u8> = [[1, 2, 3, 255]; 4].as_flattened().to_vec();

  rows.write_coverage(&depth, &mut pixels);

  assert_eq!(pixels, [1, 2, 3, 0, 1, 2, 3, 255, 1, 2, 3, 255, 1, 2, 3, 0]);
}
