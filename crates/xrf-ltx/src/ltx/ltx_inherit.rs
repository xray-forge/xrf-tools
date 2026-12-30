use std::sync::Arc;

use xrf_collections::HashMap;
use xrf_error::{XrfError, XrfResult};
use xrf_fs::format_path_or;

use crate::dialect::{LtxFieldOrigin, LtxProvenance};
use crate::document::LtxCheck;
use crate::ltx::{Ltx, LtxSections, Section};
use crate::syntax::VIRTUAL_LTX_PATH;

/// Origins of one resolved section's fields.
#[derive(Default)]
struct SectionAttribution {
  /// Section that writes each field, by field name.
  writers: HashMap<Arc<str>, Arc<str>>,
  /// Parents its header names.
  parents: Vec<Arc<str>>,
}

/// Folds the fields of parents into the sections that inherit them.
#[derive(Default)]
pub(crate) struct LtxInheritConvertor {
  /// Origins of each resolved section's fields, or `None` when not requested.
  ///
  /// Recorded during inheritance, since a copied field cannot be told from a written one afterwards.
  attributions: Option<HashMap<String, SectionAttribution>>,
  /// Sections whose parents are being resolved, outermost first; a parent already among them is a cycle.
  resolving: Vec<String>,
}

impl LtxInheritConvertor {
  fn new() -> Self {
    Default::default()
  }

  /// Creates a converter that records the section writing each resolved field.
  fn new_recording() -> Self {
    Self {
      attributions: Some(Default::default()),
      ..Self::default()
    }
  }

  /// Folds parents into every section of `ltx`.
  pub(crate) fn convert(ltx: Ltx) -> XrfResult<Ltx> {
    Ok(Self::new().convert_ltx(ltx)?.0)
  }

  /// Folds parents as [`Self::convert`] does, also returning the origin of each field at the cost of a map entry per
  /// field.
  pub(crate) fn convert_recording(ltx: Ltx) -> XrfResult<(Ltx, LtxProvenance)> {
    let (ltx, provenance) = Self::new_recording().convert_ltx(ltx)?;

    Ok((ltx, provenance.unwrap_or_default()))
  }
}

impl LtxInheritConvertor {
  /// Folds parents into every section, recording origins when requested.
  fn convert_ltx(mut self, mut ltx: Ltx) -> XrfResult<(Ltx, Option<LtxProvenance>)> {
    if !ltx.includes.is_empty() {
      return Err(XrfError::invalid(
        "Failed to inherit ltx sections, the config still carries include statements that were never merged",
      ));
    }

    // Both branches release spare capacity here, since this is the last step of standard resolution.
    if ltx.is_check_skipped(LtxCheck::Inheritance) {
      ltx.shrink_to_fit();

      // Nothing was copied, so every field is recorded as declared.
      let provenance: Option<LtxProvenance> = self.attributions.is_some().then(|| Self::all_declared(&ltx));

      return Ok((ltx, provenance));
    }

    if ltx.sections.is_empty() {
      let provenance: Option<LtxProvenance> = self.attributions.is_some().then(LtxProvenance::default);

      return Ok((ltx, provenance));
    }

    let mut new_sections: LtxSections = Default::default();

    self.inherit_sections(&ltx, &mut new_sections)?;

    ltx.sections = new_sections;
    ltx.shrink_to_fit();

    // Resolved last, since an inherited field's file is that of the section writing it.
    let provenance: Option<LtxProvenance> = self.attributions.take().map(|attributions| {
      let mut provenance: LtxProvenance = Self::fold_attributions(&ltx, attributions);

      provenance.shrink_to_fit();

      provenance
    });

    Ok((ltx, provenance))
  }

  /// Records every field as declared in its own section.
  fn all_declared(ltx: &Ltx) -> LtxProvenance {
    let mut provenance: LtxProvenance = LtxProvenance::default();

    for (section_name, section) in &ltx.sections {
      let name: Arc<str> = Arc::from(section_name.as_str());
      let mut fields: HashMap<Arc<str>, LtxFieldOrigin> = Default::default();

      for (key, _) in section.iter_shared() {
        fields.insert(
          Arc::clone(key),
          LtxFieldOrigin::Declared {
            file: section.origin.clone(),
          },
        );
      }

      provenance.insert_section(name, fields);
    }

    provenance
  }

