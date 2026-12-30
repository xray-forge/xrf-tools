use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;
use crate::model::ltx_schema::LtxSchema;
use crate::model::ltx_schema_field::LtxSchemaField;
use crate::model::ltx_schema_pattern::LtxSchemaPattern;
use crate::model::ltx_schema_presence::LtxSchemaPresence;
use crate::read::declaration::ltx_schema_declaration::LtxSchemaDeclaration;
use crate::read::ltx_schema_issue::LtxSchemaIssue;
use crate::read::source::ltx_schema_inheritance::LtxSchemaLines;
use crate::read::source::ltx_schema_inherited_line::LtxSchemaInheritedLine;
use crate::read::source::ltx_schema_line::LtxSchemaLine;
use crate::read::source::ltx_schema_section::LtxSchemaSection;
use crate::rules::ltx_schema_defect::LtxSchemaDefect;
use crate::value::ltx_schema_type::LtxSchemaType;

/// Builder of a schema from its lines. A line that does not read is an issue, and takes any value.
pub(crate) struct LtxSchemaBuilder<'a> {
  issues: &'a mut Vec<LtxSchemaIssue>,
  schema: LtxSchema,
}

impl<'a> LtxSchemaBuilder<'a> {
  /// Characters that mean something in a schema, so no field's own name has them. `$` is not one, since X-Ray names
  /// fields such as `$spawn`.
  const MARKS: [char; 7] = ['"', '?', '*', '[', ']', '{', '}'];

  /// Builds the schema of `section`, whose fields and those of its parents are `lines`.
  pub(crate) fn build(
    section: &LtxSchemaSection,
    lines: &LtxSchemaLines<'_>,
    issues: &'a mut Vec<LtxSchemaIssue>,
  ) -> LtxSchema {
    let mut builder: Self = Self {
      issues,
      schema: LtxSchema::default(),
    };

    for line in section.lines.iter().filter(|line| line.is_of_schema()) {
      if let Err(message) = Self::read_own_line(line, &mut builder.schema) {
        builder.issues.push(line.create_issue(message));
      }
    }

    builder.read_fields(lines);

    builder.schema
  }

  /// Lets what `defect` is about, in its `schema`, take any value.
  pub(crate) fn open_declaration(schema: &mut LtxSchema, defect: &LtxSchemaDefect) {
    let declaration: &str = &defect.declaration;

    if let Some(word) = &defect.word {
      if let Some(field) = Self::find_field_mut(schema, declaration) {
        field.mapping.remove(word);
      }

      // Which fields the word joins is unknown.
      schema.rest = Some(Self::create_any());
    } else if declaration == LtxSchemaKeyword::Value.as_name() {
      schema.value = Some(LtxSchemaType::ANY);
      schema.rest = Some(Self::create_any());
    } else if declaration == LtxSchemaKeyword::Kind.as_name() {
      schema.kind = None;
    } else if declaration == LtxSchemaLine::REST {
      schema.rest = Some(Self::create_any());
    } else if let Some(field) = Self::find_field_mut(schema, declaration) {
      let is_joining: bool = !field.mapping.is_empty();

      *field = Self::create_any();

      if is_joining {
        // Which fields its words join is unknown.
        schema.rest = Some(Self::create_any());
      }
    }
  }

  /// Creates a field that may be left out and takes any value.
  pub(crate) fn create_any() -> LtxSchemaField {
    LtxSchemaField::new(LtxSchemaType::ANY, LtxSchemaPresence::Optional)
  }

  /// Reads a line about the schema itself.
  fn read_own_line(line: &LtxSchemaLine, schema: &mut LtxSchema) -> Result<(), String> {
    if line.name == LtxSchemaLine::REST {
      let read: Result<LtxSchemaField, String> = LtxSchemaDeclaration::read_always(&line.text);

      schema.rest = Some(read.clone().unwrap_or_else(|_| Self::create_any()));

      return read.map(drop);
    }

    match LtxSchemaKeyword::find(LtxSchemaKeywordPlace::Schema, &line.name)? {
      LtxSchemaKeyword::Kind if line.text.is_empty() => Err(String::from("names no kind")),
      LtxSchemaKeyword::Kind
        if line
          .text
          .contains(|it: char| it == '"' || it == '.' || it.is_whitespace()) =>
      {
        Err(format!("takes the kind as a header names it, not '{}'", line.text))
      }
      LtxSchemaKeyword::Kind => {
        schema.kind = Some(line.text.clone());

        Ok(())
      }
      LtxSchemaKeyword::Value => {
        let read: Result<LtxSchemaType, String> =
          LtxSchemaDeclaration::read_always(&line.text).map(|field| field.value);

        schema.value = Some(read.clone().unwrap_or(LtxSchemaType::ANY));

        read.map(drop)
      }
      _ => {
        schema.description = line.read_description()?;

        Ok(())
      }
    }
  }

