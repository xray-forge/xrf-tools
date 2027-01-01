use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use xray_level::BuildCformFile;
use xrf_collections::{BTreeMap, HashMap};
use xrf_error::{XrfError, XrfResult};
use xrf_job::parallel::scope;
use xrf_vfs::XrayLogicalPath;

use crate::compile::compile_plan::CompilePlan;
use crate::compile::compile_unit::CompileUnit;
use crate::compile::compiled_unit::CompiledUnit;
use crate::compile::early_level_part::EarlyLevelPart;
use crate::compile::early_start::EarlyStart;
use crate::compile::incremental_compile::IncrementalCompile;
use crate::compile::level_part_timing::LevelPartTiming;
use crate::compile::level_step_timing::LevelStepTiming;
use crate::compile::recorded_unit::RecordedUnit;
use crate::compile::settled_level::SettledLevel;
use crate::compile::settled_unit::SettledUnit;
use crate::level::{LevelPacker, LevelPart, PackedLevel};
use crate::record::{BuildFile, BuildRecord, BuildUnit, FileDigest, RecordPath};
use crate::rule::AssetFinding;
use crate::tree::{AssetTree, AssetTreeWriter, AssetWrite};

/// Compiles levels part by part ([`LevelPart`]).
///
/// `incremental` decides whether a part is built. Its inputs come from memory when this compile built them, else from
/// the gamedata or from the store that an earlier `dev` compile kept. An input found in neither has its part built
/// again.
pub(crate) struct LevelCompile<'a> {
  pub(crate) source: &'a AssetTree,
  pub(crate) writer: &'a AssetTreeWriter<'a>,
  pub(crate) plan: &'a CompilePlan,
  pub(crate) packer: LevelPacker<'a>,
  pub(crate) incremental: &'a IncrementalCompile<'a>,
  /// Start of the compile, from which the timings of parts count.
  pub(crate) started: Instant,
}

impl<'a> LevelCompile<'a> {
  /// Settles the parts of the level `planned` in order, and collects what its build left out of the scene and the
  /// timing of each part. A stale part is not timed.
  ///
  /// A refused part ends the level, as later parts read what it makes. So does a build that was never compiled and is
  /// not built now. A level that does not compile is refused.
  ///
  /// The AI map compiles beside the geometry and the light, once the geometry has made the ray model it is traced
  /// through, and is settled in its turn. When the geometry is refused after that, the level waits for the map and
  /// drops it.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read or staged, or the job is cancelled.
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

  /// Settles `part` if the level `planned` has it, and may start the AI map early through `start`. Returns whether the
  /// later parts may settle, which is `false` once a part is refused.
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
    // For a part compiled early, the time to settle it is added to that run.
    let (started, compiled): (Instant, Duration) = handoff
      .early
      .as_ref()
      .filter(|early| early.part == part)
      .map_or((settling, Duration::ZERO), |early| (early.started, early.duration));
    // The earlier parts, as they are before this one is built.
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

    // A stale part did no work.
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

  /// Starts the AI map of the level `planned` on `ray_model`, the `build.cform` that its geometry just made. Does
  /// nothing when the level has no map to build, or when another input is missing or does not read; the map's own turn
  /// then reports it.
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