  /// Turns the writing section of each field into its origin, with the file that declared the section.
  fn fold_attributions(ltx: &Ltx, attributions: HashMap<String, SectionAttribution>) -> LtxProvenance {
    let mut provenance: LtxProvenance = LtxProvenance::default();

    for (section_name, SectionAttribution { writers, parents }) in attributions {
      let name: Arc<str> = Arc::from(section_name.as_str());
      let mut fields: HashMap<Arc<str>, LtxFieldOrigin> = Default::default();

      for (key, writer) in writers {
        let origin: LtxFieldOrigin = if *writer == *name {
          LtxFieldOrigin::Declared {
            file: ltx.sections.get(section_name.as_str()).and_then(|it| it.origin.clone()),
          }
        } else {
          LtxFieldOrigin::Inherited {
            file: ltx.sections.get(&*writer).and_then(|it| it.origin.clone()),
            section: writer,
          }
        };

        fields.insert(key, origin);
      }

      if !parents.is_empty() {
        provenance.insert_parents(Arc::clone(&name), parents);
      }

      provenance.insert_section(name, fields);
    }

    provenance
  }

  fn inherit_sections(&mut self, ltx: &Ltx, destination: &mut LtxSections) -> XrfResult {
    for (section_name, _) in &ltx.sections {
      self.inherit_section(ltx, destination, section_name)?;
    }

    Ok(())
  }

  fn inherit_section(&mut self, ltx: &Ltx, destination: &mut LtxSections, section_name: &str) -> XrfResult {
    let section: &Section = match ltx.sections.get(section_name) {
      None => {
        return Err(XrfError::invalid(format!(
          "Failed to inherit unknown section [{section_name}] when reading ltx file ({})",
          format_path_or(ltx.path.as_deref(), VIRTUAL_LTX_PATH)
        )));
      }
      Some(it) => it,
    };

    // Already resolved as a parent of an earlier section.
    if destination.contains_key(section_name) {
      return Ok(());
    }

    if self.resolving.len() == Ltx::MAX_INHERITANCE_DEPTH {
      return Err(XrfError::invalid(format!(
        "Failed to inherit section '{section_name}', more than {} sections inherit one another",
        Ltx::MAX_INHERITANCE_DEPTH
      )));
    }

    if section.inherited.is_empty() {
      self.attribute_own(section_name, section, None);

      destination.insert(section_name.into(), section.clone());
    } else {
      // Parents are named as authored, `[child]:Weapon`, and found in any case, as the engine finds them.
      let parents: Vec<String> = section
        .inherited
        .iter()
        .map(|parent| ltx.get_stored_name(parent).into_owned())
        .collect();

      self.resolving.push(String::from(section_name));

      for inherited in &parents {
        if section_name == inherited {
          return Err(XrfError::invalid(format!(
            "Failed to inherit section '{inherited}' in '{section_name}', cannot inherit self"
          )));
        }

        // The engine resolves a parent when it reads the header, so a cycle there fails as a parent not declared yet.
        if let Some(start) = self.resolving.iter().position(|it| it == inherited) {
          let mut chain: Vec<&str> = self.resolving[start..].iter().map(String::as_str).collect();

          chain.push(inherited);

          return Err(XrfError::invalid(format!(
            "Inheritance cycle: {}; the engine refuses to load it",
            chain.join(" -> ")
          )));
        }

        self.inherit_section(ltx, destination, inherited)?;
      }

      self.resolving.pop();

      let mut new_props: Section = Default::default();

      // Text is shared, not copied, since every inheriting child holds its parent's fields.
      for inherited in &parents {
        let parent: &Section = destination.get(inherited).ok_or_else(|| {
          XrfError::invalid(format!(
            "Failed to inherit section '{inherited}' in '{section_name}', it was not resolved before its child"
          ))
        })?;

        new_props.extend_shared(parent);
      }

      new_props.extend_shared(section);
      new_props.inherited = Default::default();
      // The child keeps its own declaring file, since inheritance copies fields and not the header.
      new_props.origin = section.origin.clone();

      // Parents in order, then the section's own fields, as the `extend_shared` calls above apply them.
      self.attribute_own(section_name, section, Some(&parents));

      destination.insert(section_name.into(), new_props);
    }

    Ok(())
  }

