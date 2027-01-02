# xrf-ltx-schema

Reads schemas of LTX sections and definitions from `*.schema.ltx` files, checks that the schemas agree with each other,
and checks a text against the type a schema gives it.

It does not access the disk and knows no kind of definition. The caller passes files as text, or fills an `LtxSchemaSet`
itself and checks it with `LtxSchemaRules`, as a set from files is. [xrf-definition](../xrf-definition/README.md) walks
a definition's fields with it.

```rust
use xrf_ltx_schema::{LtxSchemaMatch, LtxSchemaReader};

let mut reader = LtxSchemaReader::default();

reader.add_text(
  "weapon.schema.ltx",
  "[$weapon]\n@kind = weapon\nmagazine_size = { type = u16, minimum = 1 }\n",
);

let reading = reader.read();
let weapon = reading.schemas.find_kind("weapon").expect("a schema");
let size = &weapon.fields["magazine_size"].value;

assert!(reading.issues.is_empty());
assert_eq!(reading.schemas.check_text(size, "30"), Ok(LtxSchemaMatch::Checked));
assert_eq!(
  reading.schemas.check_text(size, "0"),
  Err(String::from("is 0, and takes a number from 1"))
);
```

## Files

A schema is a section whose name starts with `$`. Each line declares one field, once.

```ltx
[$weapon]
@kind = weapon
@description = "Something held in the hands that fires."
magazine_size = { type = u16, minimum = 1 }
magazine_size.description = "Rounds in a full magazine."
fire = $weapon.fire
scope = { reference = $scope, optional = true }

[$weapon.fire]
rate = { type = f32, exclusive_minimum = 0, unit = "rounds a minute" }
modes = { items = { enum = [single, automatic] }, min_items = 1 }
sound = ?string

[$scope]
@kind = scope
magnification = { type = f32, default = 4 }

[$rule]
@kind = rule
action = { enum = [add_fact, wait] }
action.mapping.add_fact = $rule.add_fact

[$rule.add_fact]
fact = string
```

- A field's value is the name of a type, the name of a schema with its `$`, or a record in braces for what a name cannot
  say.
- `?` before a name lets the field be left out, and `[]` after it makes a list: `?f32[]`. A record says the same as
  `optional = true` and `items`.
- A field is required unless it is optional or has a default. A part, such as `fire`, is needed only when a field inside
  it is. A list of parts or a map that is required needs one item at least.
- A schema is closed: a field that it does not declare is an issue. `* = f32` describes every other field, and `* = any`
  allows whatever they are.
- A field name in quotes is a regular expression over the whole name: `"bone_\d+" = f32`. An exact name wins over it,
  and it wins over `*`. Of two that match, the later wins, so a child's wins over its parents'. It takes no `mapping`.
  The name of one field that has a dot takes quotes too, with the dot escaped.
- `[$child]:$first,$second` inherits the fields of its parents. A later parent's line replaces an earlier one's, and the
  child's own replaces both. `*` and the lines that start with `@` are not inherited.
- A default has the shape of its value: a list or a position takes square brackets, `default = [0, 1, 0]`.
- A text takes quotes when it contains `;`, `//`, a comma or a bracket. A description may have quotes inside its own.
  LTX keeps `;` only up to the second quote of a line, so a description cannot contain one after a quote of its own, nor
  below a field whose name is in quotes.
- All files are read together: a schema may name another of any file, and no file includes another.

## Keywords

About a schema:

| Keyword        | Meaning                                                                              |
| -------------- | ------------------------------------------------------------------------------------ |
| `@kind`        | Kind of definition the schema governs.                                               |
| `@built_in`    | Names of the kind that exist without a definition, so none may declare them.         |
| `@call`        | Field whose word names a call that stands for the part: `word(value, name = value)`. |
| `@description` | Description of the schema.                                                           |
| `@value`       | Type of the one value the schema describes, in place of fields.                      |

On a line below the field `x`:

