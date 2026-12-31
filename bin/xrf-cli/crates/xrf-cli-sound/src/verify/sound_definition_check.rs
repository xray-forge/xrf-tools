use xrf_collections::{BTreeMap, BTreeSet, HashSet};
use xrf_definition::{DefinitionEntry, DefinitionKey, DefinitionLayer, DefinitionLocation};
use xrf_error::XrfResult;
use xrf_job::parallel::prelude::*;
use xrf_report::Finding;
use xrf_sound_definition::{
  SoundDefinition, SoundDefinitionTree, SoundDefinitions, SoundMask, SoundPaths, SoundRule, SoundRuleScope,
  SoundRuleTie, SoundSettings,
};
use xrf_vfs::{XrayAsset, XrayLogicalPath};

use crate::verify::sound_check_rule::SoundCheckRule;
use crate::verify::sound_definition_fault::SoundDefinitionFault;
use crate::verify::sound_tree::SoundTree;

/// Check of the definitions of sounds against the files.
pub(crate) struct SoundDefinitionCheck<'a> {
  tree: &'a SoundTree,
  read: SoundDefinitionTree,
}

impl<'a> SoundDefinitionCheck<'a> {
  /// Reads the definitions of `tree` as the game does.
  ///
  /// # Errors
  ///
  /// Returns an error when a file cannot be read.
  pub(crate) fn read(tree: &'a SoundTree) -> XrfResult<Self> {
    let layer: DefinitionLayer = SoundDefinitions::read_layer(&tree.search)?;

    Ok(Self {
      tree,
      read: SoundDefinitionTree::read(&[layer]),
    })
  }

  /// Returns how many definitions of `kind` the checked tree declares.
  pub(crate) fn count(&self, kind: &str) -> usize {
    self
      .read
      .entries
      .list_kind(kind)
      .filter(|(_, entry)| self.tree.has_place(&entry.get_location().file))
      .count()
  }

  /// Checks the definitions, and leaves out the faults that `base` has too, the check of the further roots alone.
  ///
  /// # Errors
  ///
  /// Returns an error when a name is no path, which the reader of the definitions refuses.
  pub(crate) fn check(&self, base: Option<&Self>) -> XrfResult<Vec<Finding>> {
    let known: HashSet<String> = base
      .map(Self::list_faults)
      .transpose()?
      .into_iter()
      .flatten()
      .map(|it| it.identity)
      .collect();
    let mut findings: Vec<Finding> = self
      .list_faults()?
      .into_iter()
      .filter(|it| !known.contains(&it.identity))
      .map(|it| it.finding)
      .collect();

    findings.extend(self.report_unchecked());

    Ok(findings)
  }

  /// Lists every fault, of the checked tree and of the further roots. After a failure, by which the game takes none of
  /// the definitions, they are not compared with the files.
  fn list_faults(&self) -> XrfResult<Vec<SoundDefinitionFault>> {
    let mut faults: Vec<SoundDefinitionFault> = self
      .read
      .issues
      .iter()
      .map(|it| SoundDefinitionFault::of_issue(it, self.tree.locate(&it.location)))
      .collect();

    if self.read.issues.count_failures() == 0 {
      self.check_files(&mut faults)?;
      self.check_unused_rules(&mut faults);
      self.check_ties(&mut faults)?;
    }

    Ok(faults)
  }

  /// Reports the files whose failures keep the definitions from being compared, or returns `None` when none does.
  fn report_unchecked(&self) -> Option<Finding> {
    let files: BTreeSet<String> = self
      .read
      .issues
      .list_failures()
      .map(|it| self.tree.format_place(&it.location.file))
      .collect();

    (!files.is_empty()).then(|| {
      SoundCheckRule::UncheckedDefinitions.report(format!(
        "no definition was compared with the sounds, as these files have errors: {}",
        Vec::from_iter(files).join(", ")
      ))
    })
  }

  /// Checks that the files of each sound are there.
  fn check_files(&self, faults: &mut Vec<SoundDefinitionFault>) -> XrfResult {
    for (name, sound) in &self.read.definitions.sounds {
      let Some(entry) = self.find_entry(SoundDefinition::KIND, name) else {
        continue;
      };

      for layer in &sound.layers {
        let field: String = layer
          .name
          .as_ref()
          .map_or_else(|| String::from("files"), |it| format!("layers.{it}.files"));

        for file in &layer.files {
          if self.tree.search.find(file)?.is_some() {
            continue;
          }

          let hint: String = self
            .find_other_format(file)?
            .map_or_else(String::new, |it| format!(", but {} is", it.get_logical_path().as_str()));

          faults.push(SoundDefinitionFault::new(
            SoundCheckRule::MissingFile,
            self.tree.locate(entry.locate(&field)),
            format!("[{}.{name}] {field}: {file} is not there", SoundDefinition::KIND),
            &hint,
          ));
        }
      }
    }

    Ok(())
  }

