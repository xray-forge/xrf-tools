//! The guide's tables hold what the code does.

use crate::keyword::ltx_schema_keyword::LtxSchemaKeyword;
use crate::keyword::ltx_schema_keyword_place::LtxSchemaKeywordPlace;
use crate::value::ltx_schema_scalar::LtxSchemaScalar;

/// Returns the first two cells of each row in the README's tables, without their padding.
fn list_rows() -> Vec<(&'static str, &'static str)> {
  include_str!("../../README.md")
    .lines()
    .filter_map(|line| {
      let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);

      Some((cells.next()?, cells.next()?))
    })
    .collect()
}

#[test]
fn the_guide_describes_every_keyword_and_type_as_the_code_does() {
  let rows: Vec<(&str, &str)> = list_rows();
  let missing: Vec<String> = LtxSchemaKeyword::ALL
    .into_iter()
    .map(|keyword| {
      let name: String = match keyword.get_place() {
        LtxSchemaKeywordPlace::Field => format!("`x.{}`", keyword.as_name()),
        _ => format!("`{}`", keyword.as_name()),
      };

      (name, keyword.get_help())
    })
    .chain(
      LtxSchemaScalar::ALL
        .into_iter()
        .map(|scalar| (format!("`{}`", scalar.as_name()), scalar.get_help())),
    )
    .filter(|(name, help)| !rows.contains(&(name, help)))
    .map(|(name, help)| format!("| {name} | {help} |"))
    .collect();

  assert_eq!(missing, Vec::<String>::new(), "rows the README lacks");
}
