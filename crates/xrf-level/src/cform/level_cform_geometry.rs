use serde::Serialize;
use xrf_chunk::{ChunkDataSource, ChunkReader, ChunkWriter};
use xrf_error::{XrfError, XrfResult};
use xrf_geometry::{BvhTracer, Triangle};
use xrf_hash::ContentKeyHasher;
use xrf_job::parallel::prelude::*;
use xrf_math::Vector3d;
use xrf_math::glam::Vec3;

use crate::cform::level_cform_face::LevelCformFace;
use crate::cform::level_cform_file::LevelCformHeader;

/// The collision form's payload, which follows its header: `Fvector[vertcount]` then `CDB::TRI[facecount]`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelCformGeometry {
  /// Every vertex, in the engine's own space.
  vertices: Vec<Vector3d<f32>>,
  /// Every face, each naming only vertices the form holds.
  faces: Vec<LevelCformFace>,
}

impl LevelCformGeometry {
  /// Bytes one vertex occupies.
  pub const VERTEX_SIZE: usize = 12;

  /// How many vertices or faces [`Self::hash_content`] lays out at a time, so the words it keys stay in cache.
  const HASH_BATCH: usize = 4096;

  /// Faces one job looks through for those above a point: enough that a level's two million make a hundred jobs.
  const SCAN_BLOCK: usize = 16 * 1024;

  /// Reads the payload the header counts, from just after the header.
  pub fn read_from_chunk<D: ChunkDataSource>(
    reader: &mut ChunkReader<D>,
    header: &LevelCformHeader,
  ) -> XrfResult<Self> {
    let vertices: Vec<Vector3d<f32>> = reader.read_records(header.vertex_count.into(), "collision form vertices")?;
    let faces: Vec<LevelCformFace> = reader.read_records(header.face_count.into(), "collision form faces")?;

    Self::new(vertices, faces)
  }

  /// A form of the given vertices and the faces between them.
  ///
  /// # Errors
  ///
  /// Returns an error when a face names a vertex the form does not hold.
  pub fn new(vertices: Vec<Vector3d<f32>>, faces: Vec<LevelCformFace>) -> XrfResult<Self> {
    if let Some(face) = faces
      .iter()
      .find(|face| face.vertices.iter().any(|index| *index as usize >= vertices.len()))
    {
      return Err(XrfError::invalid(format!(
        "A collision form face names vertex {:?} of {}",
        face.vertices,
        vertices.len()
      )));
    }

    Ok(Self { vertices, faces })
  }

  /// Writes the payload, every vertex then every face, as [`Self::read_from_chunk`] reads it.
  ///
  /// # Errors
  ///
  /// Returns an error when the writer fails.
  pub fn write(&self, writer: &mut ChunkWriter) -> XrfResult {
    writer.write_records(&self.vertices)?;
    writer.write_records(&self.faces)
  }

  /// Every vertex, in the engine's own space.
  pub fn get_vertices(&self) -> &[Vector3d<f32>] {
    &self.vertices
  }

  /// Every face.
  pub fn get_faces(&self) -> &[LevelCformFace] {
    &self.faces
  }

  /// The [`ContentKey`](xrf_hash::ContentKey) of the form as read: every vertex and each field of every face, by
  /// value, not the file's bytes. Data derived from the form and cached under it is then named by what was read, so a
  /// change to how a form is read names it afresh with no revision to raise. Each record is laid out as one 16-byte
  /// word, a face's flags after its batch, so a batch is written in whole words.
  pub fn hash_content(&self) -> [u8; 16] {
    let mut hasher: ContentKeyHasher = ContentKeyHasher::new();
    let mut words: Vec<[u8; 16]> = vec![[0; 16]; Self::HASH_BATCH];
    let mut flags: Vec<u8> = vec![0; Self::HASH_BATCH];

    hasher.update(&(self.vertices.len() as u64).to_le_bytes());

    for batch in self.vertices.chunks(Self::HASH_BATCH) {
      for (word, vertex) in words.iter_mut().zip(batch) {
        *word = (u128::from(vertex.x.to_bits())
          | (u128::from(vertex.y.to_bits()) << 32)
          | (u128::from(vertex.z.to_bits()) << 64))
          .to_le_bytes();
      }

      hasher.update(words[..batch.len()].as_flattened());
    }

    hasher.update(&(self.faces.len() as u64).to_le_bytes());

    for batch in self.faces.chunks(Self::HASH_BATCH) {
      for ((word, flag), face) in words.iter_mut().zip(flags.iter_mut()).zip(batch) {
        let [first, second, third]: [u32; 3] = face.vertices;

        *word = (u128::from(first)
          | (u128::from(second) << 32)
          | (u128::from(third) << 64)
          | (u128::from(face.material) << 96)
          | (u128::from(face.sector) << 112))
          .to_le_bytes();
        *flag = u8::from(face.is_shadow_suppressed) | (u8::from(face.is_wallmark_suppressed) << 1);
      }

      hasher.update(words[..batch.len()].as_flattened());
      hasher.update(&flags[..batch.len()]);
    }

    hasher.finalize()
  }

