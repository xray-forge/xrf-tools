import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { Optional } from "@xrf/types";

import { EConfigsCommand } from "#/commands/configs";
import { IIpcCommandMetrics, IIpcMetricsSnapshot, IPC_METRICS, setIpcProfilingEnabled } from "#/metrics/index";

function getEntryOf(command: string): IIpcCommandMetrics {
  const found: Optional<IIpcCommandMetrics> = IPC_METRICS.read().commands.find(
    (it: IIpcCommandMetrics) => it.command === command
  );

  if (!found) {
    throw new Error(`No entry for '${command}'.`);
  }

  return found;
}

describe("ipc metrics", () => {
  beforeEach(() => {
    setIpcProfilingEnabled(false);
    IPC_METRICS.reset();
  });

  afterEach(() => {
    jest.restoreAllMocks();
  });

  it("counts a call under the command name without its plugin prefix", () => {
    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordAnswer(null, null);

    expect(getEntryOf("configs|read_document").calls).toBe(1);
  });

  it("keeps failures out of the success pool, so an instant refusal cannot flatter an average", () => {
    const clock = jest.spyOn(performance, "now");

    // Each call reads the clock as it starts and as it settles.
    clock.mockReturnValueOnce(100).mockReturnValueOnce(140);
    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordAnswer(null, null);
    clock.mockReturnValueOnce(200).mockReturnValueOnce(201);
    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordFailure();
    clock.mockReturnValueOnce(300).mockReturnValueOnce(302);
    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordFailure();

    const entry: IIpcCommandMetrics = getEntryOf("configs|read_document");

    expect(entry.calls).toBe(1);
    expect(entry.failures).toBe(2);
    expect(entry.duration).toBe(40);
    expect(entry.failureDuration).toBe(3);
    expect(IPC_METRICS.read().calls).toBe(1);
    expect(IPC_METRICS.read().failures).toBe(2);
  });

  it("records a measured response as weighed and an unmeasured one as neither", () => {
    IPC_METRICS.measure("plugin:assets|read_asset").recordAnswer(2048, null);
    IPC_METRICS.measure("plugin:assets|read_asset").recordAnswer(null, null);

    const entry: IIpcCommandMetrics = getEntryOf("assets|read_asset");

    expect(entry.calls).toBe(2);
    expect(entry.received).toBe(2048);
    expect(entry.weighed).toBe(1);
  });

  it("decides weighing when the call starts, so a switch flipped mid-flight cannot split one call", () => {
    const before = IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT);

    setIpcProfilingEnabled(true);

    const after = IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT);

    expect(before.isWeighing).toBe(false);
    expect(after.isWeighing).toBe(true);

    before.recordAnswer(null, null);
    after.recordAnswer(8, 4);
  });

  it("keeps what was counted before profiling was switched on", () => {
    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordAnswer(null, null);

    setIpcProfilingEnabled(true);

    IPC_METRICS.measure(EConfigsCommand.READ_DOCUMENT).recordAnswer(64, 32);

    const entry: IIpcCommandMetrics = getEntryOf("configs|read_document");

    expect(entry.calls).toBe(2);
    expect(entry.weighed).toBe(1);
    expect(entry.received).toBe(64);
    expect(entry.sent).toBe(32);
  });

  it("reports the most calls ever in flight at once, which is what lets time exceed elapsed time", () => {
    const first = IPC_METRICS.measure("plugin:assets|read_asset");
    const second = IPC_METRICS.measure("plugin:assets|read_asset");
    const third = IPC_METRICS.measure("plugin:assets|read_asset");

    first.recordAnswer(1, null);
    second.recordAnswer(1, null);
    third.recordAnswer(1, null);

    const snapshot: IIpcMetricsSnapshot = IPC_METRICS.read();

    expect(snapshot.peakInFlight).toBe(3);
    expect(snapshot.inFlight).toBe(0);
  });

  it("hands out copies, so a render cannot see a counter move underneath it", () => {
    IPC_METRICS.measure("plugin:assets|read_asset").recordAnswer(10, null);

    const entry: IIpcCommandMetrics = getEntryOf("assets|read_asset");

    IPC_METRICS.measure("plugin:assets|read_asset").recordAnswer(10, null);

    expect(entry.calls).toBe(1);
    expect(getEntryOf("assets|read_asset").calls).toBe(2);
  });

  it("forgets everything on reset and restarts its clock", () => {
    IPC_METRICS.measure("plugin:assets|read_asset").recordAnswer(10, null);

    IPC_METRICS.reset();

    const snapshot: IIpcMetricsSnapshot = IPC_METRICS.read();

    expect(snapshot.commands).toEqual([]);
    expect(snapshot.calls).toBe(0);
    expect(snapshot.received).toBe(0);
  });
});
