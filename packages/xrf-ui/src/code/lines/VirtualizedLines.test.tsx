import { afterEach, beforeEach, describe, expect, it, jest } from "@jest/globals";
import { userEvent } from "@testing-library/user-event";
import { ESyntaxToken } from "@xrf/syntax";
import { Nullable } from "@xrf/types";

import { renderWithTheme } from "#/testing/render";
import { setVirtualizationEnabled } from "#/testing/virtualization";
import { CODE } from "#/theme";

import { ECodeLineMark, ICodeLine, ICodeLineRange, ICodeLineSource, toCodeLineSource } from "./code-line";
import { VirtualizedLines } from "./VirtualizedLines";

const VIEWPORT_HEIGHT: number = 400;

function line(number: number, text: string, mark?: ECodeLineMark): ICodeLine {
  return { mark, number, spans: [{ token: ESyntaxToken.PLAIN, text }] };
}

/**
 * Two sources with the same `layout` are one document.
 */
function sourceOf(text: string, layout: object): ICodeLineSource {
  return {
    count: 300,
    getLine: (index: number): ICodeLine => line(index + 1, text),
    indexOfLine: (number: number): number => number - 1,
    layout,
    widestNumber: 300,
  };
}

/**
 * jsdom reports a `clientHeight` of zero and drops writes to `scrollTop`, so both become own properties.
 */
function asScrollable(list: HTMLElement): HTMLElement {
  Object.defineProperty(list, "clientHeight", { configurable: true, value: VIEWPORT_HEIGHT });
  Object.defineProperty(list, "scrollTop", { configurable: true, value: 0, writable: true });

  return list;
}

