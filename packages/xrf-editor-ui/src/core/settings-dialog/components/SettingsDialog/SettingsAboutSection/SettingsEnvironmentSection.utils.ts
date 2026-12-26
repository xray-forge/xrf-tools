import { formatBytes } from "@xrf/format";
import { HostInfo } from "@xrf/ipc/types/xrf-editor-system";

import { IAboutRow, statedRows } from "./about-row";

/**
 * Describes the machine and the runtime.
 *
 * @param host - Host details the backend reported.
 * @returns Rows for the known facts, in display order.
 */
export function describeHost(host: HostInfo): Array<IAboutRow> {
  return statedRows([
    ["Tauri", host.tauriVersion],
    ["Webview", host.webviewVersion],
    ["Platform", [host.osName, host.osVersion].filter(Boolean).join(" ") || null],
    ["Kernel", host.kernelVersion],
    ["Architecture", host.arch],
    ["Processors", describeProcessors(host)],
    ["Memory", formatBytes(host.totalMemory)],
    ["Process", String(host.pid)],
  ]);
}

/**
 * Formats the logical processor count, with the physical core count when the platform reports it.
 */
function describeProcessors(host: HostInfo): string {
  const logical: string = `${host.cpuCount} logical`;

  return host.physicalCoreCount ? `${logical}, ${host.physicalCoreCount} physical` : logical;
}
