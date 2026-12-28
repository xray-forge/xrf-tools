use xray_editable_object::{EditableObjectFile, EditableSurface};
use xray_shaders::{ShaderCompilerFile, ShaderCompilerShader};
use xrf_collections::HashMap;
use xrf_vfs::XraySearch;

use crate::scene::{SceneObjectParts, SceneSurfaceKind};

/// Classifies the surfaces of a scene's library objects by [`SceneSurfaceKind`].
pub(crate) struct SceneSurfaceKinds {
  /// Compiler shader library of the game data. Without one that reads, no surface is a collision one.
  library: Option<ShaderCompilerFile>,
}

impl SceneSurfaceKinds {
  /// Prefix of the SDK's marker textures, which no real game surface uses: `prop_fake_nosun`, `prop_fake_occ`,
  /// `prop_fake_sound`, `prop_fake_kollision`, `prop_fake_ladder`, `prop_fake_dead` and `prop_fake_bed_fireplace`.
  const EDITOR_TEXTURE_PREFIX: &'static str = "prop\\prop_fake_";

  /// Creates a classifier from a compiler shader `library`.
  pub(crate) fn new(library: Option<ShaderCompilerFile>) -> Self {
    Self { library }
  }

  /// Creates a classifier from the compiler shader library in `game`, logging one that does not read. Without a
  /// library, no surface is a collision one.
  pub(crate) fn open(game: &XraySearch) -> Self {
    let library: Option<ShaderCompilerFile> = match game.find(ShaderCompilerFile::FILE_NAME) {
      Ok(Some(_)) => game
        .read(ShaderCompilerFile::FILE_NAME)
        .and_then(ShaderCompilerFile::read_from_bytes)
        .inspect_err(|error| {
          log::warn!("The scene's compiler shaders do not read, so every surface is drawn: {error}");
        })
        .ok(),
      Ok(None) => None,
      Err(error) => {
        log::warn!("The scene's compiler shaders cannot be looked for, so every surface is drawn: {error}");
        None
      }
    };

    Self::new(library)
  }

  /// Returns the kind of `surface`: collision when its compiler shader renders nothing, else editor-only when its
  /// texture is a marker, else drawn.
  pub(crate) fn get_kind(&self, surface: &EditableSurface) -> SceneSurfaceKind {
    let is_collision: bool = self
      .library
      .as_ref()
      .and_then(|library| library.find_shader(&surface.compiler_shader))
      .is_some_and(|shader: &ShaderCompilerShader| !shader.is_rendered());
    let is_marked: bool = surface
      .texture
      .get(..Self::EDITOR_TEXTURE_PREFIX.len())
      .is_some_and(|prefix| prefix.eq_ignore_ascii_case(Self::EDITOR_TEXTURE_PREFIX));

    if is_collision {
      SceneSurfaceKind::Collision
    } else if is_marked {
      SceneSurfaceKind::EditorOnly
    } else {
      SceneSurfaceKind::Drawn
    }
  }

  /// Splits `object` into a part for each of `kinds` it has faces of, each part being the object without the other
  /// kinds' faces.
  ///
  /// An object of a single kind is kept whole, regardless of `kinds`.
  pub(crate) fn split(&self, object: EditableObjectFile, kinds: &[SceneSurfaceKind]) -> SceneObjectParts {
    // Owned, because the last part takes the object.
    let surface_kinds: HashMap<String, SceneSurfaceKind> = object
      .surfaces
      .iter()
      .flatten()
      .map(|surface| (surface.name.clone(), self.get_kind(surface)))
      .collect();
    let kind_of = |name: &str| surface_kinds.get(name).copied().unwrap_or(SceneSurfaceKind::Drawn);
    let held: Vec<SceneSurfaceKind> = SceneSurfaceKind::ALL
      .into_iter()
      .filter(|kind| Self::has_faces(&object, |name| kind_of(name) == *kind))
      .collect();
    let mut parts: SceneObjectParts = SceneObjectParts::default();

    match held.as_slice() {
      [] => parts.insert(SceneSurfaceKind::Drawn, object),
      [kind] => parts.insert(*kind, object),
      _ => {
        let asked: Vec<SceneSurfaceKind> = held.into_iter().filter(|kind| kinds.contains(kind)).collect();

        // The last part takes the object itself, so at most one extra copy is held at a time.
        if let Some((last, rest)) = asked.split_last() {
          for kind in rest {
            parts.insert(*kind, Self::keep(object.clone(), |name| kind_of(name) == *kind));
          }

          parts.insert(*last, Self::keep(object, |name| kind_of(name) == *last));
        }
      }
    }

    parts
  }

  /// Returns `part` with only the faces of the surfaces for which `is_kept` holds.
  fn keep(mut part: EditableObjectFile, is_kept: impl Fn(&str) -> bool) -> EditableObjectFile {
    for mesh in part.meshes.iter_mut().flatten() {
      mesh
        .surface_faces
        .retain(|surface_faces| is_kept(&surface_faces.surface));
    }

    part
  }

  /// Returns whether a mesh of `object` has a face of a surface for which `is_counted` holds.
  fn has_faces(object: &EditableObjectFile, is_counted: impl Fn(&str) -> bool) -> bool {
    object.meshes.iter().flatten().any(|mesh| {
      mesh
        .surface_faces
        .iter()
        .any(|surface_faces| !surface_faces.faces.is_empty() && is_counted(&surface_faces.surface))
    })
  }
}
