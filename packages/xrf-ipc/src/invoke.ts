import { InvokeArgs, InvokeOptions, invoke as invokeTauri } from "@tauri-apps/api/core";
import { Nullable } from "@xrf/types";

import { IPC_METRICS, IpcCallMeasurement, weighIpcPayload } from "#/metrics/index";

/**
 * Invokes a Tauri command and counts the call in `IPC_METRICS`.
 *
 * @param command - Fully qualified command name, such as `plugin:configs|read_document`.
 * @param rest - Command arguments, then Tauri's invoke options.
 * @returns The command's result.
 */
export function invoke<T>(command: string, ...rest: [args?: InvokeArgs, options?: InvokeOptions]): Promise<T> {
  const call: IpcCallMeasurement = IPC_METRICS.measure(command);
  const response: Promise<T> = invokeTauri<T>(command, ...rest);

  void response.then(
    (value: T): void => {
      const received: Nullable<number> = call.isWeighing ? weighIpcPayload(value) : null;
      const sent: Nullable<number> = call.isWeighing ? weighIpcPayload(rest[0]) : null;

      call.recordAnswer(received, sent);
    },
    (): void => call.recordFailure()
  );

  return response;
}