  /// Finds the sound of the missing `file` in another format.
  fn find_other_format(&self, file: &str) -> XrfResult<Option<XrayAsset>> {
    let path: XrayLogicalPath = XrayLogicalPath::new(file)?;
    let paths: Option<SoundPaths> = SoundPaths::find_name(&path).map(SoundPaths::new).transpose()?;

    Ok(paths.and_then(|it| it.find(&self.tree.search)))
  }

  /// Checks that each rule is for a sound, and each name in its list.
  fn check_unused_rules(&self, faults: &mut Vec<SoundDefinitionFault>) {
    let rules: &[SoundRule] = self.read.definitions.table.get_rules();
    let unused: Vec<Vec<String>> = rules.par_iter().map(|it| self.list_unused(&it.scope)).collect();

    for (SoundRule { name, .. }, messages) in rules.iter().zip(unused) {
      let Some(entry) = self.find_entry(SoundRule::KIND, name) else {
        continue;
      };

      for message in messages {
        faults.push(SoundDefinitionFault::new(
          SoundCheckRule::UnusedRule,
          self.tree.locate(Self::get_scope_location(entry)),
          format!("[{}.{name}] {message}", SoundRule::KIND),
          "",
        ));
      }
    }
  }

  /// Describes each part of `scope` that no sound is in.
  fn list_unused(&self, scope: &SoundRuleScope) -> Vec<String> {
    match scope {
      SoundRuleScope::Directory(directory) => {
        if self.tree.names.iter().any(|it| directory.holds(it)) {
          Vec::new()
        } else {
          vec![format!("directory: no sound is in {}", directory.as_str())]
        }
      }
      SoundRuleScope::Files(masks) => masks
        .iter()
        .filter(|it| !self.has_sound(it))
        .map(|it| format!("files: no sound fits {}", it.as_str()))
        .collect(),
    }
  }

  fn has_sound(&self, mask: &SoundMask) -> bool {
    if mask.is_exact() {
      self.tree.names.contains(mask.as_str())
    } else {
      self.tree.names.iter().any(|it| mask.matches(it))
    }
  }

  /// Checks that no two rules give a sound different settings with an equal right.
  fn check_ties(&self, faults: &mut Vec<SoundDefinitionFault>) -> XrfResult {
    let names: Vec<&String> = self.tree.names.iter().collect();
    let found: Vec<Vec<SoundRuleTie<'_>>> = names
      .par_iter()
      .map(|it| self.read.definitions.table.list_ties(it))
      .collect::<XrfResult<_>>()?;
    let mut ties: BTreeMap<SoundRuleTie<'_>, Vec<&str>> = BTreeMap::new();

    for (name, found) in names.into_iter().zip(found) {
      for tie in found {
        ties.entry(tie).or_default().push(name);
      }
    }

    for (tie, names) in ties {
      let Some(location) = self.find_tie_location(tie) else {
        continue;
      };
      let SoundRuleTie { winner, loser } = tie;

      faults.push(SoundDefinitionFault::new(
        SoundCheckRule::RuleTie,
        self.tree.locate(location),
        format!(
          "[{kind}.{winner}] wins over [{kind}.{loser}] by its name alone",
          kind = SoundRule::KIND
        ),
        &format!(
          ", as they fit {} sound(s) equally well, such as {}",
          names.len(),
          names[0]
        ),
      ));
    }

    Ok(())
  }

  /// Finds the line to change against `tie`: the first that the checked tree has of the rules and their presets, that
  /// of the loser before the winner's, or what the loser is for when it has none.
  fn find_tie_location(&self, tie: SoundRuleTie<'_>) -> Option<&DefinitionLocation> {
    let rules: Vec<&DefinitionEntry> = [tie.loser, tie.winner]
      .into_iter()
      .filter_map(|it| self.find_entry(SoundRule::KIND, it))
      .collect();
    let presets = rules
      .iter()
      .filter_map(|it| self.find_entry(SoundSettings::PRESET_KIND, it.get_text("preset")?));

    rules
      .iter()
      .copied()
      .chain(presets)
      .flat_map(|it| {
        std::iter::once(Self::get_scope_location(it)).chain(it.list_fields().map(|(_, field)| &field.location))
      })
      .find(|it| self.tree.has_place(&it.file))
      .or_else(|| rules.first().map(|it| Self::get_scope_location(it)))
  }

  /// Returns the line that says what a rule is for, or the header of another definition.
  fn get_scope_location(entry: &DefinitionEntry) -> &DefinitionLocation {
    entry.locate(if entry.holds("directory") { "directory" } else { "files" })
  }

  fn find_entry(&self, kind: &str, name: &str) -> Option<&DefinitionEntry> {
    self.read.entries.get(&DefinitionKey {
      kind: String::from(kind),
      name: String::from(name),
    })
  }
}
