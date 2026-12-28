use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_math::Aabb;

use crate::data::lod::ogf_lod_facet::OgfLodFacet;

/// Impostor of a `MT_LOD` visual, `OGF_LODDEF2`: eight facets seen from eight sides, in level space.
#[derive(Clone, Debug, PartialEq)]
pub struct OgfLodDefinitionChunk {
  pub facets: [OgfLodFacet; Self::FACETS],
}

impl OgfLodDefinitionChunk {
  /// `OGF_LODDEF2` (`xrCore/FMesh.hpp`).
  pub const CHUNK_ID: u32 = 11;

  /// Facets of an impostor.
  pub const FACETS: usize = 8;

  /// Returns the share of the bounding sphere's disc that the impostor's facets fill, by which `FLOD::Load` scales the
  /// visual's screen area. The facets are taken as a band as wide as the box's middle extent.
  pub fn get_lod_factor(bounding_box: &Aabb, radius: f32) -> f32 {
    let mut extents: [f32; 3] = [
      (bounding_box.max.x - bounding_box.min.x) / 2.0,
      (bounding_box.max.y - bounding_box.min.y) / 2.0,
      (bounding_box.max.z - bounding_box.min.z) / 2.0,
    ];

    extents.sort_by(f32::total_cmp);

    let middle: f32 = extents[1].min(radius);
    let band: f32 = 4.0
      * f32::midpoint(
        radius * radius * (middle / radius).asin(),
        middle * (radius * radius - middle * middle).sqrt(),
      );

    band / (std::f32::consts::PI * radius * radius)
  }
}

impl ChunkReadWrite for OgfLodDefinitionChunk {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    let definition: Self = Self {
      facets: [
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
      ],
    };

    reader.ensure_read("Expect all data to be read from ogf lod definition chunk")?;

    Ok(definition)
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for facet in &self.facets {
      writer.write_xr(facet)?;
    }

    Ok(())
  }
}

#[cfg(test)]
mod tests {
  use xray_chunk::{ChunkReadWrite, ChunkReader, ChunkWriter};
  use xrf_error::XrfResult;
  use xrf_math::{Aabb, Vector2d, Vector3d};
  use xrf_testing::{FileSlice, GeneratedResources};

  use crate::chunks::level::ogf_lod_definition_chunk::OgfLodDefinitionChunk;
  use crate::data::lod::ogf_lod_facet::OgfLodFacet;
  use crate::data::lod::ogf_lod_vertex::OgfLodVertex;

  fn facet(depth: f32) -> OgfLodFacet {
    let corner = |x: f32, y: f32| OgfLodVertex {
      position: Vector3d::new(x, y, depth),
      rgb_hemi: 0x4d00_0000,
      sun: 16,
      texture_coordinate: Vector2d::new(x, y),
      padding: [0; OgfLodVertex::PADDING],
    };

    OgfLodFacet {
      vertices: [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)],
    }
  }

  fn definition() -> OgfLodDefinitionChunk {
    OgfLodDefinitionChunk {
      facets: std::array::from_fn(|index: usize| facet(index as f32)),
    }
  }

  #[test]
  fn test_read_write() -> XrfResult {
    let filename: String = String::from("read_write.chunk");
    let mut writer: ChunkWriter = ChunkWriter::new();
    let original: OgfLodDefinitionChunk = definition();

    original.write(&mut writer)?;

    // Eight facets of four 28-byte corners, 896 bytes: the struct's padding is stored too.
    assert_eq!(writer.bytes_written(), 8 * 4 * OgfLodVertex::SIZE);

    writer.flush_chunk_into(
      &mut GeneratedResources::overwrite(&GeneratedResources::sample_name(file!(), &filename))?,
      OgfLodDefinitionChunk::CHUNK_ID,
    )?;

    let file: FileSlice = GeneratedResources::open_slice(&GeneratedResources::sample_name(file!(), &filename))?;
    let mut reader: ChunkReader = ChunkReader::from_slice(file)?
      .read_child_by_index(0)
      .expect("0 index chunk to exist");

    assert_eq!(OgfLodDefinitionChunk::read(&mut reader)?, original);

    Ok(())
  }

  #[test]
  fn test_facet_normal_faces_back_along_its_triangles() {
    let normal: Vector3d = definition().facets[0].get_normal();

    assert_eq!(
      (normal.x, normal.y, normal.z),
      (0.0, 0.0, -1.0),
      "the triangles face +z, the normal is inverted"
    );
  }

  #[test]
  fn test_lod_factor_is_the_share_of_the_disc_the_middle_extent_covers() {
    let bounding_box: Aabb = Aabb {
      max: Vector3d::new(1.0, 2.0, 1.0),
      min: Vector3d::new(-1.0, -2.0, -1.0),
    };
    let radius: f32 = 2.0;
    // Half extents are 1, 1 and 2, so the middle is 1: a band two wide across a disc of radius two.
    let expected: f32 = 4.0 * f32::midpoint(4.0 * (0.5f32).asin(), 3.0f32.sqrt()) / (std::f32::consts::PI * 4.0);

    assert!((OgfLodDefinitionChunk::get_lod_factor(&bounding_box, radius) - expected).abs() < 1e-6);
  }
}
