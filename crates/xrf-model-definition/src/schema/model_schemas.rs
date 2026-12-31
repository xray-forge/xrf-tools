use xrf_ltx_schema::LtxSchemaSet;

use crate::clip_set::clip_definition::ClipDefinition;
use crate::clip_set::clip_mark::ClipMark;
use crate::clip_set::clip_set_definition::ClipSetDefinition;
use crate::model::material_remap::MaterialRemap;
use crate::model::model_definition::ModelDefinition;
use crate::model::model_provenance::ModelProvenance;
use crate::rig::rig_bone::RigBone;
use crate::rig::rig_definition::RigDefinition;
use crate::rig::rig_joint::RigJoint;

/// Schemas of the kinds `model`, `rig` and `clip_set`.
pub struct ModelSchemas;

impl ModelSchemas {
  /// Directory of the definition files that a game reads, beside its models.
  pub const DIRECTORY: &'static str = "meshes";
  const KINDS: [&'static str; 3] = [ModelDefinition::KIND, RigDefinition::KIND, ClipSetDefinition::KIND];

  /// Creates the schemas. `LtxSchemaWriter` of `xrf-ltx-schema` writes them as a file.
  pub fn create() -> LtxSchemaSet {
    let mut schemas: LtxSchemaSet = LtxSchemaSet::default();

    schemas.insert(ModelDefinition::KIND, ModelDefinition::describe());
    schemas.insert(MaterialRemap::SCHEMA, MaterialRemap::describe());
    schemas.insert(ModelProvenance::SCHEMA, ModelProvenance::describe());
    schemas.insert(RigDefinition::KIND, RigDefinition::describe());
    schemas.insert(RigBone::SCHEMA, RigBone::describe());
    schemas.insert(RigJoint::SCHEMA, RigJoint::describe());
    schemas.insert(ClipSetDefinition::KIND, ClipSetDefinition::describe());
    schemas.insert(ClipDefinition::SCHEMA, ClipDefinition::describe());
    schemas.insert(ClipMark::SCHEMA, ClipMark::describe());

    schemas
  }

  /// Returns whether a header names a kind of definition that models have. X-Ray's own files may lie beside the models.
  pub fn is_definition_file(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes).lines().any(|line| {
      line
        .trim_start_matches('\u{feff}')
        .trim_start()
        .trim_start_matches('!')
        .strip_prefix('[')
        .and_then(|it| it.split_once('.'))
        .is_some_and(|(kind, _)| Self::KINDS.contains(&kind))
    })
  }
}
