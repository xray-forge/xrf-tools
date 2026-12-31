use xrf_collections::{BTreeMap, BTreeSet, HashMap};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_job::{JobHandle, JobScope};
use xrf_vfs::{XrayAsset, XrayLogicalPath, XraySearch};

use crate::compare::engine_comparer::EngineComparer;
use crate::compare::gamedata_compare_options::GamedataCompareOptions;
use crate::compare::gamedata_comparison::GamedataComparison;
use crate::compare::gamedata_difference::GamedataDifference;
use crate::compare::gamedata_match::GamedataMatch;
use crate::compare::level_breakable_comparer::LevelBreakableComparer;
use crate::compare::level_breakable_comparison::LevelBreakableComparison;
use crate::compare::level_light_comparer::LevelLightComparer;
use crate::form::SourceMatch;
use crate::level::LevelPaths;
use crate::rule::AssetRule;
use crate::tree::AssetListing;

/// Compares two gamedata trees file by file.
pub struct GamedataComparer;

impl GamedataComparer {
  /// Compares two trees by [`Self::compare_opt`] with the default options, which leave nothing out.
  ///
  /// # Errors
  ///
  /// Returns the errors of [`Self::compare_opt`].
  pub fn compare(gamedata: &XraySearch, reference: &XraySearch) -> XrfResult<GamedataComparison> {
    Self::compare_opt(gamedata, reference, &GamedataCompareOptions::default())
  }

  /// Compares every file of `gamedata` with the file of `reference` at the same path.
  ///
  /// Files are compared byte for byte, except these. A model, a game spawn and a level's AI map, collision, details and
  /// map are compared by what the engine reads of them, and a level's breakables by where their glass stands in the
  /// world. Records and a repository's own files are left out.
  ///
  /// # Errors
  ///
  /// Returns an error when a source of either tree did not open, a file cannot be read, or the job is cancelled.
  pub fn compare_opt(
    gamedata: &XraySearch,
    reference: &XraySearch,
    options: &GamedataCompareOptions,
  ) -> XrfResult<GamedataComparison> {
    let mut result: GamedataComparison = GamedataComparison::default();
    let mut keep = |assets: Vec<XrayAsset>| -> Vec<XrayAsset> {
      let listed: usize = assets.len();
      let kept: Vec<XrayAsset> = assets
        .into_iter()
        .filter(|asset| {
          !options
            .excluded
            .iter()
            .any(|exclusion| exclusion.matches(asset.get_logical_path()))
        })
        .collect();

      result.excluded += listed - kept.len();

      kept
    };
    let ours: Vec<XrayAsset> = keep(AssetListing::of(gamedata)?.assets);
    let theirs: Vec<XrayAsset> = keep(AssetListing::of(reference)?.assets);
    let mut unmatched: HashMap<&XrayLogicalPath, &XrayAsset> =
      theirs.iter().map(|asset| (asset.get_logical_path(), asset)).collect();
    let mut pairs: Vec<(&XrayAsset, &XrayAsset)> = Vec::new();

    for asset in &ours {
      match unmatched.remove(asset.get_logical_path()) {
        Some(theirs) => pairs.push((asset, theirs)),
        None => result.extra.push(asset.get_logical_path().clone()),
      }
    }

    result.missing = unmatched.into_keys().cloned().collect();
    result.missing.sort_unstable();

    let scope: JobScope = options.job.enter("compare", Some(pairs.len() as u64));

    let compared: Vec<GamedataMatch> = pairs
      .par_iter()
      // A model takes about a thousand times as long as a config, so each file is its own task.
      .with_max_len(1)
      .map(|(ours, theirs)| {
        options.job.check_cancelled()?;

        let path: &XrayLogicalPath = ours.get_logical_path();
        let [ours, theirs] = [gamedata.read_asset(ours)?, reference.read_asset(theirs)?];

        scope.advance();

        Ok(Self::compare_file(path, &ours, &theirs))
      })
      .collect::<XrfResult<_>>()?;

    for outcome in compared {
      match outcome {
        GamedataMatch::Identical => result.identical += 1,
        GamedataMatch::Equivalent { is_drawn_whole } => {
          result.equivalent += 1;
          result.drawn_whole += usize::from(is_drawn_whole);
        }
        GamedataMatch::Different(difference) => result.different.push(difference),
      }
    }

    Self::measure_light(gamedata, reference, &options.job, &mut result.different)?;
    Self::place_breakables(gamedata, reference, &options.job, &mut result)?;
    Self::find_unread(reference, &mut result)?;

    Ok(result)
  }

