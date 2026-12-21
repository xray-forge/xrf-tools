use xrf_renderer_contract::StaticLayout;

use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;

#[test]
fn keeps_each_batchs_draw_list_at_its_place_among_every_batch() {
  for (index, batch) in StaticBatch::list().enumerate() {
    assert_eq!(batch.get_index() as usize, index, "{batch:?}");
    assert_eq!(StaticBatch::new(batch.layout, batch.class, batch.material_type), batch);
  }
}

#[test]
fn lists_every_combination_a_surface_can_stand_in_once() {
  for layout in StaticLayout::ALL {
    for class in StaticClass::ALL {
      for material_type in StaticMaterialType::ALL {
        let listed: usize = StaticBatch::list()
          .filter(|batch| (batch.layout, batch.class, batch.material_type) == (layout, class, material_type))
          .count();

        assert_eq!(
          listed,
          usize::from(material_type.is_drawn_in(layout, class)),
          "{layout:?} {class:?} {material_type:?}"
        );
      }
    }
  }
}

#[test]
fn draws_a_parallax_surface_by_its_own_batch_in_every_layout_and_deferred_class() {
  for layout in StaticLayout::ALL {
    for class in StaticClass::ALL {
      assert_eq!(
        StaticBatch::new(layout, class, StaticMaterialType::Parallax).material_type,
        if class.is_deferred() {
          StaticMaterialType::Parallax
        } else {
          StaticMaterialType::Standard
        },
        "{layout:?} {class:?}"
      );
    }
  }
}

#[test]
fn draws_a_terrain_by_its_own_batch_on_the_levels_geometry_alone() {
  let terrains: Vec<StaticBatch> = StaticBatch::list()
    .filter(|batch| batch.material_type == StaticMaterialType::Terrain)
    .collect();

  assert_eq!(
    terrains,
    [StaticBatch::new(
      StaticLayout::Baked,
      StaticClass::Opaque,
      StaticMaterialType::Terrain
    )]
  );
  assert_eq!(
    StaticBatch::new(StaticLayout::Model, StaticClass::Opaque, StaticMaterialType::Terrain),
    StaticBatch::new(StaticLayout::Model, StaticClass::Opaque, StaticMaterialType::Standard),
    "a terrain shader on a model is drawn as a standard surface"
  );
}

// A swaying tree's cut-out leaves stand in a batch of their own, which a shadow map keeping foliage apart draws alone;
// a wreck stored as a tree, a trunk and a fence stay among what shades whole.
#[test]
fn draws_a_swaying_trees_cut_outs_as_foliage_and_nothing_else() {
  let dress = |class: StaticClass, is_still: bool, layout: StaticLayout| -> StaticBatch {
    let dressed: StaticSurfaceUse = StaticSurfaceUse {
      surface: 0,
      class,
      material_type: StaticMaterialType::Standard,
      is_still,
      passes: 0,
    };

    StaticBatch::new(layout, class, dressed.get_material_type(layout))
  };
  let leaves: StaticBatch = dress(StaticClass::CutOut, false, StaticLayout::Tree);

  assert_eq!(leaves.material_type, StaticMaterialType::Foliage);
  assert!(ShadowCasters::Foliage.has(leaves) && ShadowCasters::Swaying.has(leaves) && ShadowCasters::All.has(leaves));
  assert!(!ShadowCasters::Solid.has(leaves) && !ShadowCasters::SwayingSolid.has(leaves));

  for (solid, is_tree) in [
    (dress(StaticClass::CutOut, true, StaticLayout::Tree), true),
    (dress(StaticClass::Opaque, false, StaticLayout::Tree), true),
    (dress(StaticClass::CutOut, false, StaticLayout::Baked), false),
  ] {
    assert_eq!(solid.material_type, StaticMaterialType::Standard, "{solid:?}");
    assert!(
      !ShadowCasters::Foliage.has(solid) && ShadowCasters::Solid.has(solid),
      "{solid:?}"
    );
    assert_eq!(ShadowCasters::SwayingSolid.has(solid), is_tree, "{solid:?}");
  }
}