describe("VirtualizedLines", () => {
  it("exposes itself as a list of selectable lines", () => {
    const { getAllByRole, getByRole } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource([line(1, "a"), line(2, "b")])} />
    );

    expect(getByRole("listbox", { name: "Source" })).toBeInTheDocument();
    expect(getAllByRole("option")).toHaveLength(2);
  });

  it("numbers the gutter from what a line says rather than from where it sits", () => {
    const { getAllByTestId } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource([line(40, "a"), line(41, "b"), line(99, "c")])} />
    );

    const gutters: Array<HTMLElement> = getAllByTestId("virtualized-lines-gutter");

    expect(gutters.map((it: HTMLElement) => it.textContent)).toEqual(["40", "41", "99"]);
  });

  it("draws a mark beside the number of the line that carries it", () => {
    const { getAllByTestId, getByTitle } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([
          line(1, "a"),
          line(2, "b", ECodeLineMark.ERROR),
          line(3, "c", ECodeLineMark.WARNING),
        ])}
      />
    );

    expect(getAllByTestId("virtualized-lines-gutter")[1]).toContainElement(getByTitle("Error"));
    expect(getAllByTestId("virtualized-lines-gutter")[2]).toContainElement(getByTitle("Warning"));
    expect(getAllByTestId("virtualized-lines-gutter")[0].querySelector("svg")).toBeNull();
  });

  it("renders the spans a line was built with, and colours only what is not plain", () => {
    const { getAllByRole } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([
          {
            number: 1,
            spans: [
              { token: ESyntaxToken.KEY, text: "cost" },
              { token: ESyntaxToken.PLAIN, text: " = " },
              { token: ESyntaxToken.NUMBER, text: "1000" },
            ],
          },
        ])}
      />
    );

    const row: HTMLElement = getAllByRole("option")[0];

    expect(row).toHaveTextContent("1cost = 1000");
    expect(row.querySelectorAll("[data-syntax-token]")).toHaveLength(2);
  });

  it("reports the line a click chose, by the line itself and not its position", async () => {
    const onSelectLine = jest.fn();
    const { getByText } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([line(40, "a"), line(41, "b")])}
        onSelectLine={onSelectLine}
      />
    );

    await userEvent.click(getByText("b"));

    expect(onSelectLine).toHaveBeenCalledWith(expect.objectContaining({ number: 41 }));
  });

  it("draws the selection on the line naming that number, wherever it sits", () => {
    const { getAllByRole, getByRole } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([line(40, "a"), line(41, "b")])}
        selectedLine={41}
      />
    );

    const rows: Array<HTMLElement> = getAllByRole("option");

    expect(rows.map((it: HTMLElement) => it.getAttribute("aria-selected"))).toEqual(["false", "true"]);
    expect(getByRole("listbox")).toHaveAttribute("aria-activedescendant", rows[1].id);
  });

  it("moves the selection with the arrow keys without moving focus off the list", async () => {
    const onSelectLine = jest.fn();
    const { getByRole } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([line(40, "a"), line(41, "b")])}
        onSelectLine={onSelectLine}
      />
    );
    const list: HTMLElement = getByRole("listbox");

    list.focus();
    await userEvent.keyboard("{ArrowDown}{End}");

    expect(list).toHaveFocus();
    expect(onSelectLine).toHaveBeenLastCalledWith(expect.objectContaining({ number: 41 }));
  });

  it("puts a line it was addressed to at the top of the viewport", () => {
    // A section is read down from its header, so scrolling only until the header shows is not enough.
    const lines: Array<ICodeLine> = Array.from({ length: 300 }, (_, index: number) => line(index + 1, "a"));
    const { getByRole, rerender } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} />
    );
    const list: HTMLElement = asScrollable(getByRole("listbox"));

    rerender(
      <>
        <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} scrollToLine={200} />
      </>
    );

    expect(list.scrollTop).toBe(199 * CODE.lineHeight);
  });

  it("opens a different document at its beginning, and leaves a filled-in one where it was", () => {
    // Sources that share a layout are one document with more content loaded, which must keep the scroll position.
    const layout: object = {};
    const { getByRole, rerender } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={sourceOf("a", layout)} />
    );
    const list: HTMLElement = asScrollable(getByRole("listbox"));

    list.scrollTop = 500;

    rerender(
      <>
        <VirtualizedLines ariaLabel={"Source"} source={sourceOf("a with its bodies", layout)} />
      </>
    );

    expect(list.scrollTop).toBe(500);

    rerender(
      <>
        <VirtualizedLines ariaLabel={"Source"} source={sourceOf("b", {})} />
      </>
    );

    expect(list.scrollTop).toBe(0);
  });

  it("moves the listing as little as it can for a step of the selection", () => {
    const lines: Array<ICodeLine> = Array.from({ length: 300 }, (_, index: number) => line(index + 1, "a"));
    const { getByRole, rerender } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} />
    );
    const list: HTMLElement = asScrollable(getByRole("listbox"));

    rerender(
      <>
        <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} selectedLine={300} />
      </>
    );

    expect(list.scrollTop).toBe(300 * CODE.lineHeight - VIEWPORT_HEIGHT);
  });

  it("reports the stretch on screen by the numbers its lines show, not by their positions", () => {
    const onVisibleRangeChange = jest.fn();

    renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([line(40, "a"), line(41, "b"), line(99, "c")])}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    );

    expect(onVisibleRangeChange).toHaveBeenCalledTimes(1);
    expect(onVisibleRangeChange).toHaveBeenCalledWith({ firstLine: 40, lastLine: 99 });
  });

  it("stays quiet while the stretch on screen does not change", () => {
    const onVisibleRangeChange = jest.fn();
    const lines: Array<ICodeLine> = [line(1, "a"), line(2, "b")];
    const { rerender } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource(lines)}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    );

    // Wrapped as `renderWithTheme` wraps the first render: another tree shape would remount the listing and reset its
    // report.
    rerender(
      <>
        <VirtualizedLines
          ariaLabel={"Source"}
          source={toCodeLineSource(lines)}
          selectedLine={2}
          // A new function on every render, as an inline handler gives.
          onVisibleRangeChange={(range: ICodeLineRange) => onVisibleRangeChange(range)}
        />
      </>
    );

    expect(onVisibleRangeChange).toHaveBeenCalledTimes(1);
  });

  it("reports again once the document under it is numbered differently", () => {
    const onVisibleRangeChange = jest.fn();
    const { rerender } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource([line(1, "a"), line(2, "b")])}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    );

    rerender(
      <>
        <VirtualizedLines
          ariaLabel={"Source"}
          source={toCodeLineSource([line(400, "a"), line(401, "b")])}
          onVisibleRangeChange={onVisibleRangeChange}
        />
      </>
    );

    expect(onVisibleRangeChange).toHaveBeenCalledTimes(2);
    expect(onVisibleRangeChange).toHaveBeenLastCalledWith({ firstLine: 400, lastLine: 401 });
  });

  it("measures its scroll height from the line count instead of laying the lines out", () => {
    const lines: Array<ICodeLine> = Array.from({ length: 4000 }, (_, index: number) => line(index + 1, "a"));
    const { getByRole } = renderWithTheme(<VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} />);
    const sizer: Nullable<HTMLElement> = getByRole("listbox").querySelector("div[role='presentation']");

    expect(sizer).toHaveStyle({ height: `${4000 * CODE.lineHeight}px` });
  });
});

