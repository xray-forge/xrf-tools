//! Current memory of the application, each of its webview processes and its GPU use.
//!
//! Process figures come from Windows, for the processes WebView2 lists. They are absent on other platforms. GPU figures
//! come from the renderer's thread.

mod gpu_memory_usage;
mod memory_usage;
mod process_memory;
mod webview_process;
mod webview_process_kind;
mod webview_process_memory;
mod webview_process_probe;

#[cfg(test)]
mod tests;

pub(crate) use gpu_memory_usage::GpuMemoryUsage;
pub(crate) use memory_usage::MemoryUsage;
pub(crate) use process_memory::ProcessMemory;
pub(crate) use webview_process::WebviewProcess;
pub(crate) use webview_process_kind::WebviewProcessKind;
pub(crate) use webview_process_memory::WebviewProcessMemory;
pub(crate) use webview_process_probe::WebviewProcessProbe;
