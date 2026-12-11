use xrf_collections::HashMap;
use xrf_error::XrfResult;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::level::{LevelPacker, PackedLevel};
use crate::record::{BuildFile, BuildUnit, FileDigest, RecordPath};
use crate::rule::AssetRefusal;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

/// Compiles the levels of a tree, once every file they are compiled with was read for its own unit.
pub(crate) struct LevelCompile<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  pub(crate) plan: &'a CompilePlan,
  pub(crate) packer: LevelPacker<'a>,
  /// What the units before the levels read, so no texture is read once more for its digest.
  pub(crate) digests: HashMap<RecordPath, FileDigest>,
}

impl LevelCompile<'_> {
  /// Compiles the level `planned` and writes its files, all or none. What the build left out of it is added to
  /// `incomplete`.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled; a level that does not compile is
  /// refused.
  pub(crate) fn compile(&self, planned: &CompileUnit, incomplete: &mut Vec<AssetRefusal>) -> XrfResult<CompiledUnit> {
    let level: &XrayLogicalPath = &planned.unit.asset;
    let packed: PackedLevel = match self.packer.pack(level) {
      Ok(packed) => packed,
      Err(error) => {
        // A compile stopped is no level that does not compile.
        self.packer.job.check_cancelled()?;

        return Ok(CompiledUnit::Refused(AssetRefusal::new(level, error.to_string())));
      }
    };

    if let Some(output) = packed
      .outputs
      .iter()
      .find(|output| self.plan.assets.contains(&output.path))
    {
      return Ok(CompiledUnit::Refused(AssetRefusal::new(
        level,
        format!(
          "its scene gives {}, which the tree also holds as it is; delete one of the two",
          output.path
        ),
      )));
    }

    let mut reads: Vec<BuildFile> = Vec::with_capacity(planned.files.len() + packed.reads.len());

    for path in planned
      .files
      .iter()
      .chain(packed.reads.iter().filter(|path| !planned.files.contains(path)))
    {
      reads.push(BuildFile {
        path: RecordPath::from(path),
        sha256: self.get_digest(path)?,
      });
    }

    let mut writes: Vec<AssetWrite> = Vec::with_capacity(packed.outputs.len());
    let mut written: Vec<BuildFile> = Vec::with_capacity(packed.outputs.len());

    for output in &packed.outputs {
      writes.push(self.writer.write(&output.path, &output.bytes)?);
      written.push(BuildFile {
        path: RecordPath::from(&output.path),
        sha256: FileDigest::of(&output.bytes),
      });
    }

    incomplete.extend(packed.incomplete);

    Ok(CompiledUnit::Built {
      record: BuildUnit {
        version: planned.unit.rule.get_version(),
        reads,
        uses: Vec::new(),
        writes: written,
      },
      writes,
    })
  }

  fn get_digest(&self, path: &XrayLogicalPath) -> XrfResult<FileDigest> {
    match self.digests.get(&RecordPath::from(path)) {
      Some(digest) => Ok(*digest),
      None => Ok(FileDigest::of(&self.source.read_listed(path)?)),
    }
  }
}
