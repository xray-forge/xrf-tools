use xrf_renderer_contract::StaticLayout;

use crate::feature::scene::statics::draw::static_draw_permutation::StaticDrawPermutation;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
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
fn lights_foliage_only_in_its_own_batch() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(
      permutation.has_foliage,
      batch.material_type == StaticMaterialType::Foliage,
      "{batch:?}"
    );
  }
}

#[test]
fn fills_a_self_lit_surface_only_in_the_batches_a_surface_may_light_itself_in() {
  for (batch, permutation) in list_permutations() {
    assert_eq!(
      permutation.has_emission,
      matches!(
        batch.material_type,
        StaticMaterialType::Standard | StaticMaterialType::Foliage
      ),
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
