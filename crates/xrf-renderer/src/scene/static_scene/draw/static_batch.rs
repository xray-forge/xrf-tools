use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// One indirect draw a frame: every visible cluster of one layout drawn with one class's blending and one material
/// type's shading. Only the combinations a surface can stand in are batches (`StaticMaterialType::is_drawn_in`), listed
/// by [`StaticBatch::ALL`]; [`StaticBatch::new`] makes one of them.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticBatch {
  pub layout: StaticLayout,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
}

impl StaticBatch {
  /// Every batch there is, in the order their draw lists are kept, which the cull reads a batch's class by
  /// (`DEFERRED_BATCH_COUNT`, `WATER_BATCH_END`): those drawn into the G-buffer first, each layout's in turn, then each
  /// other class's of every layout in `StaticClass` order, the water's first. Arranged from
  /// `StaticMaterialType::is_drawn_in`, so a new layout, class or type takes its place by that rule alone.
  pub(crate) const ALL: [Self; Self::COUNT] = Self::take_arranged();

  pub(crate) const COUNT: usize = Self::ARRANGED.1;

  /// Every combination of a layout, a class and a material type, drawn or not.
  const COMBINATIONS: usize = StaticLayout::COUNT * StaticClass::ALL.len() * StaticMaterialType::ALL.len();

  /// The batches in [`Self::ALL`]'s order at the head of room for every combination, and how many there are.
  const ARRANGED: ([Self; Self::COMBINATIONS], usize) = Self::arrange();

  /// Draw lists the cull fills a frame: one a batch, then one a layout and surface pass, in that order.
  pub(crate) const LIST_COUNT: usize = Self::COUNT + StaticLayout::COUNT * StaticSurfacePass::COUNT;

  /// Bytes one draw list's indirect arguments take.
  pub(crate) const ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;

