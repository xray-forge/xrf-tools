use xray_chunk::{ChunkDataSource, ChunkReadWrite, ChunkReader, ChunkWriter};
use xrf_error::XrfResult;
use xrf_math::Vector3d;

use crate::data::lod::ogf_lod_vertex::OgfLodVertex;

/// One of an impostor's eight facets, `FLOD::_face`: four corners. The normal is not stored.
#[derive(Clone, Debug, PartialEq)]
pub struct OgfLodFacet {
  pub vertices: [OgfLodVertex; 4],
}

impl OgfLodFacet {
  /// Returns the normal as `FLOD::Load` derives it: the average of the corners' four triangle normals, normalized and
  /// negated.
  pub fn get_normal(&self) -> Vector3d {
    let corners: [&Vector3d; 4] = self.vertices.each_ref().map(|vertex| &vertex.position);
    let mut sum: Vector3d = Vector3d::ZERO;

    for index in 0..4 {
      sum += &Self::make_normal(corners[index], corners[(index + 1) % 4], corners[(index + 2) % 4]);
    }

    -&(&sum / 4.0).normalize_or_zero()
  }

  /// Returns the normal of a triangle in its winding order, `Fvector::mknormal`.
  fn make_normal(first: &Vector3d, second: &Vector3d, third: &Vector3d) -> Vector3d {
    (second - first).cross(&(third - second)).normalize_or_zero()
  }
}

impl ChunkReadWrite for OgfLodFacet {
  fn read<D: ChunkDataSource>(reader: &mut ChunkReader<D>) -> XrfResult<Self> {
    Ok(Self {
      vertices: [
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
        reader.read_xr()?,
      ],
    })
  }

  fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    for vertex in &self.vertices {
      writer.write_xr(vertex)?;
    }

    Ok(())
  }
}
