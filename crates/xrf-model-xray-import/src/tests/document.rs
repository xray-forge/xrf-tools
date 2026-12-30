use serde_json::Value;

/// Splits a `.glb` into its document and its buffer.
pub(crate) fn read(bytes: &[u8]) -> (Value, &[u8]) {
  let length: usize = u32::from_le_bytes(bytes[12..16].try_into().expect("a length")) as usize;

  (
    serde_json::from_slice(&bytes[20..20 + length]).expect("expect a document"),
    &bytes[28 + length..],
  )
}

/// Returns the bytes from the start of an accessor on.
pub(crate) fn read_from<'a>(document: &Value, buffer: &'a [u8], accessor: &Value) -> &'a [u8] {
  let accessor: &Value = &document["accessors"][index(accessor)];
  let view: &Value = &document["bufferViews"][index(&accessor["bufferView"])];
  let offset: usize = accessor["byteOffset"].as_u64().unwrap_or_default() as usize;

  &buffer[index(&view["byteOffset"]) + offset..]
}

/// Returns the components of an accessor, of floats or of shares of 16 bits.
pub(crate) fn read_floats(document: &Value, buffer: &[u8], accessor: &Value) -> Vec<f32> {
  let bytes: &[u8] = read_from(document, buffer, accessor);
  let accessor: &Value = &document["accessors"][index(accessor)];
  let count: usize = index(&accessor["count"])
    * match accessor["type"].as_str() {
      Some("SCALAR") => 1,
      Some("VEC2") => 2,
      Some("VEC3") => 3,
      Some("VEC4") => 4,
      _ => 16,
    };

  match (index(&accessor["componentType"]), &accessor["normalized"]) {
    (5126, _) => bytes.as_chunks::<4>().0[..count]
      .iter()
      .map(|it| f32::from_le_bytes(*it))
      .collect(),
    (5122, Value::Bool(true)) => bytes.as_chunks::<2>().0[..count]
      .iter()
      .map(|it| f32::from(i16::from_le_bytes(*it)) / 32767.0)
      .collect(),
    other => panic!("Expect floats, got {other:?}"),
  }
}

pub(crate) fn index(value: &Value) -> usize {
  value.as_u64().expect("expect an index") as usize
}

pub(crate) fn floats<const N: usize>(value: &Value) -> [f32; N] {
  serde_json::from_value::<Vec<f32>>(value.clone())
    .expect("expect numbers")
    .try_into()
    .expect("expect their count")
}
