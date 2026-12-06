use std::path::{Path, PathBuf};

use xrf_error::{XrfError, XrfResult};
use xrf_extension::{XrayExtension, XrayExtensionOf};
use xrf_utils::format_path;

use crate::source::{
  ShaderRenderer, XrayShaderCompiler, XrayShaderImport, XrayShaderImportReference, XrayShaderLoadError,
  XrayShaderSourceLoader,
};

/// A fully resolved X-Ray shader source file and its nested imports.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct XrayShader {
  imports: Vec<XrayShaderImport>,
  path: PathBuf,
  source: Vec<u8>,
}

impl XrayShader {
  /// File extensions the engine treats as renderer shader sources.
  pub const SOURCE_FILE_EXTENSIONS: &[XrayExtension] = &[
    XrayExtension::H,
    XrayExtension::Vs,
    XrayExtension::Ps,
    XrayExtension::Cs,
    XrayExtension::Hs,
    XrayExtension::Ds,
    XrayExtension::Gs,
  ];

  /// Whether a name has a shader source extension recognized by the engine.
  ///
  /// Takes the engine identity rather than a `Path` because that is what every caller holds: a shader tree is enumerated
  /// through the VFS, whose listings are logical paths, and the one caller passes a listing's name straight in.
  pub fn is_source_path(name: &str) -> bool {
    XrayExtensionOf::of(name)
      .known()
      .is_some_and(|extension| Self::SOURCE_FILE_EXTENSIONS.contains(&extension))
  }

  /// Load a shader and recursively resolve all of its renderer-specific
  /// imports through the provided source loader.
  pub fn load<P, L>(
    path: P,
    renderer: ShaderRenderer,
    shaders_root: &Path,
    loader: &L,
  ) -> Result<Self, XrayShaderLoadError>
  where
    P: AsRef<Path>,
    L: XrayShaderSourceLoader,
  {
    let mut active_paths: Vec<PathBuf> = Vec::new();

    Self::load_from_path(path.as_ref(), renderer, shaders_root, loader, &mut active_paths)
  }

  /// Compile this resolved shader through a renderer-specific compiler.
  pub fn compile<C>(&self, renderer: ShaderRenderer, compiler: &C) -> XrfResult
  where
    C: XrayShaderCompiler,
  {
    compiler.compile(self, renderer)
  }

  pub fn imports(&self) -> &[XrayShaderImport] {
    &self.imports
  }

  pub fn path(&self) -> &Path {
    &self.path
  }

  pub fn source(&self) -> &[u8] {
    &self.source
  }

  fn load_from_path<L>(
    path: &Path,
    renderer: ShaderRenderer,
    shaders_root: &Path,
    loader: &L,
    active_paths: &mut Vec<PathBuf>,
  ) -> Result<Self, XrayShaderLoadError>
  where
    L: XrayShaderSourceLoader,
  {
    let Some(source) = loader.load_source(path).map_err(XrayShaderLoadError::Read)? else {
      return Err(XrayShaderLoadError::Missing(XrfError::new_not_found_error(format!(
        "Shader source was not found: {}",
        format_path(path)
      ))));
    };

    Self::load_from_source(path, source, renderer, shaders_root, loader, active_paths)
  }

  fn load_from_source<L>(
    path: &Path,
    source: Vec<u8>,
    renderer: ShaderRenderer,
    shaders_root: &Path,
    loader: &L,
    active_paths: &mut Vec<PathBuf>,
  ) -> Result<Self, XrayShaderLoadError>
  where
    L: XrayShaderSourceLoader,
  {
    if active_paths.iter().any(|active_path| active_path == path) {
      return Err(XrayShaderLoadError::Cycle(XrfError::new_invalid_error(format!(
        "Shader include cycle reaches {}",
        format_path(path)
      ))));
    }

    active_paths.push(path.to_path_buf());

    let imports: Vec<XrayShaderImportReference> =
      XrayShaderImportReference::parse_all(path, renderer, &source).map_err(XrayShaderLoadError::Syntax)?;
    let mut resolved_imports: Vec<XrayShaderImport> = Vec::with_capacity(imports.len());

    for import in imports {
      let shader: Self = Self::load_import(path, &import, renderer, shaders_root, loader, active_paths)?;

      resolved_imports.push(XrayShaderImport::from_reference(import, shader));
    }

    active_paths.pop();

    Ok(Self {
      imports: resolved_imports,
      path: path.to_path_buf(),
      source,
    })
  }

