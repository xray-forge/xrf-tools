use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::ext::IdentExt;
use syn::punctuated::Punctuated;
use syn::{
  Attribute, Data, DataEnum, DataStruct, DeriveInput, Error, Expr, Field, Fields, LitStr, Token, Type, TypePath,
};

/// Expands `#[derive(SettingSchema)]`: a struct describes each field it does not skip under its serialized name
/// and holds each to that description, a unit enum is a choice of its variants as they serialize.
pub(crate) fn expand(input: &DeriveInput) -> syn::Result<TokenStream> {
  let name: &Ident = &input.ident;

  if !input.generics.params.is_empty() {
    return Err(Error::new_spanned(
      &input.generics,
      "`SettingSchema` cannot be derived for a generic type",
    ));
  }

  let schema: TokenStream = quote!(::xrf_setting_schema);
  match &input.data {
    Data::Struct(DataStruct {
      fields: Fields::Named(fields),
      ..
    }) => {
      let is_camel_case: bool = match read_serde_string(&input.attrs, "rename_all")? {
        None => false,
        Some(rule) if rule.value() == "camelCase" => true,
        Some(rule) => {
          return Err(Error::new_spanned(
            rule,
            "`SettingSchema` reads a struct's fields as written or under `rename_all = \"camelCase\"`",
          ));
        }
      };
      let mut entries: Vec<TokenStream> = Vec::new();
      let mut holds: Vec<TokenStream> = Vec::new();
      let mut access: GroupAccess = GroupAccess::default();

      for field in &fields.named {
        if let Some(FieldCode {
          entry,
          hold,
          access: field_access,
        }) = describe_field(field, is_camel_case, &schema)?
        {
          entries.push(entry);
          holds.push(hold);
          access.push(field_access);
        }
      }

      let access: TokenStream = access.expand(&schema);

      Ok(quote! {
        impl #schema::SettingSchema for #name {
          fn describe() -> #schema::SettingNode {
            let mut group: ::std::collections::BTreeMap<::std::string::String, #schema::SettingNode> =
              ::std::collections::BTreeMap::new();

            #(#entries)*
            #schema::SettingNode::Group(group)
          }

          fn hold_to_bounds(&mut self) {
            #(#holds)*
          }

          #access
        }
      })
    }
    // A choice is held by its type: serde reads no other value into it. It is one setting's value, so it converts as a
    // number does (`SettingScalar`), its variants by the names it describes.
    Data::Enum(choices) => {
      let choices: Vec<Choice> = list_choices(input, choices)?;
      let values: Vec<&String> = choices.iter().map(|choice| &choice.value).collect();
      let variants: Vec<&Ident> = choices.iter().map(|choice| &choice.variant).collect();
      let value: TokenStream = quote!(::std::option::Option<#schema::SettingValue>);

      Ok(quote! {
        impl #schema::SettingSchema for #name {
          fn describe() -> #schema::SettingNode {
            #schema::SettingNode::Field(#schema::SettingField::from(#schema::SettingKind::Choice {
              values: ::std::vec![#(::std::string::String::from(#values)),*],
            }))
          }

          fn visit_settings(
            &self,
            keys: &mut ::std::vec::Vec<&'static str>,
            visit: &mut dyn ::std::ops::FnMut(&[&'static str], #value),
          ) {
            visit(keys, #schema::SettingScalar::to_setting_value(self));
          }

          fn read_setting(&self, keys: &[&str]) -> ::std::result::Result<#value, #schema::SettingRefusal> {
            #schema::SettingAccess::read_scalar(self, keys)
          }

          fn write_setting(
            &mut self,
            keys: &[&str],
            value: #value,
          ) -> ::std::result::Result<(), #schema::SettingRefusal> {
            #schema::SettingAccess::write_scalar(self, keys, value)
          }
        }

        impl #schema::SettingScalar for #name {
          fn to_setting_value(&self) -> #value {
            ::std::option::Option::Some(#schema::SettingValue::Choice(::std::string::String::from(match self {
              #(Self::#variants => #values,)*
            })))
          }

          fn from_setting_value(value: #value) -> ::std::result::Result<Self, #schema::SettingRefusal> {
            match value {
              ::std::option::Option::Some(#schema::SettingValue::Choice(word)) => match word.as_str() {
                #(#values => ::std::result::Result::Ok(Self::#variants),)*
                _ => ::std::result::Result::Err(#schema::SettingRefusal::Choice { value: word }),
              },
              ::std::option::Option::Some(_) => {
                ::std::result::Result::Err(#schema::SettingRefusal::Kind { expected: "a choice" })
              }
              ::std::option::Option::None => ::std::result::Result::Err(#schema::SettingRefusal::NotOptional),
            }
          }
        }
      })
    }
    _ => Err(Error::new_spanned(
      name,
      "`SettingSchema` can only be derived for a struct with named fields or an enum of unit variants",
    )),
  }
}

