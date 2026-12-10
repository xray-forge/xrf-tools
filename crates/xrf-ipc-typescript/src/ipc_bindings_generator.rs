use std::collections::BTreeSet;
use std::path::Path;

use specta::Types;
use tauri::Runtime;
use xrf_error::{XrfError, XrfResult};

use crate::collected::{CollectedCommands, CollectedConstants, CommandTypescript};
use crate::enumerations::Enumerations;
use crate::input::{IpcCommandSurface, MirrorImports};
use crate::render::{
  CommandModuleRenderer, GeneratedMirror, ModuleKind, PluginModule, TypeModuleRenderer, TypeOwnership,
};
use crate::typescript::TypeScriptFormat;
use crate::verify::{Surface, SurfaceDrift};

/// Generates the frontend's TypeScript mirror of an IPC command surface, and checks a committed one against it.
pub struct IpcBindingsGenerator {
  /// How the mirror's modules address each other and the runtime.
  imports: MirrorImports,
}

impl IpcBindingsGenerator {
  /// File stem of the module merging every plugin's signatures, beside the command modules.
  const SIGNATURES_MODULE: &'static str = "signatures";

  /// A generator of mirrors whose modules import as `imports` says.
  pub const fn new(imports: MirrorImports) -> Self {
    Self { imports }
  }

  /// Writes the mirror of `surfaces` at `output`, replacing the modules of its `types/` and `commands/`.
  ///
  /// # Errors
  ///
  /// When the output cannot be written, or before anything is written, when a module breaks an invariant: two types of
  /// one name, type modules importing each other, a foreign declaration with nowhere to live, two surfaces or
  /// declarations of one name, a module that does not parse, or a builder configured otherwise than its wrappers are
  /// rendered for.
  pub fn generate<R: Runtime>(&self, output: &Path, surfaces: &[IpcCommandSurface<R>]) -> XrfResult {
    self.render(surfaces)?.write(output)
  }

  /// Reports how the mirror committed at `committed` differs from what `surfaces` generate, writing nothing.
  ///
  /// # Errors
  ///
  /// When the mirror cannot be generated, or the committed one cannot be read back as TypeScript.
  pub fn verify<R: Runtime>(&self, committed: &Path, surfaces: &[IpcCommandSurface<R>]) -> XrfResult<SurfaceDrift> {
    let generated: GeneratedMirror = self.render(surfaces)?;

    Ok(Surface::read(&GeneratedMirror::read(committed)?)?.compare_to(&Surface::read(&generated)?))
  }

  /// Renders every module of the mirror of `surfaces`.
  fn render<R: Runtime>(&self, surfaces: &[IpcCommandSurface<R>]) -> XrfResult<GeneratedMirror> {
    let mut collected: CollectedCommands = Self::collect_commands(surfaces)?;
    let constants: CollectedConstants = CollectedConstants::collect(&mut collected.types)?;
    let types: Types = TypeScriptFormat::map(&collected.types)?;
    let enumerations: Enumerations = Enumerations::resolve(&collected.types, &types)?;
    let ownership: TypeOwnership<'_> = TypeOwnership::resolve(&types, &enumerations, &self.imports)?;
    let mut mirror: GeneratedMirror = GeneratedMirror::default();

    TypeModuleRenderer::new(&types, &ownership, &enumerations).render_all(&constants, &mut mirror)?;

    let renderer: CommandModuleRenderer<'_> = CommandModuleRenderer {
      ownership: &ownership,
      enumerations: &enumerations,
      imports: &self.imports,
    };
    let mut modules: Vec<PluginModule<'_>> = Vec::with_capacity(surfaces.len());
    let mut insert = |plugin: &'static str, kind: ModuleKind, source: String| {
      let module: PluginModule<'_> = PluginModule { plugin, kind };

      mirror.insert(GeneratedMirror::COMMANDS_DIRECTORY, &module.stem(), &source);
      modules.push(module);
    };

    for surface in surfaces {
      insert(
        surface.name,
        ModuleKind::Command,
        renderer.render_commands(surface.name, collected.find_commands(surface.name)?)?,
      );

      if !surface.raw.is_empty() {
        insert(
          surface.name,
          ModuleKind::RawCommand,
          renderer.render_raw_commands(surface.name, surface.raw)?,
        );
      }

      if !surface.bulk.is_empty() {
        insert(
          surface.name,
          ModuleKind::BulkRoute,
          renderer.render_bulk_routes(surface.name, surface.bulk)?,
        );
      }
    }

    mirror.insert(
      GeneratedMirror::COMMANDS_DIRECTORY,
      Self::SIGNATURES_MODULE,
      &renderer.render_signatures(&modules),
    );

    Ok(mirror)
  }

  /// Collects every plugin's commands and the types they reference.
  ///
  /// # Errors
  ///
  /// When two surfaces carry one name, of which the commands exported second would be the only ones kept, or a builder
  /// cannot be exported.
  fn collect_commands<R: Runtime>(surfaces: &[IpcCommandSurface<R>]) -> XrfResult<CollectedCommands> {
    let mut collected: CollectedCommands = CollectedCommands::default();
    let mut names: BTreeSet<&str> = BTreeSet::new();

    for surface in surfaces {
      if !names.insert(surface.name) {
        return Err(XrfError::invalid(format!(
          "Two command surfaces are named `{}`",
          surface.name
        )));
      }

      surface
        .builder
        .export(
          CommandTypescript {
            collected: &mut collected,
          },
          // The language writes nothing, so it is given no path.
          Path::new(""),
        )
        .map_err(|error| XrfError::serialization(format!("Failed to export {} commands: {error}", surface.name)))?;
    }

    Ok(collected)
  }
}
