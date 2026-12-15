use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::scope;
use xrf_level::BuildCformFile;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::early_level_part::{EarlyLevelPart, EarlyStart};
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::level_part_timing::LevelPartTiming;
use crate::compile::level_step_timing::LevelStepTiming;
use crate::compile::recorded_unit::RecordedUnit;
use crate::compile::settled_level::SettledLevel;
use crate::compile::settled_unit::SettledUnit;
use crate::level::{LevelPacker, LevelPart, PackedLevel};
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RecordPath};
use crate::rule::AssetRefusal;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

/// Compiles the levels of a tree part by part ([`LevelPart`]), once every file they are compiled with was read for its
/// own unit. A part is built where `incremental` says, from what the parts before it made: in memory where this compile
/// built them, else from the gamedata or the store an earlier `dev` compile kept, or built again where neither holds it.
pub(crate) struct LevelCompile<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  pub(crate) plan: &'a CompilePlan,
  pub(crate) packer: LevelPacker<'a>,
  pub(crate) incremental: &'a IncrementalCompile<'a>,
  /// When the compile started, which a part's timing counts from.
  pub(crate) started: Instant,
}

impl<'a> LevelCompile<'a> {
  /// What became of each part of the level `planned`, in order, what its build left out of the scene, and when each
  /// part settled. A part refused ends the level, as those after it read what it makes; so does a build never compiled
  /// and not built now. A part left stale is not timed.
  ///
  /// The AI map is compiled beside the geometry and the light once the geometry made the ray model it is traced through,
  /// and settled in its turn. Where the geometry is refused after that, the level ends once the map begun beside it is
  /// done, and the map is dropped.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled; a level that does not compile is
  /// refused.
  pub(crate) fn settle<'p>(&self, planned: &'p CompileUnit) -> XrfResult<SettledLevel<'p>> {
    let mut handoff: LevelHandoff<'p> = LevelHandoff::default();
    let early: Mutex<Option<EarlyLevelPart>> = Mutex::new(None);
    let is_compiling: bool = self.settle_part(planned, LevelPart::Build, &mut handoff, None)?
      && scope(|scope| -> XrfResult<bool> {
        let start: EarlyStart<'_, '_> = EarlyStart { scope, early: &early };

        Ok(
          self.settle_part(planned, LevelPart::Geometry, &mut handoff, Some(&start))?
            && self.settle_part(planned, LevelPart::Details, &mut handoff, None)?,
        )
      })?;

    if is_compiling {
      handoff.early = early.into_inner().unwrap_or_else(PoisonError::into_inner);
      self.settle_part(planned, LevelPart::Ai, &mut handoff, None)?;
    }

    Ok(SettledLevel {
      units: handoff.settled,
      incomplete: handoff.incomplete,
      timings: handoff.timings,
    })
  }

  /// Settles `part` of the level `planned` where the level has it, the AI map started early by `start` where given, and
  /// answers whether the parts after it may settle: not once it is refused.
  fn settle_part<'p: 'scope, 'scope>(
    &self,
    planned: &'p CompileUnit,
    part: LevelPart,
    handoff: &mut LevelHandoff<'p>,
    start: Option<&EarlyStart<'_, 'scope>>,
  ) -> XrfResult<bool>
  where
    'a: 'scope,
  {
    let level: &XrayLogicalPath = &planned.unit.asset;

    if !handoff.is_open(level, part) {
      return Ok(true);
    }

    let recorded: RecordedUnit<'p> = RecordedUnit::of_part(planned, part);

    xrf_profiler::scope!("compile level part", &recorded.key);

    let settling: Instant = Instant::now();
    // When it was compiled early, the settling after it adds to that run.
    let (started, compiled): (Instant, Duration) = handoff
      .early
      .as_ref()
      .filter(|early| early.part == part)
      .map_or((settling, Duration::ZERO), |early| (early.started, early.duration));
    // The parts before it, as they stand before this one is built.
    let given: HashMap<RecordPath, FileDigest> = handoff.given.clone();
    let outcome: CompiledUnit = self
      .incremental
      .settle(&recorded, &given, || self.build(planned, part, handoff, start))?;
    let is_refused: bool = matches!(outcome, CompiledUnit::Refused(_));
    let timing: LevelPartTiming = LevelPartTiming {
      level: level.clone(),
      part: part.as_str().to_owned(),
      start: started.duration_since(self.started),
      duration: compiled + settling.elapsed(),
      steps: std::mem::take(&mut handoff.steps),
    };

    // A part left stale did nothing to time.
    let is_stale: bool = matches!(outcome, CompiledUnit::Stale { .. });

    handoff.push(SettledUnit {
      unit: &planned.unit,
      key: recorded.key,
      outcome,
      duration: timing.duration,
    });

    if !is_stale {
      handoff.timings.push(timing);
    }

    Ok(!is_refused)
  }

  /// Starts the AI map of the level `planned` on `ray_model`, the `build.cform` its geometry just made, where the level
  /// has one this compile is to build and the rest it reads is at hand. Else, and where a file does not read, it is left
  /// to its turn, which says why.
  fn start_ai<'p: 'scope, 'scope>(
    &self,
    planned: &'p CompileUnit,
    handoff: &LevelHandoff<'p>,
    start: &EarlyStart<'_, 'scope>,
    ray_model: &[u8],
  ) -> XrfResult
  where
    'a: 'scope,
  {
    let level: &'p XrayLogicalPath = &planned.unit.asset;
    let part: LevelPart = LevelPart::Ai;

    if !handoff.is_open(level, part) {
      return Ok(());
    }

    let mut given: HashMap<RecordPath, FileDigest> = handoff.given.clone();

    given.insert(
      LevelHandoff::get_path(level, BuildCformFile::FILE_NAME)?,
      FileDigest::of(ray_model),
    );

    if !self
      .incremental
      .is_built(&RecordedUnit::of_part(planned, part), &given)?
    {
      return Ok(());
    }

    let mut inputs: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in part.get_inputs() {
      let bytes: Vec<u8> = match name {
        BuildCformFile::FILE_NAME => ray_model.to_vec(),
        _ => match self.fetch(level, name, handoff)? {
          Some(bytes) => bytes,
          None => return Ok(()),
        },
      };

      inputs.insert(name.to_owned(), bytes);
    }

    let packer: LevelPacker<'a> = self.packer;

    start.spawn(part, move || packer.compile(level, part, inputs, |_| ()));

    Ok(())
  }

  /// Builds `part` of the level `planned` and writes its files, or those of its early compile; the geometry starts the AI
  /// map by `start` where given. A part a level does not compile into is refused.
  fn build<'p: 'scope, 'scope>(
    &self,
    planned: &'p CompileUnit,
    part: LevelPart,
    handoff: &mut LevelHandoff<'p>,
    start: Option<&EarlyStart<'_, 'scope>>,
  ) -> XrfResult<CompiledUnit>
  where
    'a: 'scope,
  {
    let level: &XrayLogicalPath = &planned.unit.asset;
    let mut uses: Vec<BuildFile> = Vec::new();
    let packed: XrfResult<PackedLevel> = match part {
      LevelPart::Build => self.packer.build(level),
      LevelPart::Geometry | LevelPart::Details | LevelPart::Ai => match self.gather(planned, part, handoff)? {
        Ok(inputs) => {
          for (name, bytes) in &inputs {
            uses.push(BuildFile {
              path: LevelHandoff::get_path(level, name)?,
              sha256: FileDigest::of(bytes),
            });
          }

          match handoff.early.take_if(|early| early.part == part) {
            Some(early) => early.packed,
            None => {
              let handoff: &LevelHandoff<'p> = handoff;

              self.packer.compile(level, part, inputs, |ray_model| {
                if let Some(start) = start {
                  // A file that does not read fails the map's own turn too, which reports it.
                  let _ = self.start_ai(planned, handoff, start, ray_model);
                }
              })
            }
          }
        }
        Err(refusal) => return Ok(CompiledUnit::Refused(refusal)),
      },
    };
    let mut packed: PackedLevel = match packed {
      Ok(packed) => packed,
      Err(error) => {
        // A compile stopped is no level that does not compile.
        self.packer.job.check_cancelled()?;

        return Ok(CompiledUnit::Refused(AssetRefusal::new(level, error.to_string())));
      }
    };

    handoff.steps.extend(packed.steps.drain(..).map(LevelStepTiming::from));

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

    let own: &[XrayLogicalPath] = RecordedUnit::of_part(planned, part).files;
    let mut reads: Vec<BuildFile> = Vec::with_capacity(own.len() + packed.reads.len());

    for path in own {
      reads.push(BuildFile {
        path: RecordPath::from(path),
        sha256: FileDigest::of(&self.source.read_listed(path)?),
      });
    }

    for (path, digest) in &packed.reads {
      if !own.contains(path) {
        reads.push(BuildFile {
          path: RecordPath::from(path),
          sha256: *digest,
        });
      }
    }

    let mut writes: Vec<AssetWrite> = Vec::with_capacity(packed.outputs.len());
    let mut written: Vec<BuildFile> = Vec::with_capacity(packed.outputs.len());

    for output in packed.outputs {
      writes.push(self.writer.write(&output.path, &output.bytes)?);
      written.push(BuildFile {
        path: RecordPath::from(&output.path),
        sha256: FileDigest::of(&output.bytes),
      });

      if LevelPart::find_maker(output.path.file_name()) == Some(part) {
        handoff.held.insert(output.path.file_name().to_owned(), output.bytes);
      }
    }

    let mut gives: Vec<BuildFile> = Vec::with_capacity(packed.handed.len());

    for (name, bytes) in packed.handed {
      let path: RecordPath = LevelHandoff::get_path(level, &name)?;

      // Only a compile that leaves what is current keeps the store: a `release` one builds every part.
      if self.incremental.reuse {
        self.writer.write(&BuildRecord::get_stored(&path)?, &bytes)?;
      }

      gives.push(BuildFile {
        path,
        sha256: FileDigest::of(&bytes),
      });
      handoff.held.insert(name, bytes);
    }

    handoff.incomplete.extend(packed.incomplete);

    Ok(CompiledUnit::Built {
      record: BuildUnit {
        version: part.get_version(),
        reads,
        uses,
        writes: written,
        gives,
      },
      writes,
    })
  }

  /// The files `part` reads, by their names, or the refusal of it where a part before it no longer makes one. A file an
  /// earlier compile made that neither the gamedata nor the store holds as recorded has its part built again.
  fn gather<'p>(
    &self,
    planned: &'p CompileUnit,
    part: LevelPart,
    handoff: &mut LevelHandoff<'p>,
  ) -> XrfResult<Result<BTreeMap<String, Vec<u8>>, AssetRefusal>> {
    let level: &XrayLogicalPath = &planned.unit.asset;
    let mut inputs: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in part.get_inputs() {
      let bytes: Vec<u8> = match self.fetch(level, name, handoff)? {
        Some(bytes) => bytes,
        None => {
          let maker: LevelPart = LevelPart::find_maker(name)
            .ok_or_else(|| XrfError::internal(format!("no part of a level makes {name}")))?;

          // Its time counts in the part it was built again for.
          match self.build(planned, maker, handoff, None)? {
            CompiledUnit::Refused(refusal) => return Ok(Err(refusal)),
            outcome => handoff.push(SettledUnit {
              unit: &planned.unit,
              key: maker.get_key(level),
              outcome,
              duration: Duration::ZERO,
            }),
          }

          match handoff.held.get(name) {
            Some(bytes) => bytes.clone(),
            None => {
              return Ok(Err(AssetRefusal::new(
                level,
                format!(
                  "its {} gives no {name}, which its {} reads",
                  maker.as_str(),
                  part.as_str()
                ),
              )));
            }
          }
        }
      };

      inputs.insert(name.to_owned(), bytes);
    }

    Ok(Ok(inputs))
  }

  /// The file `name` of `level` as a part before it gave it: made by this compile, or held where an earlier one left it
  /// with the digest it was given with. None where it is not at hand.
  fn fetch(&self, level: &XrayLogicalPath, name: &str, handoff: &LevelHandoff<'_>) -> XrfResult<Option<Vec<u8>>> {
    let path: RecordPath = LevelHandoff::get_path(level, name)?;
    let Some(digest) = handoff.given.get(&path) else {
      return Ok(None);
    };

    if let Some(bytes) = handoff.held.get(name) {
      return Ok(Some(bytes.clone()));
    }

    let held: XrayLogicalPath = match LevelPart::find_maker(name).is_some_and(|maker| maker.is_handed_on(name)) {
      true => BuildRecord::get_stored(&path)?,
      false => XrayLogicalPath::from(&path),
    };

    Ok(
      self
        .writer
        .read(&held)?
        .filter(|bytes| FileDigest::of(bytes) == *digest),
    )
  }
}