// Without these cases a rewrite into one `<pre>` would pass the suite.
describe("VirtualizedLines with windowing on", () => {
  beforeEach(() => {
    setVirtualizationEnabled(true);

    // jsdom lays nothing out, so without a size the window would be empty.
    jest.spyOn(HTMLElement.prototype, "getBoundingClientRect").mockReturnValue({
      bottom: VIEWPORT_HEIGHT,
      height: VIEWPORT_HEIGHT,
      left: 0,
      right: 800,
      top: 0,
      width: 800,
    } as DOMRect);
  });

  afterEach(() => {
    setVirtualizationEnabled(false);
    jest.restoreAllMocks();
  });

  it("renders a window of lines rather than the document behind it", () => {
    const lines: Array<ICodeLine> = Array.from({ length: 300000 }, (_, index: number) => line(index + 1, "a"));
    const { getAllByRole, getAllByTestId } = renderWithTheme(
      <VirtualizedLines ariaLabel={"Source"} source={toCodeLineSource(lines)} />
    );
    const rows: Array<HTMLElement> = getAllByRole("option");

    // The window is the viewport plus the virtualizer's scroll buffer, so only its bound is asserted.
    expect(rows.length).toBeGreaterThan(0);
    expect(rows.length).toBeLessThan((3 * VIEWPORT_HEIGHT) / CODE.lineHeight);
    expect(getAllByTestId("virtualized-lines-gutter")[0]).toHaveTextContent("1");
  });

  it("reports the window it rendered rather than the document behind it", () => {
    const onVisibleRangeChange = jest.fn();
    const lines: Array<ICodeLine> = Array.from({ length: 300000 }, (_, index: number) => line(index + 1, "a"));

    renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource(lines)}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    );

    const range: { firstLine: number; lastLine: number } = onVisibleRangeChange.mock.calls[0][0] as ICodeLineRange;

    expect(range.firstLine).toBe(1);
    expect(range.lastLine).toBeLessThan(lines.length);
  });

  it("reports again when the document changed under a window numbered the same", () => {
    // Every resolved document is numbered from one, so equal line numbers can belong to another document.
    const onVisibleRangeChange = jest.fn();
    const first: Array<ICodeLine> = Array.from({ length: 300000 }, (_, index: number) => line(index + 1, "a"));
    const second: Array<ICodeLine> = Array.from({ length: 300000 }, (_, index: number) => line(index + 1, "b"));
    const { rerender } = renderWithTheme(
      <VirtualizedLines
        ariaLabel={"Source"}
        source={toCodeLineSource(first)}
        onVisibleRangeChange={onVisibleRangeChange}
      />
    );

    rerender(
      <>
        <VirtualizedLines
          ariaLabel={"Source"}
          source={toCodeLineSource(second)}
          onVisibleRangeChange={onVisibleRangeChange}
        />
      </>
    );

    expect(onVisibleRangeChange).toHaveBeenCalledTimes(2);
  });

  it("asks its source only for the lines it draws", () => {
    const asked: Set<number> = new Set();
    const source: ICodeLineSource = {
      count: 300000,
      getLine: (index: number): ICodeLine => {
        asked.add(index);

        return line(index + 1, "a");
      },
      indexOfLine: (number: number): number => number - 1,
      layout: {},
      widestNumber: 300000,
    };

    renderWithTheme(<VirtualizedLines ariaLabel={"Source"} source={source} />);

    expect(asked.size).toBeGreaterThan(0);
    expect(asked.size).toBeLessThan((3 * VIEWPORT_HEIGHT) / CODE.lineHeight);
  });
});
