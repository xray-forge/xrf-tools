import { describe, expect, it } from "@jest/globals";
import { renderHook } from "@testing-library/react";
import { Nullable } from "@xrf/types";

import { useKeepPreviousValue } from "./use-keep-previous-value";

interface IRenderProps {
  current: Nullable<string>;
  isStale: boolean;
}

function renderKeepPreviousValue(initial: IRenderProps) {
  return renderHook(({ current, isStale }: IRenderProps) => useKeepPreviousValue(current, isStale), {
    initialProps: initial,
  });
}

describe("useKeepPreviousValue", () => {
  it("shows what it is given", () => {
    expect(renderKeepPreviousValue({ current: "first", isStale: false }).result.current).toBe("first");
  });

  it("holds the previous value while the next one loads", () => {
    const { result, rerender } = renderKeepPreviousValue({ current: "first", isStale: false });

    // A new selection clears the value first and fills it a few milliseconds later.
    rerender({ current: null, isStale: true });
    expect(result.current).toBe("first");

    rerender({ current: "second", isStale: false });
    expect(result.current).toBe("second");
  });

  it("forgets the previous value once the load settles on nothing", () => {
    const { result, rerender } = renderKeepPreviousValue({ current: "first", isStale: false });

    // An empty result is an answer, so the old value must go.
    rerender({ current: null, isStale: false });

    expect(result.current).toBeNull();
  });

  it("holds an empty value as a value, not as a gap", () => {
    const { result, rerender } = renderKeepPreviousValue({ current: "first", isStale: false });

    rerender({ current: "", isStale: true });

    expect(result.current).toBe("");
  });

  it("has nothing to hold before the first value arrives", () => {
    expect(renderKeepPreviousValue({ current: null, isStale: true }).result.current).toBeNull();
  });
});