| Keyword               | Meaning                                                                   |
| --------------------- | ------------------------------------------------------------------------- |
| `x.description`       | Description of the field.                                                 |
| `x.enum_descriptions` | Description of one word of the field: `x.enum_descriptions.word`.         |
| `x.mapping`           | Schema whose fields join when the field holds the word: `x.mapping.word`. |

In a record. It has exactly one of `type`, `enum`, `any_of`, `items`, `tuple`, `values` and `reference`:

| Keyword             | Meaning                                                    |
| ------------------- | ---------------------------------------------------------- |
| `type`              | Name of a type or of a schema.                             |
| `optional`          | `true` when the field may be left out.                     |
| `default`           | Value of the field when it is left out.                    |
| `minimum`           | Least number, itself allowed.                              |
| `maximum`           | Greatest number, itself allowed.                           |
| `exclusive_minimum` | Number that the value is above.                            |
| `exclusive_maximum` | Number that the value is below.                            |
| `unit`              | Unit of the number, for people.                            |
| `enum`              | Words, one of which is the value.                          |
| `any_of`            | Types, any of which the value may have.                    |
| `items`             | Type of each item of a list.                               |
| `min_items`         | Least length of the list.                                  |
| `max_items`         | Greatest length of the list.                               |
| `tuple`             | Types of the values, in order, no more and no fewer.       |
| `keys`              | Type of the names in a map, beside `values`.               |
| `values`            | Type of the values in a map, each under a name of its own. |
| `reference`         | Schema that governs what the value names.                  |

A tuple's last values may be optional, each a name with its mark: `{ tuple = [string, ?f32] }`.

The parameters of a call are the fields that its word joins by `mapping`, in the order declared.

## Types

| Type                | Value                                                   |
| ------------------- | ------------------------------------------------------- |
| `f32`               | Number, with or without a fraction.                     |
| `u8`                | Whole number from 0 to 255.                             |
| `u16`               | Whole number from 0 to 65535.                           |
| `u32`               | Whole number from 0 to 4294967295.                      |
| `i8`                | Whole number from -128 to 127.                          |
| `i16`               | Whole number from -32768 to 32767.                      |
| `i32`               | Whole number from -2147483648 to 2147483647.            |
| `bool`              | `true` or `false`.                                      |
| `string`            | Text that is not empty.                                 |
| `vector`            | Three numbers split by commas, such as a position.      |
| `rgb`               | Three numbers split by commas, a color.                 |
| `rgba`              | Four numbers split by commas, a color and its opacity.  |
| `section`           | Name of a section.                                      |
| `condlist`          | X-Ray condition list.                                   |
| `any`               | Any value, unchecked.                                   |
| `condition`         | Condition of the game, which the game alone checks.     |
| `object_expression` | Text that names an object, which the game alone checks. |

## Issues

`LtxSchemaReader::read` returns every issue with its file and line, and never stops at the first. A line that does not
read takes any value, so a mistake in a schema is not reported again for each value it describes. A part whose schema is
lost with a parent is the exception: the header of such a part reads as a definition of its own. A file that does not
parse is left out whole. `LtxSchemaSet::is_complete` is false when a file, a header or a line that starts with `@` does
not read: a schema or a kind that seems missing may be there.

`join_fields` returns the fields that a written part may have, with those that its words join by `mapping`. Of two
schemas that declare one name, the part's own wins, then the one joined first. A name wins over a pattern, and a pattern
over `*`, whichever schema they stand in. Of several `*`, one of the type `any` wins.

`check_text` does not look names up. It returns `LtxSchemaMatch::Reference` or `Section` for the caller to look up, and
`Unchecked` for a text that only the game can check.

## Writing

`LtxSchemaWriter::write` returns the text of a file with the schemas of a set, which reads back as the same set. The
exception is a text with a `;` after another quoted text of its line, where LTX starts a comment. Read the text back in
a test to find one.

## Checks

Run `cargo test --locked -p xrf-ltx-schema -p xrf-definition`. A test compares the tables above with the code's own
descriptions.
