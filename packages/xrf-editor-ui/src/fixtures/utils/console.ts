import { afterEach, beforeEach, jest } from "@jest/globals";
import { Nullable } from "@xrf/types";

import { noop } from "@/lib/callbacks/noop";

export type TConsoleChannel = "debug" | "error" | "info" | "log" | "warn";

/**
 * Silences a console method for every test of the enclosing block.
 */
export function muteConsole(channel: TConsoleChannel): void {
  let muted: Nullable<jest.SpiedFunction<Console[TConsoleChannel]>> = null;

  beforeEach(() => {
    muted = jest.spyOn(console, channel).mockImplementation(noop);
  });

  afterEach(() => {
    muted?.mockRestore();
    muted = null;
  });
}
