/// Header of the detail grid, the 24 bytes of `DetailHeader` (`Layers/xrRender/DetailFormat.h`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct EditableDetailHeader {
  /// `DETAIL_VERSION` once the tool has exported, otherwise its last value.
  pub version: u32,
  pub object_count: u32,
  /// Slot of the level's origin, and the grid's size in slots.
  pub offset_x: i32,
  pub offset_z: i32,
  pub size_x: u32,
  pub size_z: u32,
}
