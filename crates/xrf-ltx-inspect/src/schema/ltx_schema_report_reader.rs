use xrf_ltx::{LtxResolution, Section};
use xrf_ltx_project::{LtxSectionChecker, LtxSectionIssue, LtxSectionSchema};
use xrf_ltx_schema::{LtxSchemaField, LtxSchemaFields, LtxSchemaPresence, LtxSchemaSet, LtxSchemaType};

use crate::resolved::LtxResolvedField;
use crate::schema::{
  LtxSchemaBinding, LtxSchemaBindingState, LtxSchemaEnumDescription, LtxSchemaFieldDeclaration, LtxSchemaFieldReport,
  LtxSectionSchemaReport,
};

/// Reports a resolved section against its schema as verification judges it, for [`crate::LtxRootReader`].
pub(crate) struct LtxSchemaReportReader<'a> {
  resolution: &'a LtxResolution,
  schemas: &'a LtxSchemaSet,
  checker: LtxSectionChecker<'a>,
}

impl<'a> LtxSchemaReportReader<'a> {
  pub(crate) fn new(resolution: &'a LtxResolution, schemas: &'a LtxSchemaSet) -> Self {
    Self {
      resolution,
      schemas,
      checker: LtxSectionChecker::new(schemas, &resolution.ltx),
    }
  }

  /// Returns the report of the section `name` of the root `entry`, or `None` when the root does not hold it.
  pub(crate) fn read(&self, entry: &str, name: &str) -> Option<LtxSectionSchemaReport> {
    let section: &Section = self.resolution.ltx.section(name)?;
    let taken: Option<LtxSectionSchema<'_>> = self.checker.find_schema(name, section);
    let fields: Option<LtxSchemaFields<'_>> = taken
      .as_ref()
      .and_then(|taken| taken.schema)
      .map(|schema| self.checker.join_fields(schema, section));
    let issues: Vec<LtxSectionIssue> = self
      .checker
      .check(name, section)
      .map(|check| check.issues)
      .unwrap_or_default();

    Some(LtxSectionSchemaReport {
      entry: String::from(entry),
      section: String::from(name),
      schema: taken.map(|taken| LtxSchemaBinding {
        name: taken.name,
        description: taken
          .schema
          .map(|schema| schema.description.clone())
          .unwrap_or_default(),
        origin: section
          .contains_key(LtxSectionChecker::SCHEMA_FIELD)
          .then(|| self.resolution.get_origin(name, LtxSectionChecker::SCHEMA_FIELD).into()),
        state: match (taken.schema, issues.is_empty()) {
          (Some(_), _) => LtxSchemaBindingState::Declared,
          (None, false) => LtxSchemaBindingState::Undeclared,
          // Verification says nothing of a name that a file it could not read may declare.
          (None, true) => LtxSchemaBindingState::Unknown,
        },
      }),
      issues: Self::list_issues(&issues, None),
      fields: self.read_fields(name, section, fields.as_ref(), &issues),
    })
  }

  /// Returns a row for every field the schema names, then for each other field the section holds.
  fn read_fields(
    &self,
    name: &str,
    section: &Section,
    fields: Option<&LtxSchemaFields<'_>>,
    issues: &[LtxSectionIssue],
  ) -> Vec<LtxSchemaFieldReport> {
    let named = fields
      .into_iter()
      .flat_map(LtxSchemaFields::iter)
      .map(|(key, field)| (key, Some(self.describe(field, false))));
    let others = section
      .iter()
      .map(|(key, _)| key)
      // The report names the schema itself.
      .filter(|key| *key != LtxSectionChecker::SCHEMA_FIELD && !fields.is_some_and(|fields| fields.is_named(key)))
      .map(|key| {
        let field: Option<&LtxSchemaField> = fields.and_then(|fields| fields.find(key));

        (key, field.map(|field| self.describe(field, true)))
      });

    named
      .chain(others)
      .map(|(key, declared)| LtxSchemaFieldReport {
        name: String::from(key),
        declared,
        resolved: self.find_resolved(name, section, key),
        issues: Self::list_issues(issues, Some(key)),
      })
      .collect()
  }

  fn describe(&self, field: &LtxSchemaField, is_by_pattern: bool) -> LtxSchemaFieldDeclaration {
    let value: &LtxSchemaType = self.schemas.resolve(&field.value);

    LtxSchemaFieldDeclaration {
      description: field.description.clone(),
      data_type: value.to_string(),
      enum_descriptions: Self::list_enum_descriptions(field, value),
      // A pattern asks for no field, so whatever it describes may be left out.
      is_optional: is_by_pattern || field.presence != LtxSchemaPresence::Required,
      default: match &field.presence {
        LtxSchemaPresence::Default(default) => Some(default.to_string()),
        LtxSchemaPresence::Required | LtxSchemaPresence::Optional => None,
      },
      is_by_pattern,
    }
  }

  /// Returns the described words of `field`, in the order of its resolved type `value` when that lists words, else by
  /// name.
  fn list_enum_descriptions(field: &LtxSchemaField, value: &LtxSchemaType) -> Vec<LtxSchemaEnumDescription> {
    let mut descriptions: Vec<LtxSchemaEnumDescription> = field
      .enum_descriptions
      .iter()
      .map(|(word, description)| LtxSchemaEnumDescription {
        word: word.clone(),
        description: description.clone(),
      })
      .collect();

    if let LtxSchemaType::Enum(words) = value {
      descriptions.sort_by_key(|described| words.iter().position(|word| *word == described.word));
    }

    descriptions
  }

  /// Returns the messages of the issues about `field`, or about the section as a whole.
  fn list_issues(issues: &[LtxSectionIssue], field: Option<&str>) -> Vec<String> {
    issues
      .iter()
      .filter(|issue| issue.field.as_deref() == field)
      .map(|issue| issue.message.clone())
      .collect()
  }

  /// Returns the section's value for one field, with its origin.
  fn find_resolved(&self, name: &str, section: &Section, field: &str) -> Option<LtxResolvedField> {
    section.get(field).map(|value| LtxResolvedField {
      key: String::from(field),
      origin: self.resolution.get_origin(name, field).into(),
      value: String::from(value),
    })
  }
}