/// What the parts of one level settled so far, and what they gave: the digest of each file, and the bytes of those this
/// compile made that a later part reads.
#[derive(Default)]
struct LevelHandoff<'p> {
  settled: Vec<SettledUnit<'p>>,
  given: HashMap<RecordPath, FileDigest>,
  /// By their names in the level's directory.
  held: HashMap<String, Vec<u8>>,
  /// What the build left out of the scene.
  incomplete: Vec<AssetRefusal>,
  /// The steps of the parts built since the last part settled, which that part's timing takes.
  steps: Vec<LevelStepTiming>,
  /// When each part settled and how long it took.
  timings: Vec<LevelPartTiming>,
  /// The AI map compiled before its turn, which its build takes.
  early: Option<EarlyLevelPart>,
}

impl<'p> LevelHandoff<'p> {
  /// The path on record of the file `name` of `level`.
  fn get_path(level: &XrayLogicalPath, name: &str) -> XrfResult<RecordPath> {
    Ok(RecordPath::from(&level.join(name)?))
  }

  /// Whether `part` of `level` is to be settled: the build always, and each step where the build settled with a record
  /// and handed on what the step is of.
  fn is_open(&self, level: &XrayLogicalPath, part: LevelPart) -> bool {
    if part == LevelPart::Build {
      return true;
    }

    let Some(build) = self.settled.first().and_then(|settled| settled.outcome.find_record()) else {
      return false;
    };
    let mut handed: Vec<&str> = Vec::with_capacity(build.gives.len());

    for file in &build.gives {
      if let Some(name) = file
        .path
        .as_str()
        .strip_prefix(&format!("{}/", RecordPath::from(level)))
      {
        handed.push(name);
      }
    }

    part.is_of(|name| handed.contains(&name))
  }

  /// Takes `settled` in place of what was settled of the same part before, and what it gave.
  fn push(&mut self, settled: SettledUnit<'p>) {
    if let Some(record) = settled.outcome.find_record() {
      for file in record.writes.iter().chain(&record.gives) {
        self.given.insert(file.path.clone(), file.sha256);
      }
    }

    match self.settled.iter_mut().find(|earlier| earlier.key == settled.key) {
      Some(earlier) => *earlier = settled,
      None => self.settled.push(settled),
    }
  }
}
