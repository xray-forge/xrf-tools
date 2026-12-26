//! TypeScript as text, as a parsed tree and as a Specta format; these modules depend on nothing else in the crate.

mod declaration_normalizer;
mod type_reference;
mod typescript_format;
mod typescript_syntax;

pub(crate) use declaration_normalizer::DeclarationNormalizer;
pub(crate) use type_reference::TypeReference;
pub(crate) use typescript_format::TypeScriptFormat;
pub(crate) use typescript_syntax::TypeScriptSyntax;