  /// Records which section writes each field of a resolved section.
  ///
  /// A parent contributes the writers of its own fields, so a field two levels up reports the section that writes it.
  fn attribute_own(&mut self, section_name: &str, section: &Section, parents: Option<&[String]>) {
    let Some(attributions) = self.attributions.as_mut() else {
      return;
    };

    let name: Arc<str> = Arc::from(section_name);
    let mut attributed: SectionAttribution = Default::default();

    if let Some(parents) = parents {
      for parent in parents {
        if let Some(inherited) = attributions.get(parent.as_str()) {
          for (key, writer) in &inherited.writers {
            attributed.writers.insert(Arc::clone(key), Arc::clone(writer));
          }
        }

        attributed.parents.push(Arc::from(parent.as_str()));
      }
    }

    for (key, _) in section.iter_shared() {
      attributed.writers.insert(Arc::clone(key), Arc::clone(&name));
    }

    attributions.insert(String::from(section_name), attributed);
  }
}

#[cfg(test)]
mod test {
  use xrf_error::XrfResult;

  use crate::ltx::{Ltx, Section};

  #[test]
  fn test_inheritance_chain() {
    let input = "
[base_1]
a = 1
b = 2

[base_2]:base_1
b = 3
c = 4

[base_3]:base_2
c = 10
d = 20

[target]:base_3
e = 100
";

    let ltx: XrfResult<Ltx> = Ltx::read_from_str(input);

    assert!(ltx.is_ok());

    let ltx: XrfResult<Ltx> = ltx.unwrap().into_inherited();

    assert!(ltx.is_ok());

    let output: Ltx = ltx.unwrap();
    assert_eq!(output.len(), 4);

    let target: &Section = output.section("target").unwrap();

    assert_eq!(target.len(), 5);
    assert_eq!(target.get("a"), Some("1"));
    assert_eq!(target.get("b"), Some("3"));
    assert_eq!(target.get("c"), Some("10"));
    assert_eq!(target.get("d"), Some("20"));
    assert_eq!(target.get("e"), Some("100"));

    let base_3: &Section = output.section("base_3").unwrap();

    assert_eq!(base_3.len(), 4);
    assert_eq!(base_3.get("a"), Some("1"));
    assert_eq!(base_3.get("b"), Some("3"));
    assert_eq!(base_3.get("c"), Some("10"));
    assert_eq!(base_3.get("d"), Some("20"));

    let base_2: &Section = output.section("base_2").unwrap();

    assert_eq!(base_2.len(), 3);
    assert_eq!(base_2.get("a"), Some("1"));
    assert_eq!(base_2.get("b"), Some("3"));
    assert_eq!(base_2.get("c"), Some("4"));

    let base_2: &Section = output.section("base_1").unwrap();

    assert_eq!(base_2.len(), 2);
    assert_eq!(base_2.get("a"), Some("1"));
    assert_eq!(base_2.get("b"), Some("2"));
  }
}

#[cfg(test)]
mod reported_path_test {
  use std::path::{Path, PathBuf};

  use xrf_error::XrfResult;
  use xrf_testing::GeneratedResources;

  use crate::ltx::Ltx;

  fn inherit_error_for(root: &Path, name: impl AsRef<Path>) -> XrfResult<String> {
    xrf_fs::create_dir_all(root)?;

    let path: PathBuf = root.join(name);

    xrf_fs::write(&path, "[child]:missing\n")?;

    let error: String = Ltx::read_from_path(&path)?
      .into_inherited()
      .expect_err("Expected inheriting an undeclared section to fail")
      .to_string();

    xrf_fs::remove_dir_all(root)?;

    Ok(error)
  }

  #[test]
  fn names_the_file_the_undeclared_section_was_inherited_in() -> XrfResult {
    let root: PathBuf = GeneratedResources::path("inherit/named");
    let error: String = inherit_error_for(&root, "broken.ltx")?;

    assert!(error.contains("Failed to inherit unknown section [missing]"), "{error}");
    assert!(error.contains("broken.ltx"), "{error}");

    Ok(())
  }

  /// Unix file names may be invalid Unicode, and the diagnostic must still render.
  #[test]
  #[cfg(target_os = "linux")]
  fn returns_an_inheritance_error_for_a_file_whose_name_is_not_valid_unicode() -> XrfResult {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let root: PathBuf = GeneratedResources::path("inherit/non_utf8");
    let name: &OsStr = OsStr::from_bytes(b"\xffbroken.ltx");

    assert!(name.to_str().is_none());

    let error: String = inherit_error_for(&root, name)?;

    assert!(error.contains("Failed to inherit unknown section [missing]"), "{error}");
    assert!(error.contains('\u{fffd}'), "{error}");

    Ok(())
  }
}