/// How one field is described, read from its `#[setting(..)]`.
enum Described {
  /// A number between bounds.
  Number(Box<NumberBounds>),
  /// A list of numbers between bounds, from the least to the most given, or an array's length.
  List(Box<ListBounds>),
  /// One of the values a host lists at run time under the name the expression gives.
  Supplied(Box<Expr>),
  /// By its type's own description: a flag, a choice or a group.
  ByType,
}

/// A field's `#[setting(..)]`: how it is described, what none means where it is an `Option`, and whether it is a
/// tunable.
struct FieldSetting {
  described: Described,
  none: Option<LitStr>,
  is_tuning: bool,
}

/// A list's bounds and how many numbers it holds, as its `#[setting(..)]` gives them: no count for an array, which holds
/// its length.
struct ListBounds {
  min: Expr,
  max: Expr,
  least: Option<Expr>,
  most: Option<Expr>,
}

/// A number's bounds as its `#[setting(..)]` gives them, each an expression cast to `f32` where expanded.
struct NumberBounds {
  min: Expr,
  max: Expr,
  is_integer: bool,
  recommended: Option<(Expr, Expr)>,
  wasted_above: Option<Expr>,
}

/// The code one described field adds to its struct's methods.
struct FieldCode {
  /// The insertion of its description into the struct's group under its serialized name.
  entry: TokenStream,
  /// The statement holding the field to that description.
  hold: TokenStream,
  access: FieldAccess,
}

/// The code reading and writing one described field by keys.
struct FieldAccess {
  /// The statements visiting its settings under its serialized name.
  visit: TokenStream,
  /// The match arm reading the setting at the keys left past its serialized name.
  read: TokenStream,
  /// The match arm writing the setting at the keys left past its serialized name.
  write: TokenStream,
}

/// A unit variant of a choice and its value as serde writes it.
struct Choice {
  variant: Ident,
  value: String,
}

/// A struct's typed access by keys, gathered field by field: each field's visit in turn, and its read and write matched
/// by its serialized name.
#[derive(Default)]
struct GroupAccess {
  visits: Vec<TokenStream>,
  reads: Vec<TokenStream>,
  writes: Vec<TokenStream>,
}

impl GroupAccess {
  /// Adds a described field's visit, read and write.
  fn push(&mut self, FieldAccess { visit, read, write }: FieldAccess) {
    self.visits.push(visit);
    self.reads.push(read);
    self.writes.push(write);
  }