  /// Moves missing files that the game never reads from `missing` to `unread`: breakable parts that no breakable of the
  /// level's spawn places ([`LevelBreakableComparer::find_unplaced`]).
  ///
  /// # Errors
  ///
  /// Returns an error when a level's spawn cannot be read.
  fn find_unread(reference: &XraySearch, result: &mut GamedataComparison) -> XrfResult {
    // Missing files of each level, by their names in its directory.
    let mut levels: BTreeMap<XrayLogicalPath, Vec<(String, XrayLogicalPath)>> = BTreeMap::new();

    for path in &result.missing {
      if let Some(level) = LevelPaths::find_of_gamedata(path)
        && let Ok(name) = LevelPaths::get_name(&level, path)
      {
        levels.entry(level).or_default().push((name, path.clone()));
      }
    }

    for (level, files) in levels {
      let unplaced: BTreeSet<&str> = LevelBreakableComparer::find_unplaced(
        |name| Self::read_below(reference, &level, name),
        files.iter().map(|(name, _)| name.as_str()),
      )?
      .into_iter()
      .collect();

      result.unread.extend(
        files
          .iter()
          .filter(|(name, _)| unplaced.contains(name.as_str()))
          .map(|(_, path)| path.clone()),
      );
    }

    result.missing.retain(|path| !result.unread.contains(path));

    Ok(())
  }

  /// Compares the breakables of each level whose spawn or parts differ, by where their glass stands in the world
  /// ([`LevelBreakableComparer`]).
  ///
  /// A part whose glass stands alike is equivalent; any other gets a reason. A level's or game's spawn is equivalent
  /// when it differs only in the placement of the breakables of such parts.
  ///
  /// # Errors
  ///
  /// Returns an error when a level's file is not a logical path, a spawn cannot be read, or the job is cancelled.
  fn place_breakables(
    gamedata: &XraySearch,
    reference: &XraySearch,
    job: &JobHandle,
    result: &mut GamedataComparison,
  ) -> XrfResult {
    // Breakable files of each level that differ, by their names in its directory, with their indices.
    let mut levels: BTreeMap<XrayLogicalPath, Vec<(String, usize)>> = BTreeMap::new();

    for (index, difference) in result.different.iter().enumerate() {
      if let Some(level) = LevelPaths::find_of_gamedata(&difference.path)
        && let Ok(name) = LevelPaths::get_name(&level, &difference.path)
        && LevelBreakableComparer::is_breakable_file(&name)
      {
        levels.entry(level).or_default().push((name, index));
      }
    }

    // In the order of `levels`.
    let compared: Vec<XrfResult<LevelBreakableComparison>> = levels
      .par_iter()
      .map(|(level, _)| {
        job.check_cancelled()?;

        Ok(LevelBreakableComparer::compare(
          |name| Self::read_below(gamedata, level, name),
          |name| Self::read_below(reference, level, name),
        ))
      })
      .collect::<XrfResult<_>>()?;
    let mut alike: BTreeSet<usize> = BTreeSet::new();
    // Names of the breakables placed alike, by level name.
    let mut placed_alike: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

    for ((level, files), comparison) in levels.into_iter().zip(compared) {
      let comparison: LevelBreakableComparison = match comparison {
        Ok(comparison) => comparison,
        Err(error) => {
          for (_, index) in files {
            Self::add_reason(
              &mut result.different[index],
              &format!("its level's breakables do not compare: {error}"),
            );
          }

          continue;
        }
      };

      for (name, index) in files {
        match comparison.parts.get(&name) {
          Some(None) => {
            alike.insert(index);
          }
          Some(Some(reason)) => {
            Self::add_reason(
              &mut result.different[index],
              &format!("its glass stands otherwise: {reason}"),
            );
          }
          None => {}
        }
      }

      placed_alike.insert(level.file_name().to_owned(), comparison.entities);
    }

    if placed_alike.values().any(|entities| !entities.is_empty()) {
      Self::place_spawn_entities(gamedata, reference, &placed_alike, &mut result.different, &mut alike)?;
    }

    result.equivalent += alike.len();

    let mut index: usize = 0;

    result.different.retain(|_| {
      let is_kept: bool = !alike.contains(&index);

      index += 1;

      is_kept
    });

    Ok(())
  }

  /// Compares each spawn in `different` again, ignoring the placement of the breakables in `placed_alike`, which are
  /// listed by level name. Adds the index of each spawn that is then equivalent to `alike`.
  ///
  /// # Errors
  ///
  /// Returns an error when a spawn cannot be read.
  fn place_spawn_entities(
    gamedata: &XraySearch,
    reference: &XraySearch,
    placed_alike: &BTreeMap<String, BTreeSet<String>>,
    different: &mut [GamedataDifference],
    alike: &mut BTreeSet<usize>,
  ) -> XrfResult {
    let is_placed_alike =
      |level: &str, name: &str| placed_alike.get(level).is_some_and(|entities| entities.contains(name));

    for (index, difference) in different.iter_mut().enumerate() {
      if AssetRule::of_asset(&difference.path) != AssetRule::Spawn {
        continue;
      }

      let (Some(ours), Some(theirs)) = (
        Self::read(gamedata, &difference.path)?,
        Self::read(reference, &difference.path)?,
      ) else {
        continue;
      };

      match EngineComparer::compare_spawns(&difference.path, &ours, &theirs, is_placed_alike) {
        Ok(Some(SourceMatch::Identical | SourceMatch::Equivalent { .. })) => {
          alike.insert(index);
        }
        Ok(Some(SourceMatch::Different(reason))) => difference.reason = Some(reason),
        Ok(None) => {}
        // A spawn that does not read is different, even from another that does not read.
        Err(error) => difference.reason = Some(error.to_string()),
      }
    }

    Ok(())
  }