  /// A face's three corners.
  pub fn get_triangle(&self, face: &LevelCformFace) -> [Vector3d<f32>; 3] {
    face.vertices.map(|index| self.vertices[index as usize])
  }

  /// Whether no face lies straight above each of `points`, which is under the open sky; a face seen edge-on from above
  /// covers nothing.
  pub fn list_open_above(&self, points: &[Vector3d<f32>]) -> Vec<bool> {
    self
      .faces
      .par_chunks(Self::SCAN_BLOCK)
      .map(|faces| self.list_open_above_among(faces, points))
      .reduce(
        || vec![true; points.len()],
        |open, others| open.iter().zip(&others).map(|(left, right)| *left && *right).collect(),
      )
  }

  /// Whether none of `faces` lies straight above each of `points`.
  fn list_open_above_among(&self, faces: &[LevelCformFace], points: &[Vector3d<f32>]) -> Vec<bool> {
    let mut open: Vec<bool> = vec![true; points.len()];

    for face in faces {
      let [a, b, c]: [Vector3d<f32>; 3] = self.get_triangle(face);

      for (point, is_open) in points.iter().zip(open.iter_mut()) {
        if *is_open && Self::is_triangle_above(&a, &b, &c, point) {
          *is_open = false;
        }
      }
    }

    open
  }

  /// The form's faces in a tracer for the engine's ray and box queries, each named by its index here.
  pub fn build_tracer(&self) -> BvhTracer {
    BvhTracer::of_triangles(
      (0..self.faces.len() as u32)
        .map(|face| self.get_face_triangle(face))
        .collect(),
    )
  }

  /// The tracer [`Self::build_tracer`] builds, with the hierarchy it saved (`BvhTracer::save_hierarchy`) taken back,
  /// each face's corners read from the form as the hierarchy names it.
  ///
  /// # Errors
  ///
  /// Returns an error when the hierarchy is refused, as `BvhTracer::restore_hierarchy` refuses one.
  pub fn restore_tracer(&self, hierarchy: &[u8]) -> XrfResult<BvhTracer> {
    BvhTracer::restore_hierarchy(self.faces.len(), |face| self.get_face_triangle(face), hierarchy)
  }

  fn get_face_triangle(&self, face: u32) -> Triangle {
    Triangle::new(
      self.faces[face as usize]
        .vertices
        .map(|index| Vec3::from(&self.vertices[index as usize])),
    )
  }

  /// Whether a vertical line through a point crosses a triangle above it: a face seen edge-on from above covers
  /// nothing.
  fn is_triangle_above(a: &Vector3d<f32>, b: &Vector3d<f32>, c: &Vector3d<f32>, point: &Vector3d<f32>) -> bool {
    if point.x < a.x.min(b.x).min(c.x)
      || point.x > a.x.max(b.x).max(c.x)
      || point.z < a.z.min(b.z).min(c.z)
      || point.z > a.z.max(b.z).max(c.z)
      || point.y > a.y.max(b.y).max(c.y)
    {
      return false;
    }

    let area: f32 = (b.x - a.x) * (c.z - a.z) - (c.x - a.x) * (b.z - a.z);

    if area.abs() <= f32::EPSILON {
      return false;
    }

    let u: f32 = ((b.x - point.x) * (c.z - point.z) - (c.x - point.x) * (b.z - point.z)) / area;
    let v: f32 = ((c.x - point.x) * (a.z - point.z) - (a.x - point.x) * (c.z - point.z)) / area;
    let w: f32 = 1.0 - u - v;

    u >= 0.0 && v >= 0.0 && w >= 0.0 && u * a.y + v * b.y + w * c.y > point.y
  }
}
