use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::static_surface_pass::StaticSurfacePass;

/// One indirect draw a frame: every visible cluster of one layout, blending class, material type and mobility.
///
/// Only combinations a surface can have are batches, listed by [`StaticBatch::ALL`].
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub(crate) struct StaticBatch {
  pub layout: StaticLayout,
  pub class: StaticClass,
  pub material_type: StaticMaterialType,
  /// Whether the wind sways it: a tree's trunk, branches and leaves, not a wreck stored as a tree.
  pub is_swaying: bool,
}

impl StaticBatch {
  /// Every batch, in draw list order.
  ///
  /// The batches drawn into the G-buffer come first, layout by layout with the swaying ones last in theirs, then each
  /// other class over all layouts in `StaticClass` order, starting with water. The cull reads a batch's class and
  /// mobility from this order (`DEFERRED_BATCH_COUNT`, `WATER_BATCH_END`, `SWAYING_BATCH_START`, `SWAYING_BATCH_END`).
  pub(crate) const ALL: [Self; Self::COUNT] = Self::take_arranged();

  pub(crate) const COUNT: usize = Self::ARRANGED.1;

  /// Number of combinations of layout, class, material type and mobility, drawn or not.
  const COMBINATIONS: usize = StaticLayout::COUNT * StaticClass::ALL.len() * StaticMaterialType::ALL.len() * 2;

  /// The batches in [`Self::ALL`]'s order, padded to every combination, with their count.
  const ARRANGED: ([Self; Self::COMBINATIONS], usize) = Self::arrange();

  /// Draw lists the cull fills a frame: one a batch, then one a layout and surface pass.
  pub(crate) const LIST_COUNT: usize = Self::COUNT + StaticLayout::COUNT * StaticSurfacePass::COUNT;

  /// Size of one draw list's indirect arguments in bytes.
  pub(crate) const ARGS_BYTES: u64 = size_of::<wgpu::util::DrawIndirectArgs>() as u64;

