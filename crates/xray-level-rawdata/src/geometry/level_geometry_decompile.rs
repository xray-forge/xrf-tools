use xray_editable_level::{
  EditableCustomObject, EditableObjectPart, EditablePortalObject, EditableSceneObject, EditableSectorObject,
};

use crate::geometry::level_decompiled_object::LevelDecompiledObject;
use crate::geometry::level_geometry_stats::LevelGeometryStats;
use crate::instance::level_instance_placement::LevelInstancePlacement;
use crate::instance::level_tree_match::LevelTreeMatch;
use crate::level_decompile_context::LevelDecompileContext;
use crate::provenance::level_scene_finding::LevelSceneFinding;
use crate::scene::level_scene_texture_file::LevelSceneTextureFile;

/// Decompiled geometry of a level: the objects to write, and the scene objects, sectors and portals for them.
#[derive(Clone, Debug, PartialEq)]
pub struct LevelGeometryDecompile {
  pub objects: Vec<LevelDecompiledObject>,
  pub scene_objects: EditableObjectPart<EditableSceneObject>,
  /// Sectors by compiled index; empty, like the portals, when any sector draws nothing.
  pub sectors: EditableObjectPart<EditableSectorObject>,
  pub portals: EditableObjectPart<EditablePortalObject>,
  pub stats: LevelGeometryStats,
  /// Library objects placed by reference, whose files the scene needs beside it.
  pub instances: Vec<LevelInstancePlacement>,
  /// Library trees placed instead of tree models.
  pub trees: Vec<LevelTreeMatch>,
  /// Impostor strips of the tree models and library trees, which the Build loads.
  pub textures: Vec<LevelSceneTextureFile>,
  /// Sectors, impostors, occluders, ladders and breakables refused, with the reasons.
  pub findings: Vec<LevelSceneFinding>,
  /// Names of the spawn packets the objects stand for; the Build writes them again, so they need no spawn point.
  pub folded_entities: Vec<String>,
}

impl LevelGeometryDecompile {
  /// Adds `object` and a scene object placing it at its transform, and reserves its reference in `context`.
  pub(super) fn place(&mut self, object: LevelDecompiledObject, context: &mut LevelDecompileContext) {
    context.names.reserve(&object.reference);
    self.scene_objects.objects.push(EditableSceneObject {
      object: EditableCustomObject::new(object.reference.clone(), object.transform),
      reference: object.reference.clone(),
      flags: 0,
    });
    self.objects.push(object);
  }

  /// Adds `object` without a scene object placing it, and reserves its reference in `context`.
  pub(super) fn add_unplaced(&mut self, object: LevelDecompiledObject, context: &mut LevelDecompileContext) {
    context.names.reserve(&object.reference);
    self.objects.push(object);
  }
}
