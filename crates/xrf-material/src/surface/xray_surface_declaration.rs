use serde::Serialize;

/// Shader that a surface's name resolves to, as the renderer reads it.
#[cfg_attr(feature = "typescript-bindings", derive(specta::Type))]
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum XraySurfaceDeclaration {
  /// The surface names no shader.
  Undeclared,
  /// No searched root has a `shaders.xr`.
  NoLibrary,
  /// The library was found but could not be parsed.
  Unreadable { reason: String },
  /// The library has no blender of that name.
  Undefined,
  /// The blender's class has no rule in this crate, such as a screen-space effect or a class added by a mod's renderer.
  Unmodelled { class: String },
  /// A renderer script, which the engine uses instead of the library when one exists (`CResourceManager::Create` calls
  /// `_lua_HasShader` first).
  Scripted {
    /// Logical path of the script.
    script: String,
    /// Script function of the pass described here, the one the engine compiles as the base element.
    function: String,
    /// Vertex program of that pass, such as `water_soft`.
    program: String,
    /// Whether the pass blends.
    is_blended: bool,
    /// Whether the pass asks for an alpha test, which on DX10 and DX11 happens only when the pixel shader calls `clip`.
    is_alpha_tested: bool,
    /// Whether the pass writes depth, which a wall mark does not.
    is_depth_written: bool,
    /// Whether the pass is a wall mark, which the engine draws with its own depth bias.
    is_wallmark: bool,
  },
  /// A blender, whose class decides the draw mode from these properties.
  Described {
    /// Class tag as spelled in `Blender_CLSID.h`, such as `MODEL`, `MODELEbB` or `LM_AREF`.
    class: String,
    /// Alpha switch of the class, or `None` for a class without one, drawn by its blending token or always opaque.
    is_alpha_used: Option<bool>,
    /// Authored `Alpha ref`, or the class's default when the file omits it; `None` for a class that writes none.
    alpha_reference: Option<u8>,
    /// `Strict sorting`, written by every class, which takes a model surface out of the deferred path.
    is_strict_sorting: bool,
  },
}