  /// Reads the file at `path`; `None` when `search` has none.
  fn read(search: &XraySearch, path: &XrayLogicalPath) -> XrfResult<Option<Vec<u8>>> {
    search
      .find(path.as_str())?
      .map(|asset| search.read_asset(&asset))
      .transpose()
  }

  /// Reads the file `name` in `directory`, as [`Self::read`] does.
  fn read_below(search: &XraySearch, directory: &XrayLogicalPath, name: &str) -> XrfResult<Option<Vec<u8>>> {
    Self::read(search, &directory.join(name)?)
  }

  /// Adds `reason` to the reasons of `difference`.
  fn add_reason(difference: &mut GamedataDifference, reason: &str) {
    difference.reason = Some(match difference.reason.take() {
      Some(named) => format!("{named}; {reason}"),
      None => reason.to_owned(),
    });
  }

  /// Measures the light difference of each level whose render geometry or lightmaps differ ([`LevelLightComparer`]).
  /// The first of those files gets it as its reason, and the others name that file. They stay differences, since no
  /// limit is set for two bakes.
  ///
  /// # Errors
  ///
  /// Returns an error when a level's directory is not a logical path, or the job is cancelled.
  fn measure_light(
    gamedata: &XraySearch,
    reference: &XraySearch,
    job: &JobHandle,
    different: &mut [GamedataDifference],
  ) -> XrfResult {
    // Indices of each level's light files that differ and have no reason yet, in path order.
    let mut levels: BTreeMap<&str, Vec<usize>> = BTreeMap::new();

    for (index, difference) in different.iter().enumerate() {
      if let Some((directory, name)) = difference.path.as_str().rsplit_once('\\')
        && difference.reason.is_none()
        && LevelLightComparer::is_light_file(name)
      {
        levels.entry(directory).or_default().push(index);
      }
    }

    let measured: Vec<(Vec<usize>, String)> = levels
      .into_iter()
      .map(|(directory, mut files)| {
        files.sort_unstable_by(|one, other| different[*one].path.cmp(&different[*other].path));

        Ok((XrayLogicalPath::new(directory)?, files))
      })
      .collect::<XrfResult<Vec<_>>>()?
      .into_par_iter()
      .map(|(level, files)| {
        job.check_cancelled()?;

        let reason: String = match LevelLightComparer::compare(
          |name| Self::read_below(gamedata, &level, name),
          |name| Self::read_below(reference, &level, name),
        ) {
          Ok(Some(comparison)) => comparison.to_string(),
          Ok(None) => {
            String::from("its level's geometry or a surface's kind of light differs, so its light is not compared")
          }
          // A level whose files do not read is different, even from another that does not read.
          Err(error) => error.to_string(),
        };

        Ok((files, reason))
      })
      .collect::<XrfResult<_>>()?;

    for (files, reason) in measured {
      let first: XrayLogicalPath = different[files[0]].path.clone();

      different[files[0]].reason = Some(reason);

      for index in &files[1..] {
        different[*index].reason = Some(format!("its level's light is measured on {first}"));
      }
    }

    Ok(())
  }

  /// Compares the bytes of the file at `path` in the two trees.
  fn compare_file(path: &XrayLogicalPath, ours: &[u8], theirs: &[u8]) -> GamedataMatch {
    if ours == theirs {
      return GamedataMatch::Identical;
    }

    let reason: Option<String> = match EngineComparer::compare(path, ours, theirs) {
      Ok(Some(SourceMatch::Identical)) => return GamedataMatch::Identical,
      Ok(Some(SourceMatch::Equivalent { is_drawn_whole })) => return GamedataMatch::Equivalent { is_drawn_whole },
      Ok(Some(SourceMatch::Different(reason))) => Some(reason),
      Ok(None) => None,
      // A file that does not read is different, even from another that does not read.
      Err(error) => Some(error.to_string()),
    };

    GamedataMatch::Different(GamedataDifference {
      path: path.clone(),
      size: ours.len() as u64,
      reference_size: theirs.len() as u64,
      reason,
    })
  }
}
