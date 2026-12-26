import { transformError, XrfApplicationError } from "@xrf/errors";
import { Nullable } from "@xrf/types";

import { IBulkCall } from "#/bulk/bulk-call";
import { BULK_ENDPOINT } from "#/bulk/bulk-endpoint";
import { IPC_METRICS, IpcCallMeasurement, weighIpcPayload } from "#/metrics/index";
import { TransportEndpoint } from "#/types/xrf-editor-core";

/**
 * Fetches a bulk route over the loopback transport and counts the call in `IPC_METRICS`.
 *
 * The bytes bypass the window's thread, which answers every Tauri IPC call. A failed route rejects with the backend's
 * error message, as an IPC command does.
 *
 * @param call - Route and its arguments.
 * @returns The response bytes.
 */
export async function fetchBulk(call: IBulkCall): Promise<ArrayBuffer> {
  const measurement: IpcCallMeasurement = IPC_METRICS.measure(toBulkCommandName(call.route));
  const sent: Nullable<number> = measurement.isWeighing ? weighIpcPayload(call.args) : null;

  let bytes: ArrayBuffer;

  try {
    const { origin, token }: TransportEndpoint = await BULK_ENDPOINT.get();
    const response: Response = await fetch(`${origin}/${call.route}`, {
      body: JSON.stringify(call.args),
      headers: { Authorization: `Bearer ${token}`, "Content-Type": "application/json" },
      method: "POST",
    }).catch((error: unknown) => {
      throw new XrfApplicationError(`The transport did not answer '${call.route}': ${transformError(error).message}`);
    });

    if (!response.ok) {
      throw new XrfApplicationError(await readBulkFailure(response));
    }

    bytes = await response.arrayBuffer();
  } catch (error: unknown) {
    measurement.recordFailure();

    throw error;
  }

  measurement.recordAnswer(bytes.byteLength, sent);

  return bytes;
}

/**
 * Returns the name the metrics count a route under, such as `levels|read_sector`.
 *
 * @param route - Route as `<plugin>/<route>`.
 */
function toBulkCommandName(route: string): string {
  return route.replace("/", "|");
}

/**
 * Reads the error message of a failed response.
 *
 * @param response - Response of a failed route.
 * @returns The JSON string the backend sent, or the status when the body is not one.
 */
async function readBulkFailure(response: Response): Promise<string> {
  const text: string = await response.text().catch(() => "");

  try {
    const message: unknown = JSON.parse(text);

    if (typeof message === "string") {
      return message;
    }
  } catch {
    // The body is not the backend's JSON string, so only the status is known.
  }

  return `The transport answered ${response.status} ${response.statusText}`.trim();
}