  /// Each listed batch's index, by its layout, class and material type; [`Self::UNLISTED`] for a combination never
  /// drawn.
  const INDICES: [[[u8; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT] =
    Self::index_all();

  /// What [`Self::INDICES`] holds for a combination [`Self::ALL`] does not list.
  const UNLISTED: u8 = u8::MAX;

  const fn of(layout: StaticLayout, class: StaticClass, material_type: StaticMaterialType) -> Self {
    Self {
      layout,
      class,
      material_type,
    }
  }

  const fn arrange() -> ([Self; Self::COMBINATIONS], usize) {
    let mut batches: [Self; Self::COMBINATIONS] =
      [Self::of(StaticLayout::Baked, StaticClass::Opaque, StaticMaterialType::Standard); Self::COMBINATIONS];
    let mut count: usize = 0;
    let mut layout: usize = 0;

    while layout < StaticLayout::COUNT {
      let mut class: usize = 0;

      while class < StaticClass::ALL.len() {
        if StaticClass::ALL[class].is_deferred() {
          count = Self::arrange_types(&mut batches, count, StaticLayout::ALL[layout], StaticClass::ALL[class]);
        }

        class += 1;
      }

      layout += 1;
    }

    let mut class: usize = 0;

    while class < StaticClass::ALL.len() {
      if !StaticClass::ALL[class].is_deferred() {
        let mut layout: usize = 0;

        while layout < StaticLayout::COUNT {
          count = Self::arrange_types(&mut batches, count, StaticLayout::ALL[layout], StaticClass::ALL[class]);
          layout += 1;
        }
      }

      class += 1;
    }

    // A batch's index is held in a byte, the last value of which marks a combination not drawn.
    assert!(count < Self::UNLISTED as usize, "more batches than a byte indexes");

    (batches, count)
  }

  /// Appends to `batches`, past its first `count`, each material type drawn in `class` on `layout`; answers the new
  /// count.
  const fn arrange_types(
    batches: &mut [Self; Self::COMBINATIONS],
    mut count: usize,
    layout: StaticLayout,
    class: StaticClass,
  ) -> usize {
    let mut material_type: usize = 0;

    while material_type < StaticMaterialType::ALL.len() {
      if StaticMaterialType::ALL[material_type].is_drawn_in(layout, class) {
        batches[count] = Self::of(layout, class, StaticMaterialType::ALL[material_type]);
        count += 1;
      }

      material_type += 1;
    }

    count
  }

  const fn take_arranged() -> [Self; Self::COUNT] {
    let mut all: [Self; Self::COUNT] =
      [Self::of(StaticLayout::Baked, StaticClass::Opaque, StaticMaterialType::Standard); Self::COUNT];
    let mut index: usize = 0;

    while index < Self::COUNT {
      all[index] = Self::ARRANGED.0[index];
      index += 1;
    }

    all
  }

  const fn index_all() -> [[[u8; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT] {
    let mut indices = [[[Self::UNLISTED; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT];
    let mut index: usize = 0;

    while index < Self::ALL.len() {
      let batch: Self = Self::ALL[index];

      indices[batch.layout.get_index()][batch.class.get_index()][batch.material_type.get_index()] = index as u8;
      index += 1;
    }

    indices
  }

  /// The batch drawing `class` on `layout` with `material_type`'s shading; with the standard shading where no batch
  /// draws that type there (`StaticMaterialType::is_drawn_in`): a terrain's blender on a mesh other than the level's
  /// own geometry, which then shows its base without its layers.
  pub(crate) fn new(layout: StaticLayout, class: StaticClass, material_type: StaticMaterialType) -> Self {
    if material_type.is_drawn_in(layout, class) {
      return Self::of(layout, class, material_type);
    }

    log::warn!("No {layout:?} {class:?} batch shades a {material_type:?} surface; it is drawn as a standard one");

    Self::of(layout, class, StaticMaterialType::Standard)
  }

  /// Where a draw list's indirect arguments start, by its number.
  pub(crate) fn get_list_args_offset(list: u32) -> u64 {
    u64::from(list) * Self::ARGS_BYTES
  }

  /// Where the batch's own draw list's indirect arguments start.
  pub(crate) fn get_args_offset(self) -> u64 {
    Self::get_list_args_offset(self.get_index())
  }

  /// Its place in [`Self::ALL`], which its draw list is kept at.
  pub(crate) fn get_index(self) -> u32 {
    let index: u8 = Self::INDICES[self.layout.get_index()][self.class.get_index()][self.material_type.get_index()];

    assert!(
      index != Self::UNLISTED,
      "{self:?} is not a batch StaticBatch::ALL lists"
    );

    u32::from(index)
  }

  /// The draw list of a layout's surfaces taking part in a pass, after every batch's.
  pub(crate) fn get_pass_list(layout: StaticLayout, pass: StaticSurfacePass) -> u32 {
    (Self::COUNT + layout.get_index() * StaticSurfacePass::COUNT + pass.get_index()) as u32
  }

  /// Every draw list a slot of this batch is appended to: its own, then each pass's its surface takes part in.
  pub(crate) fn list_draw_lists(self, passes: u32) -> impl Iterator<Item = usize> {
    std::iter::once(self.get_index() as usize).chain(
      StaticSurfacePass::ALL
        .into_iter()
        .filter(move |pass| passes & (1 << pass.get_index()) != 0)
        .map(move |pass| Self::get_pass_list(self.layout, pass) as usize),
    )
  }

  /// Every batch, in the order their draw lists are kept.
  pub(crate) fn list() -> impl Iterator<Item = Self> {
    Self::ALL.into_iter()
  }

  /// The batches drawn into the G-buffer and into shadows, ahead of every other.
  pub(crate) fn list_deferred() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class.is_deferred())
  }

  /// The batches the water pass draws, right after the deferred ones.
  pub(crate) fn list_water() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Water)
  }

  /// The batches the translucency pass draws over the lit frame in the cull's order; the sorted ones it draws from the
  /// view's list.
  pub(crate) fn list_translucent() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Translucent)
  }

  /// The batches the translucency pass lays into the G-buffer's albedo.
  pub(crate) fn list_wallmarks() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Wallmark)
  }
}
