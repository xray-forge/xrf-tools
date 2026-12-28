use std::path::PathBuf;

use xray_editable_level::{EditableCustomObject, EditableSceneObject};
use xray_editable_object::EditableObjectFile;
use xray_gamemtl::{GameMtlFile, GameMtlMaterial};
use xray_spawn::{AlifeObject, AlifeObjectInherited, Shape};
use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_math::glam::{DVec3, Vec3};

use crate::build::level_build_part_box::LevelBuildPartBox;
use crate::build::level_build_parts::LevelBuildParts;
use crate::instance::level_instance_placement::LevelInstancePlacement;

/// Boxes of the ladders and breakables the Build will cut out of the placed library objects.
///
/// A packet matching one comes back with its placement; an object of its own would build it twice.
#[derive(Default)]
pub(crate) struct LevelInstanceCutouts {
  ladders: Vec<LevelBuildPartBox>,
  breakables: Vec<LevelBuildPartBox>,
}

impl LevelInstanceCutouts {
  /// Largest difference of a packet's box centre and half sizes from a part's, in metres.
  ///
  /// It is well above placement and rounding error, and below the gap between any two vanilla ladders or breakables.
  const TOLERANCE: f64 = 0.05;

  /// Cuts the parts out of `placements`, reading each placed object's file once.
  ///
  /// # Errors
  ///
  /// Returns an error when a placed object's file does not read, or a face names a missing surface, point or game
  /// material.
  pub(crate) fn of(placements: &[LevelInstancePlacement], game_materials: &GameMtlFile) -> XrfResult<Self> {
    let mut objects: HashMap<&PathBuf, EditableObjectFile> = HashMap::new();
    let mut ladders: LevelBuildParts = LevelBuildParts::new(GameMtlMaterial::FLAG_CLIMABLE);
    let mut breakables: LevelBuildParts = LevelBuildParts::new(GameMtlMaterial::FLAG_BREAKABLE);

    for placement in placements {
      if !objects.contains_key(&placement.path) {
        objects.insert(&placement.path, EditableObjectFile::read_from_path(&placement.path)?);
      }

      let object: &EditableObjectFile = &objects[&placement.path];
      let placed: EditableSceneObject = EditableSceneObject {
        object: EditableCustomObject::new(placement.object.clone(), placement.transform),
        reference: placement.reference.clone(),
        flags: 0,
      };

      ladders.add_object(&placed, object, game_materials)?;
      breakables.add_object(&placed, object, game_materials)?;
    }

    Ok(Self {
      ladders: Self::get_boxes(&ladders),
      breakables: Self::get_boxes(&breakables),
    })
  }

  /// Returns whether a placement makes `entity` again: a ladder matching a part's box but for its thickness, or a
  /// breakable at a part's box centre.
  ///
  /// Thickness is ignored because the SDK's library has flat ladders that GSC built up to 20 cm thick.
  pub(crate) fn is_made(&self, entity: &AlifeObject) -> bool {
    let position: DVec3 = Vec3::from(entity.header.position).as_dvec3();

    match &entity.inherited {
      AlifeObjectInherited::CseAlifeObjectClimable(climable) => {
        let [Shape::Box(shape)] = climable.base.shape.as_slice() else {
          return false;
        };
        let half: [f64; 3] =
          Self::sorted([shape.x_axis, shape.y_axis, shape.z_axis].map(|axis| f64::from(axis.length())));

        self.ladders.iter().any(|part| {
          Self::is_near(part.centre, position) && Self::is_near_outline(&Self::sorted(part.half.to_array()), &half)
        })
      }
      AlifeObjectInherited::CseAlifeObjectBreakable(_) => {
        self.breakables.iter().any(|part| Self::is_near(part.centre, position))
      }
      _ => false,
    }
  }

  /// Fits a box to each part, skipping one whose corners hold none.
  fn get_boxes(parts: &LevelBuildParts) -> Vec<LevelBuildPartBox> {
    parts
      .group()
      .parts
      .iter()
      .filter_map(|part| parts.fit_box(part))
      .collect()
  }

  fn is_near(first: DVec3, second: DVec3) -> bool {
    (first - second).abs().cmple(DVec3::splat(Self::TOLERANCE)).all()
  }

  /// Returns whether two boxes agree in all but thickness, given their half sizes thinnest first.
  fn is_near_outline(first: &[f64; 3], second: &[f64; 3]) -> bool {
    first[1..]
      .iter()
      .zip(&second[1..])
      .all(|(first, second)| (first - second).abs() <= Self::TOLERANCE)
  }

  fn sorted(mut values: [f64; 3]) -> [f64; 3] {
    values.sort_unstable_by(f64::total_cmp);
    values
  }
}
