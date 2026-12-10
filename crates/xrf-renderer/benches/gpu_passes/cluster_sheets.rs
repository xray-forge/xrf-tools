use std::collections::BTreeMap;

use xrf_math::glam::{Mat4, Vec2, Vec3, Vec4};

use crate::gpu::{GpuPassTimer, ShippedBindings, ShippedShader};
use crate::static_clusters::Surfaces;

/// Clusters of a level made here, each a square sheet, and the arenas their vertices and indices lie in, each cluster's
/// its own.
#[derive(Default)]
pub(crate) struct ClusterSheets {
  /// Each cluster's first index and first vertex.
  starts: Vec<[u32; 2]>,
  words: Vec<[u32; 8]>,
  indices: Vec<u32>,
}

/// The ways a sheet's vertices face, packed as `D3DCOLOR`s: the binormal, the normal and the tangent.
type SheetFacing = [u32; 3];

impl ClusterSheets {
  /// Quads a cluster's sheet is a side, two triangles each: the 128 a cluster holds.
  const SIDE: u32 = 8;
  /// Vertices a cluster draws.
  pub(crate) const VERTICES: u32 = Self::SIDE * Self::SIDE * 6;
  /// Metres from the eye the standing sheets are, the nearest and the farthest.
  const DISTANCE: [f32; 2] = [6.0, 120.0];
  /// Metres a side of a flat sheet, and how far ahead of the eye its middle lies.
  const FLAT_SIDE: f32 = 600.0;
  const FLAT_AHEAD: f32 = 250.0;
  /// Directions straight along an axis, whose fourth bytes carry no fraction of the coordinate.
  const STANDING: SheetFacing = [0x0080_ff80, 0x00ff_8080, 0x0080_80ff];
  /// Facing up, the whole hemisphere seen.
  const FLAT: SheetFacing = [0x0080_80ff, 0xff80_ff80, 0x00ff_8080];

  /// `count` sheets of `surfaces` standing ahead of the eye, turned every way.
  pub(crate) fn stand(surfaces: Surfaces, count: u32) -> Self {
    let mut sheets: Self = Self::default();
    let mut random: u32 = 0x2545_f491;
    let mut next = || -> f32 {
      random ^= random << 13;
      random ^= random >> 17;
      random ^= random << 5;

      (random >> 8) as f32 / 16_777_216.0
    };
    let [nearest, farthest] = Self::DISTANCE;

    for _ in 0..count {
      let way: f32 = (next() - 0.5) * 1.6;
      let distance: f32 = nearest + (farthest - nearest) * next();
      let middle: Vec3 = Vec3::new(way.sin(), (next() - 0.5) * 0.8, -way.cos()) * distance;
      let yaw: f32 = next() * std::f32::consts::TAU;
      let along: Vec3 = Vec3::new(yaw.cos(), 0.0, yaw.sin()) * surfaces.side;

      sheets.push(Self::STANDING, surfaces.coordinate, |at| {
        middle + along * (at.x - 0.5) + Vec3::Y * surfaces.side * (0.5 - at.y)
      });
    }

    sheets
  }

  /// One flat sheet at `height`, facing up, from behind the eye out past what it sees.
  pub(crate) fn lay(height: f32) -> Self {
    let mut sheets: Self = Self::default();

    sheets.push(Self::FLAT, 1024.0, |at| {
      let across: Vec2 = (at - 0.5) * Self::FLAT_SIDE;

      Vec3::new(across.x, height, across.y - Self::FLAT_AHEAD)
    });

    sheets
  }

  /// A sheet standing where `place` puts each share of it, across then down, its base coordinate running to
  /// `coordinate`.
  fn push(&mut self, facing: SheetFacing, coordinate: f32, place: impl Fn(Vec2) -> Vec3) {
    self.starts.push([self.indices.len() as u32, self.words.len() as u32]);

    for down in 0..=Self::SIDE {
      for across in 0..=Self::SIDE {
        let at: Vec2 = Vec2::new(across as f32, down as f32) / Self::SIDE as f32;
        let [x, y, z] = place(at).to_array().map(f32::to_bits);
        let [u, v] = (at * coordinate)
          .to_array()
          .map(|share| u32::from((share as i16).cast_unsigned()));
        let [binormal, normal, tangent] = facing;

        self.words.push([x, y, z, binormal, normal, tangent, u | (v << 16), 0]);
      }
    }

    for down in 0..Self::SIDE {
      for across in 0..Self::SIDE {
        let corner: u32 = down * (Self::SIDE + 1) + across;

        self
          .indices
          .extend([0, Self::SIDE + 1, 1, 1, Self::SIDE + 1, Self::SIDE + 2].map(|step| corner + step));
      }
    }
  }

  /// What a static draw pulls the sheets from, by the names the shader binds it under, every surface marked by `flags`.
  pub(crate) fn fill(&self, timer: &GpuPassTimer, code: &str, flags: u32) -> BTreeMap<&'static str, wgpu::Buffer> {
    let clusters: Vec<u8> = self
      .starts
      .iter()
      .flat_map(|[index, vertex]| {
        ShippedShader::declare_record(code, "Cluster")
          .with("first_index", &[*index])
          .with("triangles", &[Self::VERTICES / 3])
          .with("vertex_start", &[*vertex])
          .get_bytes()
          .to_vec()
      })
      .collect();
    let place = ShippedShader::declare_record(code, "Place")
      .with("transform", &[Mat4::IDENTITY])
      .with("info", &[Vec4::X]);
    let surface = ShippedShader::declare_record(code, "Surface")
      .with("tiling", &[1.0_f32])
      .with("alpha_reference", &[0.5_f32])
      .with("flags", &[flags]);
    let lists: Vec<[u32; 2]> = (0..self.starts.len() as u32).map(|cluster| [cluster, 0]).collect();

    BTreeMap::from(
      [
        ("places", place.get_bytes()),
        ("surfaces", surface.get_bytes()),
        ("clusters", &clusters),
        ("words", bytemuck::cast_slice(&self.words)),
        ("indices", bytemuck::cast_slice(&self.indices)),
        ("lists", bytemuck::cast_slice(&lists)),
      ]
      .map(|(name, contents)| (name, ShippedBindings::create_buffer(timer, name, contents))),
    )
  }
}
