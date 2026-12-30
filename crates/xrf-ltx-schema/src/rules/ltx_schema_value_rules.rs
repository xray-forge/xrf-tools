use xrf_collections::BTreeSet;

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_set::LtxSchemaSet;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::rules::ltx_schema_lead::LtxSchemaLead;
use crate::rules::ltx_schema_rules::LtxSchemaRules;
use crate::value::ltx_schema_type::LtxSchemaType;

impl LtxSchemaRules<'_> {
  /// Checks the schemas that describe one value.
  ///
  /// Returns `schemas` with each one refused open to any value, so that nothing is refused again for naming it.
  pub(crate) fn check_values(schemas: &LtxSchemaSet) -> (LtxSchemaSet, Vec<LtxSchemaDefect>) {
    let mut checked: LtxSchemaSet = schemas.clone();
    let mut rules: LtxSchemaRules<'_> = LtxSchemaRules {
      schemas,
      defects: Vec::new(),
    };

    // One described by itself has no end to check.
    rules.check_loops("is described by itself", LtxSchemaRules::list_value_leads);

    let mut defects: Vec<LtxSchemaDefect> = rules.defects;

    for defect in &defects {
      Self::open_value(&mut checked, &defect.schema);
    }

    for name in Self::order_values(schemas) {
      if defects.iter().any(|defect| defect.schema == name) {
        continue;
      }

      let rules: LtxSchemaRules<'_> = LtxSchemaRules {
        schemas: &checked,
        defects: Vec::new(),
      };

      if let Some(defect) = rules.find_value_defect(name) {
        Self::open_value(&mut checked, name);
        defects.push(defect);
      }
    }

    (checked, defects)
  }

  /// Returns whether what a `value` takes is unknown, since a shared one it names, however deep, is open to anything:
  /// it may be one refused.
  pub(crate) fn is_unknown(&self, value: &LtxSchemaType) -> bool {
    self.schemas.list_nested(value).into_iter().any(|inner| match inner {
      LtxSchemaType::Schema(name) => self
        .schemas
        .get(name)
        .is_some_and(|named| named.value == Some(LtxSchemaType::ANY)),
      _ => false,
    })
  }

  /// Returns the rule that the schema `name`, which describes one value, breaks.
  fn find_value_defect(&self, name: &str) -> Option<LtxSchemaDefect> {
    let declaration: &str = LtxSchemaKeyword::Value.as_name();
    let schema: &LtxSchema = self.schemas.get(name)?;
    let value: &LtxSchemaType = schema.value.as_ref()?;

    if schema.list_declared().next().is_some() || schema.kind.is_some() || !schema.built_in.is_empty() {
      return Some(LtxSchemaDefect::new(
        name,
        declaration,
        "describes one value, which has neither fields nor a kind",
      ));
    }

    if let Some(target) = self.find_unresolved(value) {
      return Some(self.create_unresolved(name, declaration, target));
    }

    let message: String = self.check_type(value).err()?;

    Some(LtxSchemaDefect::new(name, declaration, message))
  }

  /// Lets the one value of the schema `name` be anything.
  fn open_value(schemas: &mut LtxSchemaSet, name: &str) {
    if let Some(schema) = schemas.schemas.get_mut(name) {
      schema.value = Some(LtxSchemaType::ANY);
    }
  }

  /// Returns the names of the schemas that describe one value, each after those that its value names.
  fn order_values(schemas: &LtxSchemaSet) -> Vec<&str> {
    let mut ordered: Vec<&str> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    // Each stands here until those it names are ordered, and is then met again.
    let mut open: Vec<(&str, bool)> = schemas
      .iter()
      .filter(|(_, schema)| schema.value.is_some())
      .map(|(name, _)| (name, false))
      .collect();

    while let Some((name, is_met)) = open.pop() {
      if is_met {
        ordered.push(name);
      } else if seen.insert(name) {
        open.push((name, true));

        if let Some(schema) = schemas.get(name) {
          open.extend(
            Self::list_value_leads(schemas, schema)
              .into_iter()
              .map(|lead| (lead.target, false)),
          );
        }
      }
    }

    ordered
  }

  /// Returns the schemas of one value that the value of `schema` names.
  fn list_value_leads<'s>(schemas: &'s LtxSchemaSet, schema: &'s LtxSchema) -> Vec<LtxSchemaLead<'s>> {
    let mut leads: Vec<LtxSchemaLead<'_>> = Vec::new();
    let mut open: Vec<&LtxSchemaType> = schema.value.iter().collect();

    while let Some(value) = open.pop() {
      if let LtxSchemaType::Schema(name) = value
        && schemas.get(name).is_some_and(|named| named.value.is_some())
      {
        leads.push(LtxSchemaLead {
          declaration: LtxSchemaKeyword::Value.as_name(),
          word: None,
          target: name,
        });
      }

      open.extend(value.list_inner());
    }

    leads
  }
}
