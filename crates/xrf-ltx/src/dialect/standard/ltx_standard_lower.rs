use xrf_error::{XrfError, XrfResult};

use crate::dialect::{LtxStandardDialect, LtxStandardLowering, LtxTextInterner};
use crate::document::{LtxDocument, LtxParser};
use crate::ltx::Ltx;

impl LtxStandardDialect {
  /// Lowers one document, sharing its text through `interner`, which spans a root and every file it includes.
  ///
  /// # Errors
  ///
  /// Returns an error when a section is declared twice, an include is named twice, or the file has a DLTX operation.
  pub(crate) fn lower_with(document: &LtxDocument, interner: &mut LtxTextInterner) -> XrfResult<Ltx> {
    let mut lowering: LtxStandardLowering<'_> = LtxStandardLowering::sharing_keys_and_values(interner);

    for item in &document.items {
      lowering.push(item)?;
    }

    Ok(lowering.finish(document.skipped_checks.clone()))
  }

  /// Parses and lowers one document statement by statement, without holding the parsed document.
  ///
  /// A parse error outranks any lowering refusal, wherever each occurs. Keys are shared, values are not (see
  /// [`LtxStandardLowering`]).
  ///
  /// # Errors
  ///
  /// Returns an error when the text does not parse, or for what [`Self::lower_with`] refuses.
  pub(crate) fn parse_and_lower(text: &str) -> XrfResult<Ltx> {
    let mut parser: LtxParser<'_> = LtxParser::new(text.chars());
    let mut keys: LtxTextInterner = LtxTextInterner::default();
    let mut lowering: LtxStandardLowering<'_> = LtxStandardLowering::sharing_keys(&mut keys);
    let mut refusal: Option<XrfError> = None;

    while let Some(item) = parser.parse_next_item()? {
      // After the first refusal the rest is still parsed, since a parse error outranks it.
      if refusal.is_none()
        && let Err(error) = lowering.push(&item)
      {
        refusal = Some(error);
      }
    }

    match refusal {
      Some(refusal) => Err(refusal),
      None => Ok(lowering.finish(parser.take_skipped_checks())),
    }
  }
}
