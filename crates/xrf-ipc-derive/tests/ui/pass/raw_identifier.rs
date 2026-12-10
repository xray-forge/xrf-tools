// A constant named as a keyword is exported without the `r#` that lets Rust spell it.
#[xrf_ipc::constant]
fn r#match() -> u32 {
  7
}

fn main() {
  let exported = xrf_ipc::IpcConstant::list().next().expect("registered");

  assert_eq!(exported.name, "MATCH");
  assert_eq!(
    (exported.value)().expect("serialized"),
    xrf_ipc::serde_json::json!(r#match())
  );
}
