import { invoke } from "@tauri-apps/api/core";
import { XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { IPC_METRICS, IpcCallMeasurement, weighIpcPayload } from "#/metrics/index";

/**
 * Invokes a command that returns raw bytes and counts the call in `IPC_METRICS`.
 *
 * Specta cannot type `tauri::ipc::Response`, so the generated wrappers of a domain's `@raw` commands call this
 * function. No domain declares one now: large bytes use bulk routes (`fetchBulk`), which bypass the window's thread.
 *
 * Tauri's custom protocol delivers the body as an `ArrayBuffer`. Without that protocol Tauri silently falls back to
 * `postMessage`, which can deliver another type, so the type is checked.
 *
 * @param command - Fully qualified command name, such as `plugin:<plugin>|<command>`.
 * @param args - Command arguments.
 * @returns The response bytes.
 * @throws {XrfApplicationError} When the response is not bytes.
 */
export async function invokeRaw(command: string, args: Record<string, unknown>): Promise<ArrayBuffer> {
  const call: IpcCallMeasurement = IPC_METRICS.measure(command);
  const sent: Nullable<number> = call.isWeighing ? weighIpcPayload(args) : null;

  let response: unknown;

  try {
    response = await invoke<unknown>(command, args);
  } catch (error: unknown) {
    call.recordFailure();

    throw error;
  }

  if (response instanceof ArrayBuffer) {
    call.recordAnswer(response.byteLength, sent);

    return response;
  }

  // The fallback can deliver a view, so only the region it covers is copied.
  if (response instanceof Uint8Array) {
    call.recordAnswer(response.byteLength, sent);

    return response.buffer.slice(response.byteOffset, response.byteOffset + response.byteLength) as ArrayBuffer;
  }

  // The command resolved without bytes, so the call counts as failed.
  call.recordFailure();

  throw new XrfApplicationError(
    `Expected raw bytes from '${command}', got ${typeof response}. ` +
      "The tauri custom protocol is likely unavailable, so the raw response could not be transferred."
  );
}
