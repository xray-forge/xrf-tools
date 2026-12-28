use serde::Serialize;
use xray_shaders::ShaderBlender;

use crate::describe::shaders::archive_shaders_property::ArchiveShadersProperty;
use crate::describe::source::ArchiveDescribeSource;

/// One blender of the library, the definition behind a shader name.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ArchiveShadersBlender {
  /// Shader name that meshes, level surfaces and configs refer to.
  pub name: String,
  /// Class tag, which decides the compiled passes and the meaning of the properties.
  pub class: String,
  /// Format version of the class, which decides the order in which its `Load` reads the properties.
  pub version: u16,
  /// Name of the machine the SDK last saved the blender on, empty when none is stored.
  pub computer: String,
  /// Save time as the SDK stored it: a `u32` in an SDK format, not a known date.
  pub time: u32,
  pub properties: Vec<ArchiveShadersProperty>,
}

impl ArchiveShadersBlender {
  /// Describes every blender of a library, in name order.
  pub fn of_all<'a>(
    source: &ArchiveDescribeSource<'_>,
    blenders: impl Iterator<Item = &'a ShaderBlender>,
  ) -> Vec<Self> {
    let mut described: Vec<Self> = blenders
      .map(|blender| Self {
        name: blender.name.clone(),
        class: blender.class.tag(),
        version: blender.version,
        computer: blender.computer.clone(),
        time: blender.time,
        properties: ArchiveShadersProperty::of_all(source, &blender.properties),
      })
      .collect();

    described.sort_by(|left, right| left.name.cmp(&right.name));
    described
  }
}
