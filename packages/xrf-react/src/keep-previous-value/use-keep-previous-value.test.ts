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

    // What a selection actually does: clears the value, then fills it a few milliseconds later. Without this the
    // view unmounts in between and loses whatever it was holding.
    rerender({ current: null, isStale: true });
    expect(result.current).toBe("first");

    rerender({ current: "second", isStale: false });
    expect(result.current).toBe("second");
  });

  it("forgets the previous value once the load settles on nothing", () => {
    const { result, rerender } = renderKeepPreviousValue({ current: "first", isStale: false });

    // An empty result is an answer, not a gap. Keeping the old value here would report it as the current selection.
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
