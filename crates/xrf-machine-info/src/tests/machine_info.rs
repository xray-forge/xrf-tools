use crate::machine_info::MachineInfo;

#[test]
fn formats_the_facts_the_system_told() {
  let machine: MachineInfo = MachineInfo {
    os_name: Some(String::from("Windows")),
    os_version: Some(String::from("11")),
    kernel_version: Some(String::from("26200")),
    arch: String::from("x86_64"),
    cpu_count: 16,
    physical_core_count: Some(8),
    total_memory: 32 << 30,
  };

  assert_eq!(machine.format_system(), "Windows 11, kernel 26200");
  assert_eq!(machine.format_processors(), "x86_64, 16 logical, 8 physical");
  assert_eq!(machine.format_memory(), "32 GB");
}

#[test]
fn says_what_the_system_did_not_tell() {
  let machine: MachineInfo = MachineInfo {
    arch: String::from("aarch64"),
    cpu_count: 4,
    ..MachineInfo::default()
  };

  assert_eq!(machine.format_system(), "unknown, kernel unknown");
  assert_eq!(machine.format_processors(), "aarch64, 4 logical");
  assert_eq!(machine.format_memory(), "unknown");
}