  /// Batch index by layout, class, material type and mobility, or [`Self::UNLISTED`] for a combination never drawn.
  const INDICES: [[[[u8; 2]; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT] =
    Self::index_all();

  /// Value in [`Self::INDICES`] of a combination [`Self::ALL`] does not list.
  const UNLISTED: u8 = u8::MAX;

  /// Batch that pads the arrays the lists are built in.
  const PADDING: Self = Self {
    layout: StaticLayout::Baked,
    class: StaticClass::Opaque,
    material_type: StaticMaterialType::Standard,
    is_swaying: false,
  };

  /// Returns whether a surface can have this combination.
  ///
  /// Only a tree's deferred surfaces sway, and its cut-out ones are foliage exactly when they do.
  const fn is_drawn(self) -> bool {
    let is_foliage: bool = matches!(self.material_type, StaticMaterialType::Foliage);

    self.material_type.is_drawn_in(self.layout, self.class)
      && if self.is_swaying {
        matches!(self.layout, StaticLayout::Tree) && (matches!(self.class, StaticClass::Opaque) || is_foliage)
      } else {
        !is_foliage
      }
  }

  const fn arrange() -> ([Self; Self::COMBINATIONS], usize) {
    let mut batches: [Self; Self::COMBINATIONS] = [Self::PADDING; Self::COMBINATIONS];
    let mut count: usize = 0;
    let mut layout: usize = 0;

    while layout < StaticLayout::COUNT {
      count = Self::arrange_deferred(&mut batches, count, StaticLayout::ALL[layout], false);
      count = Self::arrange_deferred(&mut batches, count, StaticLayout::ALL[layout], true);
      layout += 1;
    }

    let mut class: usize = 0;

    while class < StaticClass::ALL.len() {
      if !StaticClass::ALL[class].is_deferred() {
        let mut layout: usize = 0;

        while layout < StaticLayout::COUNT {
          count = Self::arrange_types(
            &mut batches,
            count,
            StaticLayout::ALL[layout],
            StaticClass::ALL[class],
            false,
          );
          layout += 1;
        }
      }

      class += 1;
    }

    // A batch's index is a byte, whose last value marks a combination not drawn.
    assert!(count < Self::UNLISTED as usize, "more batches than a byte indexes");

    (batches, count)
  }

  /// Appends the batches drawn into the G-buffer on `layout`, swaying or not, after the first `count`, and returns the
  /// new count.
  const fn arrange_deferred(
    batches: &mut [Self; Self::COMBINATIONS],
    mut count: usize,
    layout: StaticLayout,
    is_swaying: bool,
  ) -> usize {
    let mut class: usize = 0;

    while class < StaticClass::ALL.len() {
      if StaticClass::ALL[class].is_deferred() {
        count = Self::arrange_types(batches, count, layout, StaticClass::ALL[class], is_swaying);
      }

      class += 1;
    }

    count
  }

  /// Appends each material type drawn in `class` on `layout`, swaying or not, after the first `count`, and returns the
  /// new count.
  const fn arrange_types(
    batches: &mut [Self; Self::COMBINATIONS],
    mut count: usize,
    layout: StaticLayout,
    class: StaticClass,
    is_swaying: bool,
  ) -> usize {
    let mut material_type: usize = 0;

    while material_type < StaticMaterialType::ALL.len() {
      let batch: Self = Self {
        layout,
        class,
        material_type: StaticMaterialType::ALL[material_type],
        is_swaying,
      };

      if batch.is_drawn() {
        batches[count] = batch;
        count += 1;
      }

      material_type += 1;
    }

    count
  }

  const fn take_arranged() -> [Self; Self::COUNT] {
    let mut all: [Self; Self::COUNT] = [Self::PADDING; Self::COUNT];
    let mut index: usize = 0;

    while index < Self::COUNT {
      all[index] = Self::ARRANGED.0[index];
      index += 1;
    }

    all
  }

  const fn index_all() -> [[[[u8; 2]; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT] {
    let mut indices =
      [[[[Self::UNLISTED; 2]; StaticMaterialType::ALL.len()]; StaticClass::ALL.len()]; StaticLayout::COUNT];
    let mut index: usize = 0;

    while index < Self::ALL.len() {
      let batch: Self = Self::ALL[index];

      indices[batch.layout.get_index()][batch.class.get_index()][batch.material_type.get_index()]
        [batch.is_swaying as usize] = index as u8;
      index += 1;
    }

    indices
  }

  /// Returns the batch of `class` on `layout` with `material_type`'s shading, or with the standard shading where
  /// that type is not drawn (`StaticMaterialType::is_drawn_in`).
  ///
  /// For example, a terrain blender on a mesh that is not the level's own geometry shows its base without its layers.
  pub(crate) fn new(layout: StaticLayout, class: StaticClass, material_type: StaticMaterialType) -> Self {
    let batch: Self = Self {
      layout,
      class,
      material_type,
      is_swaying: matches!(material_type, StaticMaterialType::Foliage),
    };

    if batch.is_drawn() {
      return batch;
    }

    log::warn!("No {layout:?} {class:?} batch shades a {material_type:?} surface; it is drawn as a standard one");

    Self {
      material_type: StaticMaterialType::Standard,
      is_swaying: false,
      ..batch
    }
  }

  /// Returns the batch as swaying when `is_swaying`, or unchanged where nothing of its kind sways.
  pub(crate) fn with_sway(self, is_swaying: bool) -> Self {
    let swayed: Self = Self { is_swaying, ..self };

    if swayed.is_drawn() { swayed } else { self }
  }

  /// Returns the byte offset of a draw list's indirect arguments, by the list's index.
  pub(crate) fn get_list_args_offset(list: u32) -> u64 {
    u64::from(list) * Self::ARGS_BYTES
  }

  /// Returns the byte offset of the indirect arguments of the batch's own draw list.
  pub(crate) fn get_args_offset(self) -> u64 {
    Self::get_list_args_offset(self.get_index())
  }

  /// Returns the batch's index in [`Self::ALL`], which is also its draw list's.
  pub(crate) fn get_index(self) -> u32 {
    let index: u8 = Self::INDICES[self.layout.get_index()][self.class.get_index()][self.material_type.get_index()]
      [usize::from(self.is_swaying)];

    assert!(
      index != Self::UNLISTED,
      "{self:?} is not a batch StaticBatch::ALL lists"
    );

    u32::from(index)
  }

  /// Returns the draw list index of a surface pass on a layout; these lists follow the batches' own.
  pub(crate) fn get_pass_list(layout: StaticLayout, pass: StaticSurfacePass) -> u32 {
    (Self::COUNT + layout.get_index() * StaticSurfacePass::COUNT + pass.get_index()) as u32
  }

  /// Returns every draw list a slot of this batch is appended to: its own, then those of its surface `passes`.
  pub(crate) fn list_draw_lists(self, passes: u32) -> impl Iterator<Item = usize> {
    std::iter::once(self.get_index() as usize).chain(
      StaticSurfacePass::ALL
        .into_iter()
        .filter(move |pass| passes & (1 << pass.get_index()) != 0)
        .map(move |pass| Self::get_pass_list(self.layout, pass) as usize),
    )
  }

  /// Returns every batch, in draw list order.
  pub(crate) fn list() -> impl Iterator<Item = Self> {
    Self::ALL.into_iter()
  }

  /// Returns the batches drawn into the G-buffer and into shadows, which come first.
  pub(crate) fn list_deferred() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class.is_deferred())
  }

  /// Returns the batches of the water pass, right after the deferred ones.
  pub(crate) fn list_water() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Water)
  }

  /// Returns the batches the translucency pass draws over the lit frame in the cull's order, without the sorted ones,
  /// which it draws from the view's list.
  pub(crate) fn list_translucent() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Translucent)
  }

  /// Returns the batches the translucency pass draws into the G-buffer's albedo.
  pub(crate) fn list_wallmarks() -> impl Iterator<Item = Self> {
    Self::list().filter(|batch| batch.class == StaticClass::Wallmark)
  }
}
