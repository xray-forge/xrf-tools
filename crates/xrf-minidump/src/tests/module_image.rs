use crate::module::ModuleImage;

#[test]
fn drops_the_functions_of_a_damaged_table_that_the_unwinder_would_panic_on() {
  let table = |rows: &[(u32, u32)]| -> Vec<u8> {
    rows
      .iter()
      .flat_map(|&(start, end)| [start, end, 0x9000])
      .flat_map(u32::to_le_bytes)
      .collect()
  };
  let base: u64 = 0x1_4000_0000;

  assert_eq!(
    ModuleImage::keep_whole_functions(
      &table(&[
        (0x0800, 0x1100),
        (0x1000, 0x1080),
        (0x1080, 0x1080),
        (0x1100, 0x10F0),
        (0x1F00, 0x2000),
        (0x1F80, 0x2001),
        (0x3000, 0x3010),
      ]),
      base,
      base + 0x1000..base + 0x2000
    ),
    table(&[(0x1000, 0x1080), (0x1F00, 0x2000), (0x3000, 0x3010)])
  );
}
