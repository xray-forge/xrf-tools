use xrf_error::XrfResult;
use xrf_typescript::TypeScriptNodeRenderer;
use xrf_typescript::swc_common::sync::Lrc;
use xrf_typescript::swc_common::{DUMMY_SP, SourceMap};
use xrf_typescript::swc_ecma_ast::{
  Expr, Lit, ModuleItem, Prop, PropName, PropOrSpread, TsArrayType, TsEntityName, TsType, TsTypeElement,
  TsUnionOrIntersectionType,
};
use xrf_typescript::swc_ecma_visit::{VisitMut, VisitMutWith};

/// Rewrites a declaration so that only a change of shape changes its text: drops parentheses, writes `Array<T>` as
/// `T[]`, and sorts members whose order has no meaning.
pub(crate) struct DeclarationNormalizer<'a> {
  source_map: &'a Lrc<SourceMap>,
  /// First failure to render a type for sorting, kept because a visitor cannot return it.
  failure: XrfResult,
}

impl<'a> DeclarationNormalizer<'a> {
  /// Normalizes `item`, parsed from the source in `source_map`.
  ///
  /// # Errors
  ///
  /// Returns an error when a member of a union or an intersection cannot be rendered for sorting.
  pub(crate) fn normalize(item: &mut ModuleItem, source_map: &'a Lrc<SourceMap>) -> XrfResult {
    let mut normalizer: Self = Self {
      source_map,
      failure: Ok(()),
    };

    item.visit_mut_with(&mut normalizer);

    normalizer.failure
  }

  /// Returns the sort key of a normalized union or intersection member: its canonical text.
  fn order_type(&mut self, member: &TsType) -> String {
    TypeScriptNodeRenderer::render(member, self.source_map).unwrap_or_else(|error| {
      self.failure = Err(error);

      String::new()
    })
  }

  /// Returns the element type of an `Array<T>` reference, or `None` for another type.
  fn get_array_element(ts_type: &TsType) -> Option<&TsType> {
    let TsType::TsTypeRef(reference) = ts_type else {
      return None;
    };
    let TsEntityName::Ident(name) = &reference.type_name else {
      return None;
    };

    match reference.type_params.as_ref()?.params.as_slice() {
      [element] if name.sym == *"Array" => Some(element),
      _ => None,
    }
  }

  /// Returns the declared name of a type member.
  fn get_element_name(member: &TsTypeElement) -> String {
    let TsTypeElement::TsPropertySignature(property) = member else {
      return String::new();
    };

    match property.key.as_ref() {
      Expr::Ident(identifier) => identifier.sym.to_string(),
      Expr::Lit(Lit::Str(literal)) => literal.value.to_string_lossy().to_string(),
      _ => String::new(),
    }
  }

  /// Returns the name of an object literal's property.
  fn get_property_name(property: &PropOrSpread) -> String {
    let PropOrSpread::Prop(declared) = property else {
      return String::new();
    };

    match declared.as_ref() {
      Prop::Shorthand(identifier) => identifier.sym.to_string(),
      Prop::KeyValue(entry) => match &entry.key {
        PropName::Ident(identifier) => identifier.sym.to_string(),
        PropName::Str(literal) => literal.value.to_string_lossy().to_string(),
        _ => String::new(),
      },
      _ => String::new(),
    }
  }
}

impl VisitMut for DeclarationNormalizer<'_> {
  fn visit_mut_ts_type(&mut self, ts_type: &mut TsType) {
    while let TsType::TsParenthesizedType(parenthesized) = ts_type {
      *ts_type = (*parenthesized.type_ann).clone();
    }

    if let Some(element) = Self::get_array_element(ts_type) {
      *ts_type = TsType::TsArrayType(TsArrayType {
        span: DUMMY_SP,
        elem_type: Box::new(element.clone()),
      });
    }

    ts_type.visit_mut_children_with(self);

    if let TsType::TsUnionOrIntersectionType(composite) = ts_type {
      let members: &mut Vec<Box<TsType>> = match composite {
        TsUnionOrIntersectionType::TsUnionType(union) => &mut union.types,
        TsUnionOrIntersectionType::TsIntersectionType(intersection) => &mut intersection.types,
      };

      members.sort_by_cached_key(|member| self.order_type(member));
    }
  }

  fn visit_mut_ts_type_elements(&mut self, members: &mut Vec<TsTypeElement>) {
    members.visit_mut_children_with(self);
    members.sort_by_cached_key(Self::get_element_name);
  }

  fn visit_mut_expr(&mut self, expression: &mut Expr) {
    while let Expr::Paren(parenthesized) = expression {
      *expression = (*parenthesized.expr).clone();
    }

    expression.visit_mut_children_with(self);
  }

  fn visit_mut_prop_or_spreads(&mut self, properties: &mut Vec<PropOrSpread>) {
    properties.visit_mut_children_with(self);
    properties.sort_by_cached_key(Self::get_property_name);
  }
}
