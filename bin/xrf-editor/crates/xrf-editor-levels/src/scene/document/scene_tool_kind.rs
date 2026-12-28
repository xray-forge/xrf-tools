use serde::{Deserialize, Serialize};
use xray_editable_level::{
  EditableAiMapTool, EditableDetailObjectTool, EditableFogVolumeObject, EditableGlowObject, EditableGroupTool,
  EditableLevelPart, EditableLightObject, EditablePartObject, EditableParticleObject, EditablePortalObject,
  EditableSceneObject, EditableSectorObject, EditableShapeObject, EditableSoundEnvironmentObject,
  EditableSoundSourceObject, EditableSpawnPointObject, EditableTextPart, EditableToolObject, EditableWallmarkTool,
  EditableWayObject,
};

use crate::scene::{SceneFinding, SceneFindingKind, SceneToolFormat};

/// Level Editor tool, named by its part files.
///
/// Variants follow the editor's class ids (`ObjClassID`), the order it lists its tools in. Each crosses IPC as its part
/// file name, set per variant because no case convention spells `ps` or `sound_src`.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SceneToolKind {
  /// Groups of other tools' objects, `OBJCLASS_GROUP`.
  #[serde(rename = "group")]
  Group,
  /// Light flares, `OBJCLASS_GLOW`.
  #[serde(rename = "glow")]
  Glow,
  /// Placed library objects, `OBJCLASS_SCENEOBJECT`.
  #[serde(rename = "scene_object")]
  SceneObject,
  /// Lights, `OBJCLASS_LIGHT`.
  #[serde(rename = "light")]
  Light,
  /// Shapes, `OBJCLASS_SHAPE`.
  #[serde(rename = "shape")]
  Shape,
  /// Placed sounds, `OBJCLASS_SOUND_SRC`.
  #[serde(rename = "sound_src")]
  SoundSource,
  /// Spawn points, `OBJCLASS_SPAWNPOINT`.
  #[serde(rename = "spawn")]
  Spawn,
  /// Patrol paths, `OBJCLASS_WAY`.
  #[serde(rename = "way")]
  Way,
  /// Sectors, `OBJCLASS_SECTOR`.
  #[serde(rename = "sector")]
  Sector,
  /// Portals, `OBJCLASS_PORTAL`.
  #[serde(rename = "portal")]
  Portal,
  /// Reverb volumes, `OBJCLASS_SOUND_ENV`.
  #[serde(rename = "sound_env")]
  SoundEnvironment,
  /// Placed particle effects, `OBJCLASS_PS`.
  #[serde(rename = "ps")]
  Particle,
  /// Detail objects, `OBJCLASS_DO`.
  #[serde(rename = "detail_object")]
  DetailObject,
  /// AI map, `OBJCLASS_AIMAP`.
  #[serde(rename = "ai_map")]
  AiMap,
  /// Wall marks, `OBJCLASS_WM`.
  #[serde(rename = "wallmark")]
  Wallmark,
  /// Fog volumes, `OBJCLASS_FOG_VOL`.
  #[serde(rename = "fog_volume")]
  FogVolume,
}

impl SceneToolKind {
  /// Every tool of the CoP SDK's editor that saves a part, in the editor's order.
  pub(crate) const ALL: [Self; 16] = [
    Self::Group,
    Self::Glow,
    Self::SceneObject,
    Self::Light,
    Self::Shape,
    Self::SoundSource,
    Self::Spawn,
    Self::Way,
    Self::Sector,
    Self::Portal,
    Self::SoundEnvironment,
    Self::Particle,
    Self::DetailObject,
    Self::AiMap,
    Self::Wallmark,
    Self::FogVolume,
  ];

  /// Returns the tool whose part files carry `name`, or `None` for one the editor does not save.
  pub(crate) fn of(name: &str) -> Option<Self> {
    Self::ALL.into_iter().find(|kind| kind.get_name() == name)
  }

  /// Returns the tool's position in [`Self::ALL`], which is the variants' declaration order.
  pub(crate) const fn get_ordinal(self) -> u32 {
    self as u32
  }

  /// Returns whether each tool of [`Self::ALL`] is at its own ordinal, which helper ids and switches rely on.
  const fn is_ordered() -> bool {
    let mut place: usize = 0;

    while place < Self::ALL.len() {
      if Self::ALL[place] as usize != place {
        return false;
      }

      place += 1;
    }

    true
  }