  /// Builds `part` of the level `planned`, or takes its early compile, and writes its files. The geometry starts the AI
  /// map through `start` when given. A part that does not compile is refused.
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
              digest: FileDigest::of(bytes),
            });
          }

          match handoff.early.take_if(|early| early.part == part) {
            Some(early) => early.packed,
            None => {
              let handoff: &LevelHandoff<'p> = handoff;

              self.packer.compile(level, part, inputs, |ray_model| {
                if let Some(start) = start {
                  // A file that does not read also fails the map's own turn, which reports it.
                  let _ = self.start_ai(planned, handoff, start, ray_model);
                }
              })
            }
          }
        }
        Err(finding) => return Ok(CompiledUnit::Refused(finding)),
      },
    };
    let mut packed: PackedLevel = match packed {
      Ok(packed) => packed,
      Err(error) => {
        // A cancelled compile is not a refusal of the level.
        self.packer.job.check_cancelled()?;

        return Ok(CompiledUnit::Refused(AssetFinding::new(level, error.to_string())));
      }
    };

    handoff.steps.extend(packed.steps.drain(..).map(LevelStepTiming::from));

    if let Some(output) = packed
      .outputs
      .iter()
      .find(|output| self.plan.assets.contains(&output.path))
    {
      return Ok(CompiledUnit::Refused(AssetFinding::new(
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
        digest: FileDigest::of(&self.source.read_listed(path)?),
      });
    }

    for (path, digest) in &packed.reads {
      if !own.contains(path) {
        reads.push(BuildFile {
          path: RecordPath::from(path),
          digest: *digest,
        });
      }
    }

    let mut writes: Vec<AssetWrite> = Vec::with_capacity(packed.outputs.len());
    let mut written: Vec<BuildFile> = Vec::with_capacity(packed.outputs.len());

    for output in packed.outputs {
      writes.push(self.writer.write(&output.path, &output.bytes)?);
      written.push(BuildFile {
        path: RecordPath::from(&output.path),
        digest: FileDigest::of(&output.bytes),
      });

      if LevelPart::find_maker(output.path.file_name()) == Some(part) {
        handoff.held.insert(output.path.file_name().to_owned(), output.bytes);
      }
    }

    let mut gives: Vec<BuildFile> = Vec::with_capacity(packed.handed.len());

    for (name, bytes) in packed.handed {
      let path: RecordPath = LevelHandoff::get_path(level, &name)?;

      // Only a compile that reuses units needs the store; `release` builds every part.
      if self.incremental.reuse {
        self.writer.write(&BuildRecord::get_stored(&path)?, &bytes)?;
      }

      gives.push(BuildFile {
        path,
        digest: FileDigest::of(&bytes),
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

  /// Collects the files `part` reads, by name, or the refusal when an earlier part no longer makes one. A file that
  /// neither the gamedata nor the store has as recorded has its part built again.
  fn gather<'p>(
    &self,
    planned: &'p CompileUnit,
    part: LevelPart,
    handoff: &mut LevelHandoff<'p>,
  ) -> XrfResult<Result<BTreeMap<String, Vec<u8>>, AssetFinding>> {
    let level: &XrayLogicalPath = &planned.unit.asset;
    let mut inputs: BTreeMap<String, Vec<u8>> = BTreeMap::new();

    for name in part.get_inputs() {
      let bytes: Vec<u8> = match self.fetch(level, name, handoff)? {
        Some(bytes) => bytes,
        None => {
          let maker: LevelPart = LevelPart::find_maker(name)
            .ok_or_else(|| XrfError::internal(format!("no part of a level makes {name}")))?;

          // Its time counts towards the part that needs it.
          match self.build(planned, maker, handoff, None)? {
            CompiledUnit::Refused(finding) => return Ok(Err(finding)),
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
              return Ok(Err(AssetFinding::new(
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

  /// Finds the file `name` of `level` that an earlier part gave: made by this compile, or left by an earlier one with
  /// the recorded digest.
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

/// Parts of one level settled so far, with the digest of each file they gave and the bytes that later parts read.
#[derive(Default)]
struct LevelHandoff<'p> {
  settled: Vec<SettledUnit<'p>>,
  given: HashMap<RecordPath, FileDigest>,
  /// Bytes of files this compile made, by name in the level's directory.
  held: HashMap<String, Vec<u8>>,
  /// Parts of the scene that the build left out.
  incomplete: Vec<AssetFinding>,
  /// Steps run since the last part settled, to be moved into the next part's timing.
  steps: Vec<LevelStepTiming>,
  /// Timing of each settled part.
  timings: Vec<LevelPartTiming>,
  /// AI map compiled before its turn.
  early: Option<EarlyLevelPart>,
}

impl<'p> LevelHandoff<'p> {
  /// Returns the record path of the file `name` of `level`.
  fn get_path(level: &XrayLogicalPath, name: &str) -> XrfResult<RecordPath> {
    Ok(RecordPath::from(&level.join(name)?))
  }

  /// Returns whether `part` of `level` can be settled: always for the build, and for a step when the build has a record
  /// and handed on the file the step needs.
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

  /// Adds `settled` and the files it gave, replacing an earlier result of the same part.
  fn push(&mut self, settled: SettledUnit<'p>) {
    if let Some(record) = settled.outcome.find_record() {
      for file in record.writes.iter().chain(&record.gives) {
        self.given.insert(file.path.clone(), file.digest);
      }
    }

    match self.settled.iter_mut().find(|earlier| earlier.key == settled.key) {
      Some(earlier) => *earlier = settled,
      None => self.settled.push(settled),
    }
  }
}
