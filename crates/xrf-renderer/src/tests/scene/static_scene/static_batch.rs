use xrf_renderer_contract::StaticLayout;

use crate::scene::static_scene::draw::static_batch::StaticBatch;
use crate::scene::static_scene::draw::static_class::StaticClass;
use crate::scene::static_scene::draw::static_material_type::StaticMaterialType;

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
