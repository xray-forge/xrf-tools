use xray_chunk::ChunkWriter;
use xray_ogf::fixtures::OgfSkeletonFixture;
use xray_ogf::{
  OgfBoneIkData, OgfBonesChunk, OgfChildrenChunk, OgfGeometry, OgfHeaderChunk, OgfIkDataChunk, OgfKinematicsChunk,
  OgfTextureChunk, OgfVertex, OgfVertexLink, OgfVertexLinks,
};
use xray_skeleton::{SkeletonBoneShapeKind, SkeletonMotionBank};
use xrf_error::XrfResult;
use xrf_math::{Aabb, Sphere, Vector3d};

/// `MT_SKELETON_RIGID` and `MT_SKELETON_GEOMDEF_ST`.
const SKELETON: u8 = 10;
const SKELETON_PART: u8 = 5;

/// Part of a model: one triangle drawn twice, with a texture and a shader.
pub struct PartFixture {
  /// Reference as the file writes it, as is the shader.
  pub texture: &'static str,
  pub shader: &'static str,
  /// Bones of every vertex with their weights.
  pub links: Vec<OgfVertexLink>,
  pub normal: Vector3d,
  /// Texture coordinates of the third vertex.
  pub last_uv: [f32; 2],
}

impl PartFixture {
  /// Creates a part of the second bone.
  pub fn new(texture: &'static str, shader: &'static str) -> Self {
    Self {
      texture,
      shader,
      links: vec![OgfVertexLink { bone: 1, weight: 1.0 }],
      normal: Vector3d::new(0.0, 0.0, 2.0),
      last_uv: [0.0, 1.0],
    }
  }

  /// Renders a model of `parts` over three bones, the second and the third under the first, each turned about all three
  /// axes and moved along them. The second has a hit shape of an unknown kind, and the third a
  /// sphere of radius 0.5 around (0.4, 0.5, 0.6).
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk cannot be written.
  pub fn render_model(parts: &[Self]) -> XrfResult<Vec<u8>> {
    Self::render_model_with(parts, |_| Ok(()))
  }

  /// Renders the model of [`Self::render_model`] that plays the banks `references` name.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk cannot be written.
  pub fn render_model_playing(parts: &[Self], references: &[&str]) -> XrfResult<Vec<u8>> {
    Self::render_model_with(parts, |writer| {
      write_chunk(writer, OgfKinematicsChunk::CHUNK_ID, |chunk| {
        OgfKinematicsChunk {
          source_chunk_id: OgfKinematicsChunk::CHUNK_ID,
          motion_refs: references.iter().map(|it| String::from(*it)).collect(),
          trailing: Vec::new(),
        }
        .write(chunk)
      })
    })
  }

  /// Renders the model of [`Self::render_model`] that holds the motions of `bank`.
  ///
  /// # Errors
  ///
  /// Returns an error when a chunk cannot be written.
  pub fn render_model_holding(parts: &[Self], bank: &SkeletonMotionBank) -> XrfResult<Vec<u8>> {
    Self::render_model_with(parts, |writer| bank.write_to(writer))
  }

  fn render_model_with(parts: &[Self], add: impl FnOnce(&mut ChunkWriter) -> XrfResult) -> XrfResult<Vec<u8>> {
    let skeleton: OgfSkeletonFixture = OgfSkeletonFixture { bones: 3 };
    let children: Vec<Vec<u8>> = parts.iter().map(Self::render).collect::<XrfResult<_>>()?;
    let mut writer: ChunkWriter = render_header(SKELETON)?;

    OgfChildrenChunk::write_nested(&mut writer, &children)?;
    write_chunk(&mut writer, OgfBonesChunk::CHUNK_ID, |chunk| {
      chunk.write_xr(&OgfBonesChunk {
        bones: skeleton.render_bones(),
      })
    })?;
    write_chunk(&mut writer, OgfIkDataChunk::CHUNK_ID, |chunk| {
      OgfIkDataChunk {
        bones: (0..skeleton.bones)
          .map(|bone| {
            let turn: f32 = 0.1 * (bone + 1) as f32;
            let mut bind: OgfBoneIkData = OgfSkeletonFixture::render_bind(
              Vector3d::new(turn, 2.0 * turn, 3.0 * turn),
              Vector3d::new(0.1, 0.2, 0.3),
            );

            match bone {
              1 => bind.shape.kind = SkeletonBoneShapeKind::Unknown(62),
              2 => {
                bind.shape.kind = SkeletonBoneShapeKind::Sphere;
                bind.shape.sphere = Sphere {
                  center: Vector3d::new(0.4, 0.5, 0.6),
                  radius: 0.5,
                };
              }
              _ => {}
            }

            bind
          })
          .collect(),
      }
      .write(chunk)
    })?;
    add(&mut writer)?;

    Ok(writer.into_bytes())
  }

  fn render(&self) -> XrfResult<Vec<u8>> {
    let corners: [([f32; 3], [f32; 2]); 3] = [
      ([0.0, 0.0, 1.0], [0.0, 0.0]),
      ([1.0, 0.0, 1.0], [1.0, 0.0]),
      ([0.0, 1.0, 1.0], self.last_uv),
    ];
    // Twice over, and told apart by the tangent alone, as X-Ray splits a vertex.
    let vertices: Vec<OgfVertex> = [0.0, 1.0]
      .into_iter()
      .flat_map(|tangent| corners.map(|(position, uv)| (tangent, position, uv)))
      .map(|(tangent, position, uv)| OgfVertex {
        position: Vector3d::from(position),
        normal: self.normal,
        tangent: Vector3d::new(tangent, 0.0, 0.0),
        binormal: Vector3d::ZERO,
        texture_u: uv[0],
        texture_v: uv[1],
        links: OgfVertexLinks::from_slice(&self.links),
      })
      .collect();
    let mut writer: ChunkWriter = render_header(SKELETON_PART)?;

    write_chunk(&mut writer, OgfTextureChunk::CHUNK_ID, |chunk| {
      chunk.write_xr(&OgfTextureChunk {
        texture_name: self.texture.into(),
        shader_name: self.shader.into(),
        trailing: Vec::new(),
      })
    })?;
    OgfGeometry::write_skinned(&mut writer, &vertices, &[0, 1, 2, 3, 4, 5])?;

    Ok(writer.into_bytes())
  }
}

fn render_header(model_type: u8) -> XrfResult<ChunkWriter> {
  let mut writer: ChunkWriter = ChunkWriter::new();

  write_chunk(&mut writer, OgfHeaderChunk::CHUNK_ID, |chunk| {
    chunk.write_xr(&OgfHeaderChunk {
      version: 4,
      model_type,
      shader_id: 0,
      bounding_box: Aabb {
        min: Vector3d::ZERO,
        max: Vector3d::new(1.0, 1.0, 1.0),
      },
      bounding_sphere: Sphere {
        center: Vector3d::ZERO,
        radius: 2.0,
      },
    })
  })?;

  Ok(writer)
}

fn write_chunk(writer: &mut ChunkWriter, id: u32, content: impl FnOnce(&mut ChunkWriter) -> XrfResult) -> XrfResult {
  let mut chunk: ChunkWriter = ChunkWriter::new();

  content(&mut chunk)?;
  chunk.flush_chunk_into(writer, id)?;

  Ok(())
}
