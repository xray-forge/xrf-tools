use xrf_process::ProcessMemory;
use xrf_renderer_contract::RenderMemoryReport;

use crate::diagnostics::memory::{GpuMemoryUsage, MemoryUsage, WebviewProcess, WebviewProcessKind};

/// No process has this identifier, because Windows numbers processes in multiples of four.
const EXITED_PID: u32 = u32::MAX - 2;

#[cfg(windows)]
#[test]
fn leaves_out_webview_processes_that_have_exited_since_they_were_listed() {
  let pid: u32 = std::process::id();
  let usage: MemoryUsage = MemoryUsage::read(
    &[
      WebviewProcess {
        kind: WebviewProcessKind::Gpu,
        pid: EXITED_PID,
      },
      WebviewProcess {
        kind: WebviewProcessKind::Renderer,
        pid,
      },
    ],
    None,
  )
  .expect("This process should be readable");

  assert_eq!(usage.webview.len(), 1);
  assert_eq!(usage.webview[0].kind, WebviewProcessKind::Renderer);
  assert_eq!(usage.webview[0].pid, pid);
  assert!(usage.webview[0].memory.committed > 0);
}

#[cfg(windows)]
#[test]
fn names_every_kind_webview2_declares_and_folds_a_newer_one() {
  use webview2_com::Microsoft::Web::WebView2::Win32::{
    COREWEBVIEW2_PROCESS_KIND, COREWEBVIEW2_PROCESS_KIND_BROWSER, COREWEBVIEW2_PROCESS_KIND_GPU,
    COREWEBVIEW2_PROCESS_KIND_PPAPI_BROKER, COREWEBVIEW2_PROCESS_KIND_PPAPI_PLUGIN, COREWEBVIEW2_PROCESS_KIND_RENDERER,
    COREWEBVIEW2_PROCESS_KIND_SANDBOX_HELPER, COREWEBVIEW2_PROCESS_KIND_UTILITY,
  };

  let kinds: Vec<WebviewProcessKind> = [
    COREWEBVIEW2_PROCESS_KIND_BROWSER,
    COREWEBVIEW2_PROCESS_KIND_RENDERER,
    COREWEBVIEW2_PROCESS_KIND_GPU,
    COREWEBVIEW2_PROCESS_KIND_UTILITY,
    COREWEBVIEW2_PROCESS_KIND_SANDBOX_HELPER,
    COREWEBVIEW2_PROCESS_KIND_PPAPI_PLUGIN,
    COREWEBVIEW2_PROCESS_KIND_PPAPI_BROKER,
    COREWEBVIEW2_PROCESS_KIND(100),
  ]
  .into_iter()
  .map(WebviewProcessKind::from)
  .collect();

  assert_eq!(
    kinds,
    [
      WebviewProcessKind::Browser,
      WebviewProcessKind::Renderer,
      WebviewProcessKind::Gpu,
      WebviewProcessKind::Utility,
      WebviewProcessKind::SandboxHelper,
      WebviewProcessKind::PpapiPlugin,
      WebviewProcessKind::PpapiBroker,
      WebviewProcessKind::Other,
    ]
  );
}

#[cfg(not(windows))]
#[test]
fn reads_nothing_where_the_webview_is_not_webview2() {
  assert_eq!(
    MemoryUsage::read(
      &[WebviewProcess {
        kind: WebviewProcessKind::Renderer,
        pid: EXITED_PID,
      }],
      None
    ),
    None
  );
}

#[test]
fn serializes_the_reading_the_frontend_formats() {
  let usage: MemoryUsage = MemoryUsage {
    application: ProcessMemory {
      committed: 1,
      working_set: 2,
      private_working_set: None,
    },
    webview: vec![crate::diagnostics::memory::WebviewProcessMemory {
      kind: WebviewProcessKind::SandboxHelper,
      pid: 8,
      memory: ProcessMemory {
        committed: 5,
        working_set: 4,
        private_working_set: Some(3),
      },
    }],
    gpu: Some(GpuMemoryUsage {
      used: Some(7),
      budget: None,
      allocated: Some(6),
    }),
  };

  assert_eq!(
    serde_json::to_value(&usage).expect("A reading should serialize"),
    serde_json::json!({
      "application": { "committed": 1, "workingSet": 2, "privateWorkingSet": null },
      "webview": [{
        "kind": "sandboxHelper",
        "pid": 8,
        "memory": { "committed": 5, "workingSet": 4, "privateWorkingSet": 3 },
      }],
      "gpu": { "used": 7, "budget": null, "allocated": 6 },
    })
  );
}

#[test]
fn takes_the_driver_and_allocator_figures_of_the_renderer_report() {
  let report: RenderMemoryReport = RenderMemoryReport {
    total: Some(9),
    budget: Some(8),
    used: Some(7),
    allocated: Some(6),
    resources: Some(3),
    reserved: Some(5),
    peak_allocated: Some(4),
    sections: Vec::new(),
    texture_pool: None,
    geometry_pool: None,
  };

  assert_eq!(
    GpuMemoryUsage::from(&report),
    GpuMemoryUsage {
      used: Some(7),
      budget: Some(8),
      allocated: Some(6),
    }
  );
}