  fn load_import<L>(
    source_path: &Path,
    import: &XrayShaderImportReference,
    renderer: ShaderRenderer,
    shaders_root: &Path,
    loader: &L,
    active_paths: &mut Vec<PathBuf>,
  ) -> Result<Self, XrayShaderLoadError>
  where
    L: XrayShaderSourceLoader,
  {
    for candidate in renderer.include_candidate_paths(shaders_root, import.path()) {
      if let Some(source) = loader.load_source(&candidate).map_err(XrayShaderLoadError::Read)? {
        return Self::load_from_source(&candidate, source, renderer, shaders_root, loader, active_paths);
      }
    }

    Err(XrayShaderLoadError::Missing(XrfError::new_not_found_error(format!(
      "Shader {} includes missing file '{}' on line {}",
      format_path(source_path),
      import.path(),
      import.line_number()
    ))))
  }
}

#[cfg(test)]
mod tests {
  use std::collections::HashMap;
  use std::path::{Path, PathBuf};

  use xrf_error::{XrfError, XrfResult};
  use xrf_extension::XrayExtension;

  use crate::source::{
    ShaderRenderer, XrayShader, XrayShaderLoadError, XrayShaderPlaceholderCompiler, XrayShaderSourceLoader,
  };

  struct TestSourceLoader {
    sources: HashMap<PathBuf, Vec<u8>>,
  }

  impl TestSourceLoader {
    fn with_sources(sources: impl IntoIterator<Item = (PathBuf, Vec<u8>)>) -> Self {
      Self {
        sources: sources.into_iter().collect(),
      }
    }
  }

  impl XrayShaderSourceLoader for TestSourceLoader {
    fn load_source(&self, path: &Path) -> XrfResult<Option<Vec<u8>>> {
      Ok(self.sources.get(path).cloned())
    }
  }

  #[test]
  fn loads_nested_renderer_imports() -> XrfResult {
    let root: &Path = Path::new("shaders");
    let main_path: PathBuf = root.join("r3/main.ps");
    let common_path: PathBuf = root.join("r3/common.h");
    let loader: TestSourceLoader = TestSourceLoader::with_sources([
      (main_path.clone(), b"#include \"common.h\"\n".to_vec()),
      (common_path.clone(), b"float value;\n".to_vec()),
    ]);

    let shader: XrayShader = XrayShader::load(&main_path, ShaderRenderer::DirectX11, root, &loader)?;

    assert_eq!(shader.path(), main_path);
    assert_eq!(shader.imports().len(), 1);
    assert_eq!(shader.imports()[0].path(), "common.h");
    assert_eq!(shader.imports()[0].shader().path(), common_path);

    Ok(())
  }

  #[test]
  fn supports_directx_root_include_fallback() -> XrfResult {
    let root: &Path = Path::new("shaders");
    let main_path: PathBuf = root.join("r3/main.ps");
    let common_path: PathBuf = root.join("shared/common.h");
    let loader: TestSourceLoader = TestSourceLoader::with_sources([
      (main_path.clone(), b"#include \"shared/common.h\"\n".to_vec()),
      (common_path.clone(), b"float value;\n".to_vec()),
    ]);

    let shader: XrayShader = XrayShader::load(&main_path, ShaderRenderer::DirectX11, root, &loader)?;

    assert_eq!(shader.imports()[0].shader().path(), common_path);

    Ok(())
  }

