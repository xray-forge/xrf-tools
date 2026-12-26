use xrf_renderer_contract::RenderSpawnCategory;

use crate::scene::render::scene_render_id::{SCENE_RENDER_COLLISION_BIT, SCENE_RENDER_EDITOR_BIT};

/// Kind of a library object's surface.
///
/// Each kind is a separate model, named after the object's reference, with the kind's bit set in the object's id. Each
/// has a separate group, so the page switches a kind by its group.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SceneSurfaceKind {
  /// Surface the game draws, in the object's main model.
  Drawn,
  /// Surface the compiler shader leaves out of the level's visuals (`Shader_xrLC::bRendering` clear), kept only for
  /// collision, such as a tree's hull, or for shadows.
  Collision,
  /// Surface with one of the SDK's marker textures (`prop\prop_fake_*`), which a player never sees: a sun blocker, an
  /// occluder's sheet, a ladder or a collision hull.
  EditorOnly,
}

impl SceneSurfaceKind {
  /// Every kind, the drawn one first.
  pub(crate) const ALL: [Self; 3] = [Self::Drawn, Self::Collision, Self::EditorOnly];

  /// Returns the kind of the model `name` by its suffix, or [`Self::Drawn`] without one.
  pub(crate) fn of_model(name: &str) -> Self {
    Self::ALL
      .into_iter()
      .find(|kind| !kind.get_suffix().is_empty() && name.ends_with(kind.get_suffix()))
      .unwrap_or(Self::Drawn)
  }

  /// Returns the name of this kind's model of the library object `reference`.
  pub(crate) fn format_model_name(self, reference: &str) -> String {
    format!("{reference}{}", self.get_suffix())
  }

  /// Returns the library object reference in this kind's model `name`.
  pub(crate) fn get_reference(self, name: &str) -> &str {
    name.strip_suffix(self.get_suffix()).unwrap_or(name)
  }

  /// Returns the bit this kind sets in the object's scene render id.
  pub(crate) const fn get_render_bit(self) -> u32 {
    match self {
      Self::Drawn => 0,
      Self::Collision => SCENE_RENDER_COLLISION_BIT,
      Self::EditorOnly => SCENE_RENDER_EDITOR_BIT,
    }
  }

  /// Returns the renderer group of this kind's models.
  ///
  /// The main model is in the props group, which the page never hides. The other kinds use the weapons and lamps
  /// groups, which nothing else in a scene uses.
  pub(crate) const fn get_category(self) -> RenderSpawnCategory {
    match self {
      Self::Drawn => RenderSpawnCategory::Props,
      Self::Collision => RenderSpawnCategory::Weapons,
      Self::EditorOnly => RenderSpawnCategory::Lamps,
    }
  }

  /// Returns the kind's position in [`Self::ALL`].
  pub(crate) const fn get_index(self) -> usize {
    self as usize
  }

  /// Returns the suffix added to the reference in the model's name, which no reference contains; empty for the main
  /// model.
  const fn get_suffix(self) -> &'static str {
    match self {
      Self::Drawn => "",
      Self::Collision => "#collision",
      Self::EditorOnly => "#editor",
    }
  }
}
