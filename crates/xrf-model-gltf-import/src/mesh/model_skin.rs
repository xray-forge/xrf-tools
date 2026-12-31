use std::num::TryFromIntError;

use xrf_gltf::json::accessor::Type;
use xrf_gltf::json::mesh::Semantic;
use xrf_gltf::{Accessor, GltfFile, Skin};
use xrf_math::glam::{DAffine3, DMat3, DVec3};
use xrf_mesh::MeshSkin;

use crate::mesh::part_arrays::PartArrays;
use crate::skeleton::model_bones::ModelBones;

/// Skin of a glTF node, which binds its mesh to bones. An error is phrased with the node as the subject.
pub(crate) struct ModelSkin {
  /// Bone of the model that each bone of the skin is.
  bones: Vec<u16>,
  /// Transform from the mesh's space to the scene's while no clip moves the bones. The node's own does not count.
  pub(crate) place: DAffine3,
}

impl ModelSkin {
  /// Largest difference in the place that two bones give one mesh.
  const PLACE_TOLERANCE: f64 = 1e-3;

  /// Reads a skin of a model whose bones are `bones`.
  pub(crate) fn read(file: &GltfFile, skin: &Skin<'_>, bones: &ModelBones<'_>) -> Result<Self, String> {
    let joints: Vec<usize> = skin
      .joints()
      .map(|it| bones.find(it.index()))
      .collect::<Option<Vec<usize>>>()
      .ok_or_else(|| String::from("is moved by a bone that is not in the scene"))?;
    let inverses: Vec<DAffine3> = match skin.inverse_bind_matrices() {
      Some(matrices) => Self::read_matrices(file, &matrices)?,
      None => vec![DAffine3::IDENTITY; joints.len()],
    };
    let places: Vec<DAffine3> = joints
      .iter()
      .zip(&inverses)
      .map(|(bone, inverse)| bones.get(*bone).place * *inverse)
      .collect();
    let Some(place) = places.first().copied().filter(|_| places.len() == joints.len()) else {
      return Err(String::from("has a skin that does not place all its bones"));
    };

    // The game keeps one pose at rest for a model, in which its mesh has to be bound.
    if !places.iter().all(|it| it.abs_diff_eq(place, Self::PLACE_TOLERANCE)) {
      return Err(String::from(
        "was bound to its bones in another pose than they stand in: export it in its rest pose",
      ));
    }

    Ok(Self {
      bones: joints
        .into_iter()
        .map(u16::try_from)
        .collect::<Result<Vec<u16>, TryFromIntError>>()
        .map_err(|_| format!("has a skin of over {} bones", u16::MAX))?,
      place,
    })
  }

  /// Reads the bones of each vertex of a part, with weights that sum to one.
  pub(crate) fn read_part(&self, arrays: &PartArrays<'_>) -> Result<MeshSkin, String> {
    let links: Vec<[u32; MeshSkin::LINKS]> = arrays.read_indices(&Semantic::Joints(0), "bones")?;
    let weights: Vec<[f32; MeshSkin::LINKS]> = arrays.read_vectors(&Semantic::Weights(0), "weights")?;

    if arrays.part.get(&Semantic::Joints(1)).is_some() {
      return Err(format!("has vertices that more than {} bones move", MeshSkin::LINKS));
    }

    if links.len() != weights.len() {
      return Err(String::from("has not as many weights as bones"));
    }

    let mut skin: MeshSkin = MeshSkin {
      bones: Vec::with_capacity(links.len()),
      weights: Vec::with_capacity(links.len()),
    };

    for (links, weights) in links.iter().zip(weights) {
      let sum: f32 = weights.iter().sum();
      let mut bones: [u16; MeshSkin::LINKS] = [0; MeshSkin::LINKS];

      if weights.iter().any(|it| *it < 0.0) || !sum.is_normal() {
        return Err(String::from(
          "has a vertex that no bone moves, or one by less than nothing",
        ));
      }

      // What an unused link names does not matter, and may be no bone.
      for ((bone, link), _) in bones.iter_mut().zip(links).zip(weights).filter(|(_, it)| *it > 0.0) {
        *bone = *self
          .bones
          .get(*link as usize)
          .ok_or_else(|| format!("has a vertex moved by bone {link} of {}", self.bones.len()))?;
      }

      skin.bones.push(bones);
      skin.weights.push(weights.map(|it| it / sum));
    }

    Ok(skin)
  }

  fn read_matrices(file: &GltfFile, matrices: &Accessor<'_>) -> Result<Vec<DAffine3>, String> {
    if matrices.dimensions() != Type::Mat4 {
      return Err(String::from("has a skin whose places of bones are no matrices"));
    }

    Ok(
      file
        .read_numbers(matrices)
        .map_err(|error| error.to_string())?
        .as_chunks::<16>()
        .0
        .iter()
        .map(|numbers| {
          let column =
            |first: usize| -> DVec3 { DVec3::from_array(std::array::from_fn(|row| f64::from(numbers[first + row]))) };

          DAffine3 {
            matrix3: DMat3::from_cols(column(0), column(4), column(8)),
            translation: column(12),
          }
        })
        .collect(),
    )
  }
}
