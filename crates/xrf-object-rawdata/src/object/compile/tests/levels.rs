use xrf_editable_object::EditableObjectFile;
use xrf_error::XrfResult;
use xrf_ogf::{OgfFile, OgfModelType, OgfSlideWindow};

use crate::object::compile::tests::ogf::compile;
use crate::object::decompile::geometry::source::ogf_corner::OgfCorner;
use crate::object::decompile::geometry::source::ogf_surface::OgfSurface;
use crate::object::decompile::object_decompiler::ObjectDecompiler;
use crate::object::decompile::tests::fixtures::{
  UP, assemble, assemble_static, chain, corner, object, static_object, surface, unweighted, with_uv,
};

/// Quads along each side of a sheet, two faces each.
const QUADS: usize = 8;

/// A flat sheet of unit quads from `x`, its texture a tile across.
fn sheet(x: f32) -> Vec<[OgfCorner; 3]> {
  let at = |column: usize, row: usize| {
    let (column, row) = (column as f32, row as f32);

    with_uv(
      corner([x + column, 0.0, row], UP),
      [column / QUADS as f32, row / QUADS as f32],
    )
  };

  (0..QUADS * QUADS)
    .flat_map(|quad| {
      let (column, row) = (quad % QUADS, quad / QUADS);
      let [a, b, c, d] = [
        at(column, row),
        at(column + 1, row),
        at(column + 1, row + 1),
        at(column, row + 1),
      ];

      [[a, b, c], [a, c, d]]
    })
    .collect()
}

fn unweighted_sheet(x: f32) -> Vec<[OgfCorner; 3]> {
  sheet(x).into_iter().map(|face| face.map(unweighted)).collect()
}

fn progressive(object: EditableObjectFile) -> EditableObjectFile {
  EditableObjectFile {
    flags: object.flags | EditableObjectFile::PROGRESSIVE_FLAG,
    ..object
  }
}

fn windows(visual: &OgfFile) -> &[OgfSlideWindow] {
  &visual.swi_data.as_ref().expect("Expect sliding windows").windows
}

#[test]
fn writes_a_progressive_skeletons_child_whole_and_from_coarser_levels() -> XrfResult {
  let whole: EditableObjectFile = object(assemble(&[surface(sheet(0.0))])?, chain());
  let file: OgfFile = compile(&progressive(whole.clone()))?;
  let child: &OgfFile = &file.children.as_ref().expect("Expect children").nested[0];
  let faces: Vec<(u32, u16)> = windows(child)
    .iter()
    .map(|window| (window.offset, window.num_tris))
    .collect();

  assert!(file.residue.is_none(), "{:?}", file.residue);
  assert_eq!(child.header.model_type, OgfModelType::SkeletonGeomdefPm.to_raw());
  // A flat sheet is two faces at any distance, so every coarser level draws one run.
  assert_eq!(faces, [(0, 128), (384, 2), (384, 2), (384, 2)]);
  assert_eq!(
    child.geometry.as_ref().and_then(|it| it.indices.as_ref()).map(Vec::len),
    Some(390)
  );

  // Its first window is what the object without levels is drawn from.
  let decompiled: EditableObjectFile = ObjectDecompiler::decompile(&file)?.object;
  let without: EditableObjectFile = ObjectDecompiler::decompile(&compile(&whole)?)?.object;

  assert!(decompiled.is_progressive() && !without.is_progressive());
  assert_eq!(
    decompiled.meshes.as_ref().map(|it| it[0].faces.len()),
    without.meshes.as_ref().map(|it| it[0].faces.len())
  );

  Ok(())
}

#[test]
fn writes_a_progressive_static_visual_colliding_by_its_whole_mesh() -> XrfResult {
  let object: EditableObjectFile = progressive(static_object(assemble_static(&[surface(unweighted_sheet(0.0))])?));
  let file: OgfFile = compile(&object)?;

  assert!(file.residue.is_none(), "{:?}", file.residue);
  assert_eq!(file.header.model_type, OgfModelType::Progressive.to_raw());
  assert_eq!(windows(&file).len(), 4);
  assert_eq!(file.collision_indices.as_ref().map(|it| it.faces.len()), Some(128));

  Ok(())
}

#[test]
fn keeps_the_edge_two_children_meet_at_whole() -> XrfResult {
  let object: EditableObjectFile = progressive(static_object(assemble_static(&[
    surface(unweighted_sheet(0.0)),
    OgfSurface {
      texture: String::from("wood\\wood_plank7"),
      ..surface(unweighted_sheet(QUADS as f32))
    },
  ])?));
  let file: OgfFile = compile(&object)?;

  for child in &file.children.as_ref().expect("Expect children").nested {
    let coarsest: &OgfSlideWindow = windows(child).last().expect("Expect a coarsest level");
    let geometry = child.geometry.as_ref().expect("Expect the child's geometry");
    let vertices = geometry.get_static_vertices().expect("Expect static vertices");
    let at_edge: usize = vertices[..usize::from(coarsest.num_verts)]
      .iter()
      .filter(|vertex| vertex.position.x == QUADS as f32)
      .count();

    assert_eq!(at_edge, QUADS + 1);
    assert!(usize::from(coarsest.num_tris) < QUADS * QUADS);
  }

  Ok(())
}

#[test]
fn draws_an_object_not_flagged_progressive_whole() -> XrfResult {
  let file: OgfFile = compile(&static_object(assemble_static(&[surface(unweighted_sheet(0.0))])?))?;

  assert_eq!(file.header.model_type, OgfModelType::Normal.to_raw());
  assert!(file.swi_data.is_none());

  Ok(())
}
