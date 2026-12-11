use xrf_collections::HashMap;
use xrf_editable_object::{EditableMesh, EditableSurface};
use xrf_object_rawdata::ObjectDecompile;

use crate::geometry::level_mesh_part::LevelMeshPart;

/// Joins objects decompiled apart into one whose meshes stay apart, as the collision's mesh per sector does, so each
/// sector can name its own.
pub(crate) struct LevelMeshMerge;

impl LevelMeshMerge {
  /// One object holding each part's meshes under its name, joined onto the first part's object, or `None` for no
  /// part. A surface equal to a held one but for its name takes that one's; a clashing name is numbered from `_1`.
  pub(crate) fn merge(parts: Vec<LevelMeshPart>) -> Option<ObjectDecompile> {
    let mut parts = parts.into_iter();
    let LevelMeshPart {
      name,
      decompile: mut merged,
    } = parts.next()?;
    let mut surfaces: Vec<EditableSurface> = merged.object.surfaces.take().unwrap_or_default();
    let mut meshes: Vec<EditableMesh> = merged.object.meshes.take().unwrap_or_default();

    for mesh in &mut meshes {
      mesh.name.clone_from(&name);
    }

    for LevelMeshPart { name, decompile: part } in parts {
      let mut renamed: HashMap<String, String> = HashMap::new();

      for surface in part.object.surfaces.unwrap_or_default() {
        let held: Option<&EditableSurface> = surfaces.iter().find(|it| {
          EditableSurface {
            name: surface.name.clone(),
            ..(*it).clone()
          } == surface
        });
        let target: String = match held {
          Some(held) => held.name.clone(),
          None => {
            let target: String = Self::get_free_name(&surfaces, &surface.name);

            surfaces.push(EditableSurface {
              name: target.clone(),
              ..surface.clone()
            });
            target
          }
        };

        renamed.insert(surface.name, target);
      }

      for mut mesh in part.object.meshes.unwrap_or_default() {
        mesh.name.clone_from(&name);

        for faces in &mut mesh.surface_faces {
          if let Some(target) = renamed.get(&faces.surface) {
            faces.surface.clone_from(target);
          }
        }

        meshes.push(mesh);
      }

      merged.inferred.extend(part.inferred);
    }

    merged.inferred.sort_unstable();
    merged.inferred.dedup();
    merged.object.surfaces = Some(surfaces);
    merged.object.meshes = Some(meshes);

    Some(merged)
  }

  /// `name`, or it with the first free `_n` where a surface already has it.
  fn get_free_name(surfaces: &[EditableSurface], name: &str) -> String {
    let is_taken = |candidate: &str| surfaces.iter().any(|surface| surface.name == candidate);

    if !is_taken(name) {
      return String::from(name);
    }

    (1..)
      .map(|number| format!("{name}_{number}"))
      .find(|candidate| !is_taken(candidate))
      .expect("some numbered name is free")
  }
}
