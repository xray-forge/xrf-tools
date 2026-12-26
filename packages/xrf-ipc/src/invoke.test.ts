import { beforeEach, describe, expect, it } from "@jest/globals";
import { Optional } from "@xrf/types";

import { EConfigsCommand } from "#/commands/configs";
import { invoke } from "#/invoke";
import { IIpcCommandMetrics, IPC_METRICS, setIpcProfilingEnabled } from "#/metrics/index";
import { mockInvoke, mockIpcCommands } from "#/testing/index";

const COMMAND: string = EConfigsCommand.READ_DOCUMENT;

function mockRecorded(): Optional<IIpcCommandMetrics> {
  return IPC_METRICS.read().commands.find((it: IIpcCommandMetrics) => it.command === "configs|read_document");
}

describe("invoke", () => {
  beforeEach(() => {
    setIpcProfilingEnabled(false);
    IPC_METRICS.reset();
  });

  it("passes the command and arguments straight through and answers what the command answered", async () => {
    mockIpcCommands({ [COMMAND]: { text: "ok" } });

    await expect(invoke(COMMAND, { path: "system.ltx" })).resolves.toEqual({ text: "ok" });

    expect(mockInvoke).toHaveBeenCalledWith(COMMAND, { path: "system.ltx" });
  });

  it("counts a call without weighing what it carried", async () => {
    mockIpcCommands({ [COMMAND]: { text: "ok" } });

    await invoke(COMMAND, { path: "system.ltx" });

    expect(mockRecorded()?.calls).toBe(1);
    expect(mockRecorded()?.weighed).toBe(0);
    expect(mockRecorded()?.received).toBe(0);
  });

  it("weighs both directions once profiling is on", async () => {
    mockIpcCommands({ [COMMAND]: { text: "ok" } });
    setIpcProfilingEnabled(true);

    await invoke(COMMAND, { path: "system.ltx" });

    expect(mockRecorded()?.weighed).toBe(1);
    expect(mockRecorded()?.received).toBe(JSON.stringify({ text: "ok" }).length);
    expect(mockRecorded()?.sent).toBe(JSON.stringify({ path: "system.ltx" }).length);
  });

  it("counts a rejection as a failure and lets it through untouched", async () => {
    mockIpcCommands({
      [COMMAND]: () => {
        throw new Error("session is not open");
      },
    });

    await expect(invoke(COMMAND, {})).rejects.toThrow("session is not open");

    expect(mockRecorded()?.calls).toBe(0);
    expect(mockRecorded()?.failures).toBe(1);
  });
});
