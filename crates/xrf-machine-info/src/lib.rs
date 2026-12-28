#![doc = include_str!("../README.md")]

mod machine_info;
#[cfg(test)]
mod tests;

pub use crate::machine_info::MachineInfo;
