use xrf_renderer_contract::StaticLayout;

use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

/// Each deferred batch's permutation.
fn list_permutations() -> impl Iterator<Item = (StaticBatch, StaticDrawPermutation)> {
  StaticBatch::list_deferred().map(|batch| (batch, StaticDrawPermutation::DEFAULT.with_batch(batch)))
}

#[test]
fn marches_a_height_only_in_the_parallax_batches() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(
      permutation.has_parallax,
      batch.material_type == StaticMaterialType::Parallax,
      "{batch:?}"
    );
  }
}

#[test]
fn lights_foliage_only_in_a_trees_cut_out_batches() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(
      permutation.has_foliage,
      batch.layout == StaticLayout::Tree && batch.class == StaticClass::CutOut,
      "{batch:?}"
    );
  }
}

#[test]
fn fills_a_self_lit_surface_only_in_the_standard_material_types_batches() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(
      permutation.has_emission,
      batch.material_type == StaticMaterialType::Standard,
      "{batch:?}"
    );
  }
}

#[test]
fn reads_a_lightmap_in_every_batch_but_a_models() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(permutation.has_hemi, batch.layout != StaticLayout::Model, "{batch:?}");
  }
}