  /// Reads the fields among `lines`, then the lines below them.
  fn read_fields(&mut self, lines: &LtxSchemaLines<'_>) {
    // Fields whose own line does not read, so nothing is said of the lines below them.
    let mut unread: Vec<&str> = Vec::new();

    for LtxSchemaInheritedLine { line, .. } in lines.values() {
      let (name, None) = line.split_name() else {
        continue;
      };

      if let Err(message) = Self::read_field(name, &line.text, &mut self.schema) {
        unread.push(name);
        self.issues.push(line.create_issue(message));
      }
    }

    for LtxSchemaInheritedLine { line, is_outdated } in lines.values() {
      let (name, Some(rest)) = line.split_name() else {
        continue;
      };

      if unread.contains(&name) {
        self.open_joined(rest);

        continue;
      }

      let read: Result<(), String> = match Self::find_field_mut(&mut self.schema, name) {
        Some(field) => Self::read_field_line(field, rest, line),
        None => Err(format!("'{name}' is no field of the schema")),
      };
      if let Err(message) = read
        && !is_outdated
      {
        self.open_joined(rest);
        self.issues.push(line.create_issue(message));
      }
    }
  }

  /// Allows any other field, unless the line below a field that ends in `rest` and does not read is a description: it
  /// may have joined the fields of another schema.
  fn open_joined(&mut self, rest: &str) {
    let keyword: &str = rest.split_once('.').map_or(rest, |(keyword, _)| keyword);

    if !matches!(
      LtxSchemaKeyword::find(LtxSchemaKeywordPlace::Field, keyword),
      Ok(LtxSchemaKeyword::FieldDescription | LtxSchemaKeyword::EnumDescriptions)
    ) {
      self.schema.rest = Some(Self::create_any());
    }
  }

  /// Reads the field or the pattern `name`. One that does not read takes any value.
  fn read_field(name: &str, text: &str, schema: &mut LtxSchema) -> Result<(), String> {
    let pattern: Option<&str> = name
      .strip_prefix('"')
      .and_then(|name| name.strip_suffix('"'))
      .filter(|name| !name.contains('"'));
    let Some(pattern) = pattern else {
      if name.is_empty() || name.contains(Self::MARKS) {
        // Which field it was meant for is unknown.
        schema.rest = Some(Self::create_any());

        return Err(format!(
          "'{name}' is no field name: '?' and '[]' go with its type, and a regular expression stands in quotes"
        ));
      }

      let read: Result<LtxSchemaField, String> = LtxSchemaDeclaration::read_field(text);

      schema
        .fields
        .insert(String::from(name), read.clone().unwrap_or_else(|_| Self::create_any()));

      return read.map(drop);
    };
    let read: Result<LtxSchemaField, String> = LtxSchemaDeclaration::read_always(text);

    match LtxSchemaPattern::new(pattern, read.clone().unwrap_or_else(|_| Self::create_any())) {
      Ok(pattern) => schema.patterns.push(pattern),
      Err(error) => {
        // Which fields it was meant for is unknown.
        schema.rest = Some(Self::create_any());

        // The error draws the expression on lines of its own, and ends with the reason.
        let error: String = error.to_string();
        let reason: &str = error.lines().last().unwrap_or_default();

        return Err(format!(
          "is no regular expression: {}",
          reason.strip_prefix("error: ").unwrap_or(reason)
        ));
      }
    }

    read.map(drop)
  }

  /// Reads a line below `field`, whose name goes on with `rest` after the field's own.
  fn read_field_line(field: &mut LtxSchemaField, rest: &str, line: &LtxSchemaLine) -> Result<(), String> {
    let (name, word) = rest
      .split_once('.')
      .map_or((rest, None), |(keyword, word)| (keyword, Some(word)));
    let keyword: LtxSchemaKeyword = LtxSchemaKeyword::find(LtxSchemaKeywordPlace::Field, name)
      .map_err(|message| format!("{message}; a field name with a dot takes quotes"))?;

    match (keyword, word) {
      (LtxSchemaKeyword::FieldDescription, None) => {
        field.description = line.read_description()?;

        Ok(())
      }
      (LtxSchemaKeyword::FieldDescription, Some(_)) => Err(format!("'{name}' takes no word after it")),
      (_, None) => Err(format!("'{name}' takes a word after it: '{name}.word'")),
      (LtxSchemaKeyword::Mapping, Some(word)) => {
        let schema: &str = line
          .text
          .strip_prefix('$')
          .ok_or_else(|| String::from("maps to a schema, whose name starts with '$'"))?;

        field
          .mapping
          .insert(String::from(word), LtxSchemaDeclaration::read_schema_name(schema));

        Ok(())
      }
      (_, Some(word)) => {
        if field.value.describe_enum_value(word, &line.read_description()?) {
          Ok(())
        } else {
          Err(format!("'{word}' is no word of the field"))
        }
      }
    }
  }

  /// Returns the field or the pattern that a file writes as `name`.
  fn find_field_mut<'s>(schema: &'s mut LtxSchema, name: &str) -> Option<&'s mut LtxSchemaField> {
    if let Some(field) = schema.fields.get_mut(name) {
      return Some(field);
    }

    schema
      .patterns
      .iter_mut()
      .find(|pattern| pattern.get_name() == name)
      .map(|pattern| &mut pattern.field)
  }
}
