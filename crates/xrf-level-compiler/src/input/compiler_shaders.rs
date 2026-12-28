use xray_level::{BuildPrjFace, BuildPrjFile, BuildPrjMuModel};
use xray_shaders::{ShaderCompilerFile, ShaderCompilerShader};
use xrf_error::{XrfError, XrfResult};

/// Compiler shader of each `build.prj` material, found by name in the library (`post_process_materials`).
#[derive(Clone, Debug)]
pub struct CompilerShaders {
  by_material: Vec<Option<ShaderCompilerShader>>,
}

impl CompilerShaders {
  /// Index of a material with no compiler shader, such as a glow's.
  pub const NONE: u16 = u16::MAX;

  /// Resolves every material of `project` in `library`.
  ///
  /// # Errors
  ///
  /// Returns an error naming a material whose compiler shader the project lacks, or every compiler shader the library
  /// lacks; the SDK compilers assert on both.
  pub fn resolve(project: &BuildPrjFile, library: &ShaderCompilerFile) -> XrfResult<Self> {
    let mut missing: Vec<&str> = Vec::new();
    let mut by_material: Vec<Option<ShaderCompilerShader>> = Vec::with_capacity(project.materials.len());

    for (index, material) in project.materials.iter().enumerate() {
      if material.compiler_shader == Self::NONE {
        by_material.push(None);
        continue;
      }

      let Some(name) = project.compiler_shaders.get(usize::from(material.compiler_shader)) else {
        return Err(XrfError::invalid(format!(
          "build.prj material {index} names compiler shader {} of {}, which it does not hold",
          material.compiler_shader,
          project.compiler_shaders.len()
        )));
      };

      match library.find_shader(&name.name.value) {
        Some(shader) => by_material.push(Some(shader.clone())),
        None => {
          missing.push(&name.name.value);
          by_material.push(None);
        }
      }
    }

    missing.sort_unstable();
    missing.dedup();

    match missing.as_slice() {
      [] => Ok(Self { by_material }),
      names => Err(XrfError::not_found(format!(
        "build.prj names compiler shaders the library lacks: {}",
        names.join(", ")
      ))),
    }
  }

  /// Returns the compiler shader of `material`, or `None` when it has none or the project lacks the material.
  pub fn get(&self, material: u16) -> Option<&ShaderCompilerShader> {
    self.by_material.get(usize::from(material)).and_then(Option::as_ref)
  }

  /// Returns the compiler shader of face `number` of multi-use model `model`, which xrLC reads without a check.
  ///
  /// # Errors
  ///
  /// Returns an error when the face's material has no compiler shader or is missing from the project.
  pub fn require(
    &self,
    model: &BuildPrjMuModel,
    number: usize,
    face: &BuildPrjFace,
  ) -> XrfResult<&ShaderCompilerShader> {
    self.get(face.material).ok_or_else(|| {
      XrfError::invalid(format!(
        "Multi-use model {} face {number} is of material {}, which has no compiler shader",
        model.name, face.material
      ))
    })
  }
}
