use xrf_renderer_contract::VertexLayout;

use crate::feature::lighting::shadows::shadow_casters::ShadowCasters;
use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;
use crate::scene::static_scene::surface::static_surface_use::StaticSurfaceUse;

#[test]
fn keeps_each_batchs_draw_list_at_its_place_among_every_batch() {
  for (index, batch) in StaticBatch::list().enumerate() {
    assert_eq!(batch.get_index() as usize, index, "{batch:?}");
    assert_eq!(
      StaticBatch::new(batch.layout, batch.class, batch.material_type).with_sway(batch.is_swaying),
      batch
    );
  }
}

#[test]
fn lists_every_combination_a_surface_can_stand_in_once() {
  for layout in VertexLayout::ALL {
    for class in StaticClass::ALL {
      for material_type in StaticMaterialType::ALL {
        let listed: Vec<bool> = StaticBatch::list()
          .filter(|batch| (batch.layout, batch.class, batch.material_type) == (layout, class, material_type))
          .map(|batch| batch.is_swaying)
          .collect();
        let expected: &[bool] = match (layout, class, material_type) {
          _ if !material_type.is_drawn_in(layout, class) => &[],
          (.., StaticMaterialType::Foliage) => &[true],
          (VertexLayout::Tree, StaticClass::Opaque, _) => &[false, true],
          _ => &[false],
        };

        assert_eq!(listed, expected, "{layout:?} {class:?} {material_type:?}");
      }
    }
  }
}

#[test]
fn draws_a_parallax_surface_by_its_own_batch_in_every_layout_and_deferred_class() {
  for layout in VertexLayout::ALL {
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
      VertexLayout::Baked,
      StaticClass::Opaque,
      StaticMaterialType::Terrain
    )]
  );
  assert_eq!(
    StaticBatch::new(VertexLayout::Model, StaticClass::Opaque, StaticMaterialType::Terrain),
    StaticBatch::new(VertexLayout::Model, StaticClass::Opaque, StaticMaterialType::Standard),
    "a terrain shader on a model is drawn as a standard surface"
  );
}

// A swaying tree casts into the shadows' foliage layer whole, its trunk with its leaves, while a wreck stored as a tree
// and a fence stand still and cast a full shadow.
#[test]
fn casts_a_swaying_tree_whole_apart_from_what_stands_still() {
  let dress = |class: StaticClass, material_type: StaticMaterialType, is_still: bool, layout: VertexLayout| {
    StaticSurfaceUse {
      surface: 0,
      class,
      material_type,
      is_still,
      passes: 0,
    }
    .get_batch(layout)
  };
  let (standard, parallax): (StaticMaterialType, StaticMaterialType) =
    (StaticMaterialType::Standard, StaticMaterialType::Parallax);

  for (batch, material_type, is_swaying) in [
    (
      dress(StaticClass::CutOut, standard, false, VertexLayout::Tree),
      StaticMaterialType::Foliage,
      true,
    ),
    (
      dress(StaticClass::CutOut, parallax, false, VertexLayout::Tree),
      StaticMaterialType::Foliage,
      true,
    ),
    (
      dress(StaticClass::Opaque, standard, false, VertexLayout::Tree),
      standard,
      true,
    ),
    (
      dress(StaticClass::Opaque, parallax, false, VertexLayout::Tree),
      parallax,
      true,
    ),
    (
      dress(StaticClass::Opaque, standard, true, VertexLayout::Tree),
      standard,
      false,
    ),
    (
      dress(StaticClass::CutOut, standard, true, VertexLayout::Tree),
      standard,
      false,
    ),
    (
      dress(StaticClass::CutOut, standard, false, VertexLayout::Baked),
      standard,
      false,
    ),
    (
      dress(StaticClass::Opaque, standard, false, VertexLayout::Model),
      standard,
      false,
    ),
    (
      dress(StaticClass::Water, standard, false, VertexLayout::Tree),
      standard,
      false,
    ),
  ] {
    assert_eq!(
      (batch.material_type, batch.is_swaying),
      (material_type, is_swaying),
      "{batch:?}"
    );
    assert_eq!(ShadowCasters::Swaying.has(batch), is_swaying, "{batch:?}");
    assert_eq!(ShadowCasters::Static.has(batch), !is_swaying, "{batch:?}");
  }
}