  /// Returns the tool's `ClassName`, which names its part files.
  pub(crate) fn get_name(self) -> &'static str {
    match self {
      Self::SceneObject => EditableSceneObject::TOOL_NAME,
      Self::Sector => EditableSectorObject::TOOL_NAME,
      Self::Portal => EditablePortalObject::TOOL_NAME,
      Self::Light => EditableLightObject::TOOL_NAME,
      Self::Glow => EditableGlowObject::TOOL_NAME,
      Self::Spawn => EditableSpawnPointObject::TOOL_NAME,
      Self::Shape => EditableShapeObject::TOOL_NAME,
      Self::Way => EditableWayObject::TOOL_NAME,
      Self::Particle => EditableParticleObject::TOOL_NAME,
      Self::SoundSource => EditableSoundSourceObject::TOOL_NAME,
      Self::SoundEnvironment => EditableSoundEnvironmentObject::TOOL_NAME,
      Self::FogVolume => EditableFogVolumeObject::TOOL_NAME,
      Self::Group => EditableGroupTool::TOOL_NAME,
      Self::AiMap => EditableAiMapTool::TOOL_NAME,
      Self::DetailObject => EditableDetailObjectTool::TOOL_NAME,
      Self::Wallmark => EditableWallmarkTool::TOOL_NAME,
    }
  }

  /// Returns the format of the tool's part.
  pub(crate) fn get_format(self) -> SceneToolFormat {
    match self.get_binary_class() {
      Some(_) => SceneToolFormat::Binary,
      None => SceneToolFormat::Object,
    }
  }

  /// Returns a finding when the editor would not load `part`, read from `file`, as this tool's part.
  ///
  /// The part can be of another tool's class or of another tool version, or hold an object of another class. Object
  /// contents are not read.
  pub(crate) fn check(self, file: &str, part: &EditableLevelPart) -> Option<SceneFinding> {
    match (part, self.get_binary_class()) {
      (EditableLevelPart::Binary(part), Some(class_id)) if part.class_id == class_id => None,
      (EditableLevelPart::Binary(part), _) => Some(self.report(
        SceneFindingKind::ForeignClass,
        file,
        format!(
          "Part is saved as chunks of class {}, which tool '{}' does not save",
          part.class_id,
          self.get_name()
        ),
      )),
      (EditableLevelPart::Text(_), Some(class_id)) => Some(self.report(
        SceneFindingKind::ForeignClass,
        file,
        format!(
          "Part is saved as text, where tool '{}' saves chunks of class {class_id}",
          self.get_name()
        ),
      )),
      (EditableLevelPart::Text(part), None) => self.check_text(file, part),
    }
  }

  /// Checks an object tool's text part against the tool's object type.
  fn check_text(self, file: &str, part: &EditableTextPart) -> Option<SceneFinding> {
    match self {
      Self::SceneObject => self.check_objects::<EditableSceneObject>(file, part),
      Self::Sector => self.check_objects::<EditableSectorObject>(file, part),
      Self::Portal => self.check_objects::<EditablePortalObject>(file, part),
      Self::Light => self.check_objects::<EditableLightObject>(file, part),
      Self::Glow => self.check_objects::<EditableGlowObject>(file, part),
      Self::Spawn => self.check_objects::<EditableSpawnPointObject>(file, part),
      Self::Shape => self.check_objects::<EditableShapeObject>(file, part),
      Self::Way => self.check_objects::<EditableWayObject>(file, part),
      Self::Particle => self.check_objects::<EditableParticleObject>(file, part),
      Self::SoundSource => self.check_objects::<EditableSoundSourceObject>(file, part),
      Self::SoundEnvironment => self.check_objects::<EditableSoundEnvironmentObject>(file, part),
      Self::FogVolume => self.check_objects::<EditableFogVolumeObject>(file, part),
      Self::Group => self.check_classes(file, part, EditableGroupTool::CLASS_ID),
      // `check` refuses a binary tool's text part before this.
      Self::AiMap | Self::DetailObject | Self::Wallmark => None,
    }
  }

  /// Checks an object tool's part as the editor's `LoadLTX` does before reading an object: the version in `[main]`,
  /// then each object's class.
  fn check_objects<T: EditableToolObject>(self, file: &str, part: &EditableTextPart) -> Option<SceneFinding> {
    match part.get_header(T::TOOL_VERSION_KEY) {
      Err(error) => Some(self.report(
        SceneFindingKind::Unreadable,
        file,
        format!("Part's [main] does not read: {error}"),
      )),
      Ok(Some(header)) if header.version != T::TOOL_VERSION => Some(self.report(
        SceneFindingKind::WrongVersion,
        file,
        format!(
          "Part holds tool version {}, where tool '{}' reads version {}",
          header.version,
          T::TOOL_NAME,
          T::TOOL_VERSION
        ),
      )),
      Ok(_) => self.check_classes(file, part, T::CLASS_ID),
    }
  }

  /// Returns a finding for the first object not of `class_id`, or for objects that do not read.
  fn check_classes(self, file: &str, part: &EditableTextPart, class_id: i32) -> Option<SceneFinding> {
    let objects: Vec<EditablePartObject<'_>> = match part.get_objects() {
      Ok(objects) => objects,
      Err(error) => {
        return Some(self.report(
          SceneFindingKind::Unreadable,
          file,
          format!("Part's objects do not read: {error}"),
        ));
      }
    };

    objects.iter().find_map(|object| match object.get_class_id() {
      Ok(class) if class == class_id => None,
      Ok(class) => Some(self.report(
        SceneFindingKind::ForeignClass,
        file,
        format!(
          "Object [{}] is of class {class}, not tool '{}''s {class_id}",
          object.section.get_name(),
          self.get_name()
        ),
      )),
      Err(error) => Some(self.report(
        SceneFindingKind::Unreadable,
        file,
        format!("Object [{}] names no class: {error}", object.section.get_name()),
      )),
    })
  }

  /// Returns the class id of a binary tool's data chunk, or `None` for an object tool, whose parts are text.
  fn get_binary_class(self) -> Option<u32> {
    match self {
      Self::AiMap => Some(EditableAiMapTool::CLASS_ID),
      Self::DetailObject => Some(EditableDetailObjectTool::CLASS_ID),
      Self::Wallmark => Some(EditableWallmarkTool::CLASS_ID),
      _ => None,
    }
  }

  /// Creates a finding for this tool's `file`.
  fn report(self, kind: SceneFindingKind, file: &str, message: String) -> SceneFinding {
    SceneFinding {
      kind,
      tool: self.get_name().to_owned(),
      file: Some(file.to_owned()),
      message,
    }
  }
}

// `get_ordinal` casts the variant, so the variants must follow the order of `ALL`.
const _: () = assert!(SceneToolKind::is_ordered());
