//! Reading one source's `extern(...)` calls: the call itself, the value it publishes, a callable's signature, the
//! JSDoc above it, and the located errors any of them raises.

pub(crate) mod declaration_source;
pub(crate) mod extern_declaration_parser;
pub(crate) mod extern_js_doc;
pub(crate) mod extern_signature_parser;
pub(crate) mod extern_statement;
pub(crate) mod extern_value_parser;

pub(crate) use crate::parse::declaration::declaration_source::DeclarationSource;
pub(crate) use crate::parse::declaration::extern_declaration_parser::ExternDeclarationParser;
pub(crate) use crate::parse::declaration::extern_statement::ExternStatement;