  #[test]
  fn follows_renderer_specific_include_rules() -> XrfResult {
    let root: &Path = Path::new("shaders");
    let directx_path: PathBuf = root.join("r3/directx.ps");
    let directx_common_path: PathBuf = root.join("r3/common.h");
    let opengl_path: PathBuf = root.join("gl/opengl.ps");
    let loader: TestSourceLoader = TestSourceLoader::with_sources([
      (
        directx_path.clone(),
        b"//#include \"commented.h\"\n# include <common.h>\n".to_vec(),
      ),
      (directx_common_path.clone(), b"float value;\n".to_vec()),
      (opengl_path.clone(), b"//#include \"commented.h\"\n".to_vec()),
    ]);

    let directx_shader: XrayShader = XrayShader::load(&directx_path, ShaderRenderer::DirectX11, root, &loader)?;
    let opengl_result = XrayShader::load(&opengl_path, ShaderRenderer::OpenGl, root, &loader);

    assert_eq!(directx_shader.imports().len(), 1);
    assert_eq!(directx_shader.imports()[0].shader().path(), directx_common_path);
    assert!(matches!(opengl_result, Err(XrayShaderLoadError::Missing(_))));

    Ok(())
  }

  #[test]
  fn reports_invalid_imports_and_cycles() {
    let root: &Path = Path::new("shaders");
    let invalid_path: PathBuf = root.join("gl/invalid.ps");
    let first_path: PathBuf = root.join("gl/first.h");
    let second_path: PathBuf = root.join("gl/second.h");
    let loader: TestSourceLoader = TestSourceLoader::with_sources([
      (invalid_path.clone(), b"#include invalid.h\n".to_vec()),
      (first_path.clone(), b"#include \"second.h\"\n".to_vec()),
      (second_path, b"#include \"first.h\"\n".to_vec()),
    ]);

    let invalid_result = XrayShader::load(&invalid_path, ShaderRenderer::OpenGl, root, &loader);
    let cycle_result = XrayShader::load(&first_path, ShaderRenderer::OpenGl, root, &loader);

    assert!(matches!(invalid_result, Err(XrayShaderLoadError::Syntax(_))));
    assert!(matches!(cycle_result, Err(XrayShaderLoadError::Cycle(_))));
  }

  #[test]
  fn compiler_placeholder_reports_that_compilation_is_not_implemented() -> XrfResult {
    let root: &Path = Path::new("shaders");
    let path: PathBuf = root.join("r3/main.ps");
    let loader: TestSourceLoader = TestSourceLoader::with_sources([(path.clone(), b"float value;\n".to_vec())]);
    let shader: XrayShader = XrayShader::load(&path, ShaderRenderer::DirectX11, root, &loader)?;
    let result = shader.compile(ShaderRenderer::DirectX11, &XrayShaderPlaceholderCompiler);

    assert!(matches!(result, Err(XrfError::NotImplemented { .. })));

    Ok(())
  }

  #[test]
  fn recognizes_every_compiled_source_spelling_without_case() {
    for extension in XrayShader::SOURCE_FILE_EXTENSIONS {
      assert!(XrayShader::is_source_path(&format!("shaders\\r3\\model.{extension}")));
      assert!(XrayShader::is_source_path(&format!(
        "shaders\\r3\\model.{}",
        extension.as_str().to_uppercase()
      )));
    }
  }

  #[test]
  fn a_script_is_not_a_source_and_neither_is_anything_else_beside_them() {
    // Scripts are Lua the renderer runs, not HLSL it compiles, so the two sets stay apart.
    assert!(!XrayShader::is_source_path("shaders\\r3\\basic.s"));
    assert!(!XrayShader::is_source_path("shaders\\r3\\basic.s_"));
    assert!(!XrayShader::is_source_path("shaders\\r3\\readme.txt"));
    assert!(!XrayShader::is_source_path("shaders\\r3\\notes"));
  }

  #[test]
  fn a_name_merely_ending_in_a_source_spelling_is_not_a_source() {
    assert!(!XrayShader::is_source_path("shaders\\r3\\lightps"));
    assert!(!XrayShader::is_source_path("shaders\\r3\\model.myps"));
  }

  #[test]
  fn the_script_spelling_is_the_one_whose_whole_name_the_engine_ships() {
    assert!(XrayExtension::S.matches("shaders\\r1\\.s"));
    assert!(!XrayShader::SOURCE_FILE_EXTENSIONS.contains(&XrayExtension::S));
  }
}
