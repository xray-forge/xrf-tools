import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { act, fireEvent, render, renderHook } from "@testing-library/react";
import { userEvent } from "@testing-library/user-event";
import { ReactElement } from "react";

import { COPIED_FOR, useCopiedText } from "./use-copied-text";

function Component({ onFailure }: { onFailure: (error: unknown) => void }): ReactElement {
  const { isCopied, copy } = useCopiedText(onFailure);

  return <button onClick={() => copy("text")}>{isCopied ? "Copied" : "Copy"}</button>;
}

describe("useCopiedText", () => {
  const writeText = jest.fn<(text: string) => Promise<void>>();

  beforeEach(() => {
    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { writeText } });
  });

  afterEach(() => {
    jest.useRealTimers();
    writeText.mockReset();
  });

  it("says a copy is done for a moment, then no longer", async () => {
    writeText.mockResolvedValue();
    jest.useFakeTimers();

    const { getByRole } = render(<Component onFailure={() => {}} />);

    await act(async () => fireEvent.click(getByRole("button")));

    expect(writeText).toHaveBeenCalledWith("text");
    expect(getByRole("button").textContent).toBe("Copied");

    act(() => jest.advanceTimersByTime(COPIED_FOR - 1));

    expect(getByRole("button").textContent).toBe("Copied");

    act(() => jest.advanceTimersByTime(1));

    expect(getByRole("button").textContent).toBe("Copy");
  });

  it("hands a text still to come over as the click is answered, and says it failed where none came", async () => {
    const write = jest.fn<(items: Array<{ items: Record<string, Promise<Blob>> }>) => Promise<void>>();
    const onFailure = jest.fn();

    Object.defineProperty(navigator, "clipboard", { configurable: true, value: { write } });
    Object.defineProperty(globalThis, "ClipboardItem", {
      configurable: true,
      value: class {
        public constructor(public readonly items: Record<string, Promise<Blob>>) {}
      },
    });
    write.mockImplementation(async ([{ items }]) => {
      await items["text/plain"];
    });

    const { result } = renderHook(() => useCopiedText(onFailure));

    await act(async () => result.current.copy(Promise.resolve("later")));

    expect(write).toHaveBeenCalledTimes(1);
    expect(result.current.isCopied).toBe(true);
    expect(onFailure).not.toHaveBeenCalled();

    await act(async () => result.current.copy(Promise.reject(new Error("none"))));

    expect(onFailure).toHaveBeenCalledWith(new Error("none"));
  });

  it("counts the moment from the latest copy", async () => {
    writeText.mockResolvedValue();
    jest.useFakeTimers();

    const { getByRole } = render(<Component onFailure={() => {}} />);

    await act(async () => fireEvent.click(getByRole("button")));

    act(() => jest.advanceTimersByTime(COPIED_FOR - 1));

    await act(async () => fireEvent.click(getByRole("button")));

    act(() => jest.advanceTimersByTime(COPIED_FOR - 1));

    expect(getByRole("button").textContent).toBe("Copied");

    act(() => jest.advanceTimersByTime(1));

    expect(getByRole("button").textContent).toBe("Copy");
  });

  it("tells its owner why a copy the clipboard refused failed, and says nothing was copied", async () => {
    const onFailure = jest.fn();

    writeText.mockRejectedValue(new Error("denied"));

    const { getByRole } = render(<Component onFailure={onFailure} />);

    await userEvent.click(getByRole("button"));

    expect(onFailure).toHaveBeenCalledWith(new Error("denied"));
    expect(getByRole("button").textContent).toBe("Copy");
  });
});
