use xrf_collections::HashMap;
use xrf_math::glam::Vec4;
use xrf_renderer_contract::read_pods;
use xrf_visual::SectorImpostors;

use crate::scene::static_scene::geometry::static_impostor::StaticImpostor;
use crate::scene::static_scene::geometry::static_impostor_corner::StaticImpostorCorner;
use crate::scene::static_scene::item::sector::static_sector_builder::StaticSectorBuilder;

/// Surface of an impostor, by its number in the sector, and its shader table entry.
#[derive(Clone, Copy)]
struct ImpostorDressing {
  surface: u32,
  shader: u16,
}

impl StaticSectorBuilder<'_> {
  /// Appends the sector's impostors in its order, each with its run's surface; one without a surface is never drawn.
  pub(super) fn put_impostors(&mut self, impostors: &SectorImpostors) {
    let buffer: &[u8] = &self.sector.package.buffer;
    let spheres: Vec<Vec4> = read_pods(buffer, &impostors.spheres);
    let factors: Vec<f32> = read_pods(buffer, &impostors.factors);
    let corners: Vec<[f32; SectorImpostors::FLOATS_PER_CORNER]> = read_pods(buffer, &impostors.corners);
    let normals: Vec<Vec4> = read_pods(buffer, &impostors.normals);
    let count: usize = spheres
      .len()
      .min(factors.len())
      .min(corners.len() / StaticImpostor::CORNERS)
      .min(normals.len() / StaticImpostor::FACETS);
    let mut dressed: Vec<Option<ImpostorDressing>> = vec![None; count];
    let mut known: HashMap<u16, u32> = HashMap::new();

    for group in &impostors.groups {
      let shader: u16 = group.surface.shader_id;
      let surface: u32 = *known
        .entry(shader)
        .or_insert_with(|| self.put_surface(&group.surface, true));

      for index in (group.start as usize..).take(group.count as usize) {
        if let Some(it) = dressed.get_mut(index) {
          *it = Some(ImpostorDressing { surface, shader });
        }
      }
    }

    for (index, dressing) in dressed.iter().enumerate() {
      let mut sphere: Vec4 = spheres[index];

      if dressing.is_none() {
        sphere.w = -1.0;
      }

      let mut facets: [Vec4; StaticImpostor::FACETS] = [Vec4::ZERO; StaticImpostor::FACETS];

      facets.copy_from_slice(&normals[index * StaticImpostor::FACETS..][..StaticImpostor::FACETS]);
      self.writer.impostors.push(StaticImpostor {
        sphere,
        normals: facets,
        factor: factors[index],
        surface: dressing.map_or(0, |it| it.surface),
        _pad: [0; 2],
      });

      let corners: &[[f32; SectorImpostors::FLOATS_PER_CORNER]] = &corners[index * StaticImpostor::CORNERS..];

      self.writer.corners.push(std::array::from_fn(|corner| {
        let [x, y, z, atlas_u, atlas_v, hemi, sun, _] = corners[corner];

        StaticImpostorCorner {
          position: Vec4::new(x, y, z, hemi),
          shading: Vec4::new(atlas_u, atlas_v, sun, 0.0),
        }
      }));
      self.writer.impostor_shaders.push(dressing.map_or(0, |it| it.shader));
    }
  }
}
