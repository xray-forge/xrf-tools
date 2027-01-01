use xrf_math::glam::{Mat4, Vec3};
use xrf_math::{Aabb, Sphere, Vector3d};
use xrf_visual::{
  SectorDescription, SectorGeometry, SectorInstanceGroup, SectorPackage, SectorSection, SectorSurface, VisualBounds,
  VisualClusters, VisualDrawRange, VisualSection,
};

/// Creates sector `sector` of two sections: a ground quad two metres across at the origin, and a triangle five metres
/// up and ten along.
pub(crate) fn create_sector(sector: u32) -> SectorPackage {
  let positions: Vec<[f32; 3]> = vec![
    [-1.0, 0.0, -1.0],
    [1.0, 0.0, -1.0],
    [1.0, 0.0, 1.0],
    [-1.0, 0.0, 1.0],
    [9.0, 5.0, -1.0],
    [11.0, 5.0, -1.0],
    [10.0, 5.0, 1.0],
  ];
  let indices: Vec<u32> = vec![0, 1, 2, 0, 2, 3, 4, 5, 6];

  pack_sector(
    sector,
    &positions,
    &indices,
    &[
      VisualDrawRange { start: 0, count: 6 },
      VisualDrawRange { start: 6, count: 3 },
    ],
  )
}

/// Creates sector `sector` of one strip of `triangles` triangles a kilometre below the origin, out of every probe's
/// way, which makes the scene's arenas grow.
pub(crate) fn create_large_sector(sector: u32, triangles: u32) -> SectorPackage {
  let positions: Vec<[f32; 3]> = (0..triangles + 2)
    .map(|vertex| [vertex as f32 * 0.01, -1000.0, (vertex % 2) as f32])
    .collect();
  let indices: Vec<u32> = (0..triangles)
    .flat_map(|triangle| [triangle, triangle + 1, triangle + 2])
    .collect();

  pack_sector(
    sector,
    &positions,
    &indices,
    &[VisualDrawRange {
      start: 0,
      count: triangles * 3,
    }],
  )
}

/// Creates the sector of [`create_sector`] with its mesh also standing as a tree at each of `places`.
pub(crate) fn create_sector_with_trees(sector: u32, places: &[Vec3]) -> SectorPackage {
  let SectorPackage {
    mut description,
    mut buffer,
  } = create_sector(sector);
  let mut put = |values: &[f32]| -> VisualSection {
    let byte_offset: u32 = buffer.len() as u32;

    buffer.extend_from_slice(bytemuck::cast_slice(values));

    VisualSection {
      byte_offset,
      byte_length: buffer.len() as u32 - byte_offset,
    }
  };
  let transforms: Vec<f32> = places
    .iter()
    .flat_map(|place| Mat4::from_translation(*place).to_cols_array())
    .collect();

  description.instances.push(SectorInstanceGroup {
    surface: description.sections[0].surface.clone(),
    drawables: Vec::new(),
    // Four components of texture coordinates mark a tree.
    geometry: SectorGeometry {
      uv_components: 4,
      ..description.geometry.clone()
    },
    instance_count: places.len() as u32,
    transforms: put(&transforms),
    hemi: put(&[1.0, 0.0].repeat(places.len())),
    impostors: None,
    progressive: None,
  });
  description.buffer_length = buffer.len() as u32;

  SectorPackage { description, buffer }
}

/// Returns the extent of the `positions` that `indices` use, as the packer measures a section.
fn bound_indexed(positions: &[[f32; 3]], indices: &[u32]) -> Option<VisualBounds> {
  let bounding_box: Aabb = Aabb::from_points(indices.iter().map(|index| Vector3d::from(positions[*index as usize])))?;
  let center: Vector3d = bounding_box.get_center();

  Some(VisualBounds {
    bounding_sphere: Sphere {
      center,
      radius: center.distance(&bounding_box.max),
    },
    bounding_box,
  })
}

/// Packs a sector of `positions` and `indices`, with a section for each index range of `sections`.
fn pack_sector(sector: u32, positions: &[[f32; 3]], indices: &[u32], sections: &[VisualDrawRange]) -> SectorPackage {
  let mut buffer: Vec<u8> = bytemuck::cast_slice(positions).to_vec();
  let index_offset: u32 = buffer.len() as u32;

  buffer.extend_from_slice(bytemuck::cast_slice(indices));

  let end: u32 = buffer.len() as u32;
  let section = |start: u32, count: u32| SectorSection {
    surface: SectorSurface {
      shader_id: 0,
      shader_name: Some(String::from("default")),
      texture_name: Some(String::from("test")),
      hemi: None,
      lightmap: None,
    },
    drawables: Vec::new(),
    draw: VisualDrawRange { start, count },
    bounds: bound_indexed(positions, &indices[start as usize..(start + count) as usize]),
  };

  SectorPackage {
    description: SectorDescription {
      sector,
      geometry: SectorGeometry {
        vertex_count: positions.len() as u32,
        index_count: indices.len() as u32,
        positions: VisualSection {
          byte_offset: 0,
          byte_length: index_offset,
        },
        normals: None,
        tangents: None,
        binormals: None,
        uvs: None,
        uv_components: 0,
        lightmap_uvs: None,
        colors: None,
        indices: VisualSection {
          byte_offset: index_offset,
          byte_length: end - index_offset,
        },
        clusters: VisualClusters {
          ranges: VisualSection {
            byte_offset: end,
            byte_length: 0,
          },
          spheres: VisualSection {
            byte_offset: end,
            byte_length: 0,
          },
        },
      },
      sections: sections.iter().map(|draw| section(draw.start, draw.count)).collect(),
      instances: Vec::new(),
      impostors: None,
      skipped: Vec::new(),
      bounds: None,
      buffer_length: end,
    },
    buffer,
  }
}
