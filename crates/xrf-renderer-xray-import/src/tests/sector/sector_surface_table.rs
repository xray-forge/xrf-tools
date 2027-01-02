use xray_level::LevelShadersChunk;
use xrf_renderer_contract::{StaticSectorImpostorSurface, StaticSectorSurface};

use crate::sector::sector_surface_table::SectorSurfaceTable;
use crate::tests::sector::level_fixtures::new_shaders;

#[test]
fn test_names_the_lightmaps_of_a_surface_by_their_slots_and_prefixes() {
  for (entry, lightmap, hemi) in [
    ("default/stone,lmap#1_1,lmap#1_2", Some("lmap#1_1"), Some("lmap#1_2")),
    ("default/stone,detail", None, None),
    ("default/stone", None, None),
  ] {
    let table: LevelShadersChunk = new_shaders(&["", entry]);

    assert_eq!(
      SectorSurfaceTable::of(Some(&table)).get(1),
      StaticSectorSurface {
        material: 1,
        sky_visibility: hemi.map(str::to_owned),
        lightmap: lightmap.map(str::to_owned),
      },
      "{entry}"
    );
  }
}

#[test]
fn test_names_the_normals_of_an_impostor_after_its_atlas() {
  let table: LevelShadersChunk = new_shaders(&["", "details\\lod/level_lods"]);
  let surfaces: SectorSurfaceTable<'_> = SectorSurfaceTable::of(Some(&table));

  assert_eq!(
    surfaces.get_impostor(1),
    StaticSectorImpostorSurface {
      id: 1,
      base_texture: Some("level_lods".to_owned()),
      normal_texture: Some("level_lods_nm".to_owned()),
    }
  );
  assert_eq!(
    surfaces.get_impostor(9),
    StaticSectorImpostorSurface {
      id: 9,
      ..StaticSectorImpostorSurface::default()
    },
    "no textures past the table"
  );
}