  /// The struct's `visit_settings`, `read_setting` and `write_setting`, a name no field has refused.
  fn expand(&self, schema: &TokenStream) -> TokenStream {
    let Self { visits, reads, writes } = self;
    // A struct whose fields are all skipped visits nothing and matches no key past its first.
    let is_empty: bool = visits.is_empty();
    let name = |used: &str| {
      if is_empty {
        format_ident!("_{used}")
      } else {
        format_ident!("{used}")
      }
    };
    let (keys, visit, written): (Ident, Ident, Ident) = (name("keys"), name("visit"), name("value"));
    let rest: TokenStream = if is_empty { quote!(..) } else { quote!(rest @ ..) };
    let value: TokenStream = quote!(::std::option::Option<#schema::SettingValue>);
    let result: TokenStream = quote!(::std::result::Result<#value, #schema::SettingRefusal>);
    let unknown: TokenStream = quote! {
      _ => ::std::result::Result::Err(#schema::SettingRefusal::Unknown {
        key: ::std::string::String::from(*key),
      }),
    };

    quote! {
      fn visit_settings(
        &self,
        #keys: &mut ::std::vec::Vec<&'static str>,
        #visit: &mut dyn ::std::ops::FnMut(&[&'static str], #value),
      ) {
        #(#visits)*
      }

      fn read_setting(&self, keys: &[&str]) -> #result {
        let [key, #rest] = keys else {
          return ::std::result::Result::Err(#schema::SettingRefusal::Group);
        };

        match *key {
          #(#reads)*
          #unknown
        }
      }

      fn write_setting(
        &mut self,
        keys: &[&str],
        #written: #value,
      ) -> ::std::result::Result<(), #schema::SettingRefusal> {
        let [key, #rest] = keys else {
          return ::std::result::Result::Err(#schema::SettingRefusal::Group);
        };

        match *key {
          #(#writes)*
          #unknown
        }
      }
    }
  }
}

/// The code of one field, named as serde writes it; none for a field skipped, which no kind of the schema's holds or
/// the settings never set (its doc says which; a preset choosing it is no reason, that being its consumer's to select).
/// An `Option` is described as its inner type with what none means, held when set and left none otherwise.
fn describe_field(field: &Field, is_camel_case: bool, schema: &TokenStream) -> syn::Result<Option<FieldCode>> {
  let ident: &Ident = field.ident.as_ref().expect("named fields");
  let key: String = match read_serde_string(&field.attrs, "rename")? {
    Some(renamed) => renamed.value(),
    None if is_camel_case => format_camel_case(&ident.unraw().to_string()),
    None => ident.unraw().to_string(),
  };
  let ty: &Type = &field.ty;
  let holder: TokenStream = quote!(#schema::SettingBounds);
  let Some(FieldSetting {
    described,
    none,
    is_tuning,
  }) = read_setting(field)?
  else {
    return Ok(None);
  };

  let inner: Option<&Type> = find_option_inner(ty);

  match (inner, &none) {
    (Some(_), None) => {
      return Err(Error::new_spanned(
        field,
        "an `Option` setting names what none means: `#[setting(none = \"..\")]`",
      ));
    }
    (None, Some(none)) => return Err(Error::new_spanned(none, "`none = ..` is for an `Option` setting")),
    _ => {}
  }

  // One value converts through its type's `SettingScalar`: a number, a list, a supplied choice, or an `Option` of a flag
  // or a choice, a group never being optional. Anything else is a flag, a choice or a group reached through its type's
  // schema.
  let access: FieldAccess = match (&described, inner) {
    (Described::Number(_) | Described::List(_) | Described::Supplied(_), _) | (Described::ByType, Some(_)) => {
      FieldAccess {
        visit: quote!(visit(keys, #schema::SettingScalar::to_setting_value(&self.#ident));),
        read: quote!(#schema::SettingAccess::read_scalar(&self.#ident, rest)),
        write: quote!(#schema::SettingAccess::write_scalar(&mut self.#ident, rest, value)),
      }
    }
    (Described::ByType, None) => FieldAccess {
      visit: quote!(#schema::SettingSchema::visit_settings(&self.#ident, keys, visit);),
      read: quote!(#schema::SettingSchema::read_setting(&self.#ident, rest)),
      write: quote!(#schema::SettingSchema::write_setting(&mut self.#ident, rest, value)),
    },
  };
  let FieldAccess { visit, read, write } = access;

  let (node, hold): (TokenStream, TokenStream) = match described {
    Described::Number(bounds) => {
      let NumberBounds {
        min,
        max,
        is_integer,
        recommended,
        wasted_above,
      } = *bounds;
      let number: &Type = inner.unwrap_or(ty);
      let is_integer_typed: bool = is_integer_type(number);
      let value: TokenStream = if inner.is_some() {
        quote!(value)
      } else {
        quote!(self.#ident)
      };
      let held: TokenStream = if is_integer_typed {
        quote!(::std::cmp::Ord::clamp(#value, (#min) as #number, (#max) as #number))
      } else {
        quote!(#holder::hold_number(#value, (#min) as f32, (#max) as f32, #is_integer))
      };
      let hold: TokenStream = if inner.is_some() {
        quote!(self.#ident = self.#ident.map(|value| #held);)
      } else {
        quote!(self.#ident = #held;)
      };
      let is_integer: bool = is_integer || is_integer_typed;
      let recommended: TokenStream = match recommended {
        Some((low, high)) => quote!(::std::option::Option::Some([(#low) as f32, (#high) as f32])),
        None => quote!(::std::option::Option::None),
      };
      let wasted_above: TokenStream = match wasted_above {
        Some(value) => quote!(::std::option::Option::Some((#value) as f32)),
        None => quote!(::std::option::Option::None),
      };

      let node: TokenStream = quote! {
        #schema::SettingNode::Field(#schema::SettingField::from(#schema::SettingKind::Number(#schema::SettingNumber {
          min: (#min) as f32,
          max: (#max) as f32,
          is_integer: #is_integer,
          recommended: #recommended,
          wasted_above: #wasted_above,
        })))
      };

      (node, hold)
    }
    Described::List(list) => {
      if inner.is_some() {
        return Err(Error::new_spanned(ty, "a list is never none: an empty one is"));
      }

      let ListBounds { min, max, least, most } = *list;
      let (least, most, hold): (TokenStream, TokenStream, TokenStream) = match ty {
        Type::Array(array) => {
          if let Some(given) = least.as_ref().or(most.as_ref()) {
            return Err(Error::new_spanned(
              given,
              "an array holds its length: it takes no `least` or `most`",
            ));
          }

          let length: &Expr = &array.len;

          (
            quote!(#length),
            quote!(#length),
            quote!(#holder::hold_numbers(&mut self.#ident, (#min) as f32, (#max) as f32);),
          )
        }
        _ => {
          let Some(most) = most else {
            return Err(Error::new_spanned(field, "a list is given the `most = ..` it holds"));
          };

          (
            least.map_or_else(|| quote!(0), |least| quote!(#least)),
            quote!(#most),
            quote!(#holder::hold_list(&mut self.#ident, (#min) as f32, (#max) as f32, (#most) as usize);),
          )
        }
      };

      (
        quote! {
          #schema::SettingNode::Field(#schema::SettingField::from(#schema::SettingKind::List {
            min: (#min) as f32,
            max: (#max) as f32,
            least: (#least) as u32,
            most: (#most) as u32,
          }))
        },
        hold,
      )
    }
    // Its host holds it to the values it lists, which the description cannot know.
    Described::Supplied(list) => (
      quote! {
        #schema::SettingNode::Field(#schema::SettingField::from(#schema::SettingKind::Supplied {
          list: ::std::string::String::from(#list),
        }))
      },
      TokenStream::new(),
    ),
    Described::ByType => match inner {
      Some(inner) => (
        quote!(<#inner as #schema::SettingSchema>::describe()),
        quote! {
          if let ::std::option::Option::Some(value) = &mut self.#ident {
            #schema::SettingSchema::hold_to_bounds(value);
          }
        },
      ),
      None => (
        quote!(<#ty as #schema::SettingSchema>::describe()),
        quote!(#schema::SettingSchema::hold_to_bounds(&mut self.#ident);),
      ),
    },
  };
  let node: TokenStream = match &none {
    Some(none) => quote!(#node.into_optional(#none)),
    None => node,
  };
  let node: TokenStream = if is_tuning { quote!(#node.into_tuning()) } else { node };

  Ok(Some(FieldCode {
    entry: quote! {
      group.insert(::std::string::String::from(#key), #node);
    },
    hold,
    access: FieldAccess {
      visit: quote! {
        keys.push(#key);
        #visit
        keys.pop();
      },
      read: quote!(#key => #read,),
      write: quote!(#key => #write,),
    },
  }))
}

/// A field's `#[setting(..)]`: `skip`; `min = .., max = ..` with `integer`, `recommended = [.., ..]` and
/// `wasted_above = ..` for a number; `list, min = .., max = ..` with `most = ..` and `least = ..` for a `Vec`, an
/// array holding its length; or `supplied = ..` for a choice a host lists at run time; a field with none of them is
/// described by its type. Beside any of those but `skip`, `none = ".."` says what none means for an `Option`, and
/// `tuning` marks a tunable (every field of a group so marked). None for a field skipped.
fn read_setting(field: &Field) -> syn::Result<Option<FieldSetting>> {
  let attrs: Vec<&Attribute> = field
    .attrs
    .iter()
    .filter(|attr| attr.path().is_ident("setting"))
    .collect();

  let attr: &Attribute = match attrs.as_slice() {
    [] => {
      return Ok(Some(FieldSetting {
        described: Described::ByType,
        none: None,
        is_tuning: false,
      }));
    }
    [attr] => attr,
    [_, extra, ..] => return Err(Error::new_spanned(extra, "a field takes one `#[setting(..)]`")),
  };

  let (mut is_skipped, mut is_list, mut is_integer, mut is_tuning) = (false, false, false, false);
  let (mut min, mut max, mut least, mut most): (Option<Expr>, Option<Expr>, Option<Expr>, Option<Expr>) =
    (None, None, None, None);
  let mut wasted_above: Option<Expr> = None;
  let mut recommended: Option<(Expr, Expr)> = None;
  let mut none: Option<LitStr> = None;
  let mut supplied: Option<Expr> = None;

  attr.parse_nested_meta(|meta| {
    if meta.path.is_ident("skip") {
      is_skipped = true;
    } else if meta.path.is_ident("supplied") {
      supplied = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("list") {
      is_list = true;
    } else if meta.path.is_ident("integer") {
      is_integer = true;
    } else if meta.path.is_ident("tuning") {
      is_tuning = true;
    } else if meta.path.is_ident("none") {
      none = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("min") {
      min = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("max") {
      max = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("least") {
      least = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("most") {
      most = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("wasted_above") {
      wasted_above = Some(meta.value()?.parse()?);
    } else if meta.path.is_ident("recommended") {
      let value: syn::parse::ParseStream<'_> = meta.value()?;
      let range: syn::parse::ParseBuffer<'_>;

      syn::bracketed!(range in value);
      let bounds: Vec<Expr> = Punctuated::<Expr, Token![,]>::parse_terminated(&range)?
        .into_iter()
        .collect();
      let [low, high]: [Expr; 2] = bounds
        .try_into()
        .map_err(|_| meta.error("`recommended` is a range: `[low, high]`"))?;

      recommended = Some((low, high));
    } else {
      return Err(meta.error(
        "expected `skip`, `list`, `integer`, `tuning`, `none = \"..\"`, `supplied = ..`, `min = ..`, `max = ..`, \
         `least = ..`, `most = ..`, `recommended = [.., ..]` or `wasted_above = ..`",
      ));
    }

    Ok(())
  })?;

  let is_bounded: bool = is_list
    || is_integer
    || min.is_some()
    || max.is_some()
    || least.is_some()
    || most.is_some()
    || recommended.is_some()
    || wasted_above.is_some();

  if is_skipped {
    if is_bounded || is_tuning || none.is_some() || supplied.is_some() {
      return Err(Error::new_spanned(attr, "`skip` takes nothing beside it"));
    }

    return Ok(None);
  }

  if let Some(list) = supplied {
    if is_bounded {
      return Err(Error::new_spanned(
        attr,
        "a supplied choice takes no bounds: its host lists its values",
      ));
    }

    return Ok(Some(FieldSetting {
      described: Described::Supplied(Box::new(list)),
      none,
      is_tuning,
    }));
  }

  if !is_bounded {
    return Ok(Some(FieldSetting {
      described: Described::ByType,
      none,
      is_tuning,
    }));
  }

  let (Some(min), Some(max)) = (min, max) else {
    return Err(Error::new_spanned(
      attr,
      "a number or a list is given its `min = ..` and `max = ..`",
    ));
  };

  let described: Described = if is_list {
    Described::List(Box::new(ListBounds { min, max, least, most }))
  } else if let Some(count) = least.or(most) {
    return Err(Error::new_spanned(count, "`least` and `most` are a list's"));
  } else {
    Described::Number(Box::new(NumberBounds {
      min,
      max,
      is_integer,
      recommended,
      wasted_above,
    }))
  };

  Ok(Some(FieldSetting {
    described,
    none,
    is_tuning,
  }))
}

/// Each unit variant's name as serde writes it: its `#[serde(rename = "..")]`, or the enum's `rename_all` applied.
fn list_choices(input: &DeriveInput, choices: &DataEnum) -> syn::Result<Vec<Choice>> {
  let rule: Option<LitStr> = read_serde_string(&input.attrs, "rename_all")?;

  choices
    .variants
    .iter()
    .map(|variant| {
      if !matches!(variant.fields, Fields::Unit) {
        return Err(Error::new_spanned(variant, "a choice's variants carry no data"));
      }

      let name: String = variant.ident.unraw().to_string();
      let value: String = match (read_serde_string(&variant.attrs, "rename")?, &rule) {
        (Some(renamed), _) => renamed.value(),
        (None, None) => name,
        (None, Some(rule)) => apply_rename_rule(rule, &name)?,
      };

      Ok(Choice {
        variant: variant.ident.clone(),
        value,
      })
    })
    .collect()
}

/// The string a `#[serde(key = "..")]` among `attrs` gives, ignoring serde's other keys.
fn read_serde_string(attrs: &[Attribute], key: &str) -> syn::Result<Option<LitStr>> {
  let mut found: Option<LitStr> = None;

  for attr in attrs.iter().filter(|attr| attr.path().is_ident("serde")) {
    attr.parse_nested_meta(|meta| {
      if meta.path.is_ident(key) {
        found = Some(meta.value()?.parse()?);
      } else if meta.input.peek(syn::Token![=]) {
        // Another key's value, read past so the next key parses.
        meta.value()?.parse::<Expr>()?;
      } else if meta.input.peek(syn::token::Paren) {
        let _nested: syn::parse::ParseBuffer<'_>;

        syn::parenthesized!(_nested in meta.input);
      }

      Ok(())
    })?;
  }

  Ok(found)
}

/// A variant's name, written in Rust's `PascalCase`, under the `rename_all` rule serde applies.
fn apply_rename_rule(rule: &LitStr, name: &str) -> syn::Result<String> {
  let words: Vec<String> = split_pascal_case(name);

  Ok(match rule.value().as_str() {
    "camelCase" => format_camel_case(&words.join("_")),
    "snake_case" => words.join("_"),
    "lowercase" => words.concat(),
    "kebab-case" => words.join("-"),
    "SCREAMING_SNAKE_CASE" => words.join("_").to_uppercase(),
    "PascalCase" => name.to_owned(),
    _ => {
      return Err(Error::new_spanned(
        rule,
        "`SettingSchema` does not read this `rename_all` rule",
      ));
    }
  })
}

/// `RayReconstructed` as `["ray", "reconstructed"]`, a digit kept with the word before it.
fn split_pascal_case(name: &str) -> Vec<String> {
  let mut words: Vec<String> = Vec::new();

  for character in name.chars() {
    match words.last_mut() {
      Some(word) if !character.is_uppercase() => word.push(character),
      _ => words.push(character.to_lowercase().collect()),
    }
  }

  words
}

/// `motion_limit` as `motionLimit`.
fn format_camel_case(snake: &str) -> String {
  let mut camel: String = String::with_capacity(snake.len());
  let mut is_upper: bool = false;

  for character in snake.chars() {
    if character == '_' {
      is_upper = !camel.is_empty();
    } else if is_upper {
      camel.extend(character.to_uppercase());
      is_upper = false;
    } else {
      camel.push(character);
    }
  }

  camel
}

/// The type an `Option` field holds; none for any other type.
fn find_option_inner(ty: &Type) -> Option<&Type> {
  let Type::Path(TypePath { qself: None, path, .. }) = ty else {
    return None;
  };
  let segment: &syn::PathSegment = path.segments.last().filter(|segment| segment.ident == "Option")?;
  let syn::PathArguments::AngleBracketed(arguments) = &segment.arguments else {
    return None;
  };

  match arguments.args.first() {
    Some(syn::GenericArgument::Type(inner)) if arguments.args.len() == 1 => Some(inner),
    _ => None,
  }
}

/// Whether a field's type is a whole number, which a setting of it takes whole.
fn is_integer_type(ty: &Type) -> bool {
  let Type::Path(TypePath { qself: None, path, .. }) = ty else {
    return false;
  };

  path.segments.last().is_some_and(|segment| {
    matches!(
      segment.ident.to_string().as_str(),
      "u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64" | "isize"
    )
  })
}

#[cfg(test)]
mod tests {
  use syn::{DeriveInput, LitStr, parse_quote};

  use super::{apply_rename_rule, expand, format_camel_case};

  /// The message `input`'s expansion refuses it with.
  fn refuse(input: &DeriveInput) -> String {
    expand(input).expect_err("refused").to_string()
  }

  #[test]
  fn refuses_an_option_with_no_none_word_and_a_none_word_on_what_is_always_set() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(min = 0, max = 360)]
          limit: Option<u32>,
        }
      }),
      "an `Option` setting names what none means: `#[setting(none = \"..\")]`"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          backend: Option<Backend>,
        }
      }),
      "an `Option` setting names what none means: `#[setting(none = \"..\")]`",
      "an optional choice as well"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(min = 0, max = 1, none = "off")]
          share: f32,
        }
      }),
      "`none = ..` is for an `Option` setting"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(skip, tuning)]
          seed: u64,
        }
      }),
      "`skip` takes nothing beside it"
    );
  }

  #[test]
  fn refuses_bounds_on_a_supplied_choice() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(supplied = "gpus", min = 0, max = 1, none = "automatic")]
          gpu: Option<Gpu>,
        }
      }),
      "a supplied choice takes no bounds: its host lists its values"
    );
  }

  #[test]
  fn refuses_a_count_an_array_s_length_gives_or_a_list_has_no_most() {
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(list, min = 0, max = 1, most = 3)]
          grading: [f32; 3],
        }
      }),
      "an array holds its length: it takes no `least` or `most`"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(list, min = 1, max = 2000)]
          cascades: Vec<f32>,
        }
      }),
      "a list is given the `most = ..` it holds"
    );
    assert_eq!(
      refuse(&parse_quote! {
        struct Settings {
          #[setting(min = 0, max = 1, least = 1)]
          share: f32,
        }
      }),
      "`least` and `most` are a list's"
    );
  }

  #[test]
  fn names_a_field_as_serde_writes_it_in_camel_case() {
    assert_eq!(format_camel_case("motion_limit"), "motionLimit");
    assert_eq!(format_camel_case("ssa_glod_start"), "ssaGlodStart");
    assert_eq!(format_camel_case("is_enabled"), "isEnabled");
  }

  #[test]
  fn names_a_variant_under_its_enum_s_rename_rule() {
    let rule = |rule: &str| LitStr::new(rule, proc_macro2::Span::call_site());

    assert_eq!(
      apply_rename_rule(&rule("camelCase"), "RayReconstructed").unwrap(),
      "rayReconstructed"
    );
    assert_eq!(apply_rename_rule(&rule("lowercase"), "Dlss").unwrap(), "dlss");
    assert_eq!(
      apply_rename_rule(&rule("snake_case"), "Fsr2Quality").unwrap(),
      "fsr2_quality"
    );
    assert_eq!(
      apply_rename_rule(&rule("SCREAMING_SNAKE_CASE"), "Engine").unwrap(),
      "ENGINE"
    );
  }
}
