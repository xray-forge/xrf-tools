import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { KeyboardEvent, ReactElement, useCallback, useEffect, useId, useMemo, useRef } from "react";

import { BaseComponentProps } from "#/element-types";
import { useForkRef } from "#/react/fork-ref";
import { cn, CODE, MONOSPACE_CHARACTER_WIDTH } from "#/theme";
import { LayoutList, RenderContext, useVirtualizer, Virtualization } from "#/virtualizer";

import { ICodeLine, ICodeLineRange, ICodeLineSource } from "./code-line";
import { VirtualizedLinesRow } from "./VirtualizedLinesRow";

/**
 * Position of a revealed line in the viewport.
 *
 * `NEAREST` scrolls as little as possible, for a step of the selection. `START` puts the line at the top, so a section
 * is shown with its body.
 */
enum ECodeLineReveal {
  NEAREST,
  START,
}

/**
 * Last window passed to `onVisibleRangeChange`, with the identity of its document.
 */
interface IReportedWindow {
  layout: object;
  range: ICodeLineRange;
}

/**
 * Model shared by every virtualizer row.
 *
 * The virtualizer needs an entry per row but `renderRow` uses only its `id`, since the line itself comes from the
 * source.
 */
const ROW_MODEL: Readonly<Record<string, never>> = Object.freeze({});

export interface IVirtualizedLinesProps extends BaseComponentProps {
  /**
   * Document to draw; pass a new source to redraw after its content changed.
   */
  source: ICodeLineSource;
  ariaLabel: string;
  /** Displayed number of the selected line. */
  selectedLine?: Nullable<number>;
  /** Displayed number of a line to scroll to the top without selecting it. */
  scrollToLine?: Nullable<number>;
  /** Called when a click or a key chooses a line. */
  onSelectLine?: (line: ICodeLine) => void;
  /**
   * Called with the rendered lines, scroll buffer included, by their displayed numbers.
   *
   * Called only when that range or the document changes, not on every scroll frame.
   */
  onVisibleRangeChange?: (range: ICodeLineRange) => void;
}

/**
 * List of source lines with a gutter, rendering only the window on screen.
 *
 * Lines are addressed by the number they display, not by their position.
 */
export function VirtualizedLines({
  "data-testid": dataTestId = "virtualized-lines",
  id,
  className,
  source,
  ariaLabel,
  selectedLine = null,
  scrollToLine = null,
  onSelectLine,
  onVisibleRangeChange,
}: IVirtualizedLinesProps): ReactElement {
  const listId: string = useId();

  const scrollerRef = useRef<HTMLElement | null>(null);
  const reportedWindowRef = useRef<Nullable<IReportedWindow>>(null);
  const listLayoutRef = useRef<Nullable<LayoutList>>(null);

  if (!listLayoutRef.current) {
    // Layout strategy of the virtualizer, unrelated to `source.layout`. `LayoutList.use` reads the refs in
    // `layoutParams`, so nothing writes to these; the scroller node is captured below.
    listLayoutRef.current = new LayoutList({ container: { current: null }, scroller: { current: null } });
  }

  const count: number = source.count;

  // Rows are identified by position, because two lines of a resolved document may show the same number. The entries
  // depend on the line count alone, so arriving content does not rebuild them.
  const virtualizerRows = useMemo(
    () => Array.from({ length: count }, (_, index: number) => ({ id: index, model: ROW_MODEL })),
    [count]
  );

  const range = useMemo(() => ({ firstRowIndex: 0, lastRowIndex: count }), [count]);

  const rowIdOf = useCallback((index: number) => `${listId}-line-${index}`, [listId]);

  /**
   * Width of the gutter column in pixels, from the widest number the source reports.
   */
  const gutterWidth: number = useMemo(() => {
    const digits: number = Math.max(CODE.minimumGutterDigits, String(source.widestNumber).length);

    return Math.ceil(digits * MONOSPACE_CHARACTER_WIDTH) + CODE.markIconSize + CODE.gutterGap + CODE.gutterPaddingX * 2;
  }, [source]);

  // A selection missing from this document draws nothing, and the first arrow key selects the first line.
  const selectedIndex: number = selectedLine === null ? -1 : source.indexOfLine(selectedLine);

  const select = useCallback((line: ICodeLine) => onSelectLine?.(line), [onSelectLine]);

  const virtualizer = useVirtualizer({
    layout: listLayoutRef.current,
    dimensions: { rowHeight: CODE.lineHeight },
    virtualization: {},
    rows: virtualizerRows,
    range,
    rowCount: count,
    renderRow: (params) => {
      // The entry's id is its position in the document, while `rowIndex` counts from the virtualizer's page.
      const index: number = params.id as number;

      return (
        <VirtualizedLinesRow
          key={index}
          line={source.getLine(index)}
          rowId={rowIdOf(index)}
          isSelected={index === selectedIndex}
          gutterWidth={gutterWidth}
          onSelect={select}
        />
      );
    },
  });

  /**
   * Range of rows the virtualizer renders.
   */
  const renderContext: RenderContext = virtualizer.store.use(Virtualization.selectors.renderContext);

  const containerProps = virtualizer.store.use(LayoutList.selectors.containerProps);
  const contentProps = virtualizer.store.use(LayoutList.selectors.contentProps);
  const positionerProps = virtualizer.store.use(LayoutList.selectors.positionerProps);

  // Both the virtualizer's listeners and line reveals need the scroller node.
  const handleScrollerRef = useForkRef(scrollerRef, containerProps.ref);

  /**
   * Scrolls a line into view by its position, since every line is `CODE.lineHeight` tall.
   */
  const revealLine = useCallback((index: number, reveal: ECodeLineReveal): void => {
    const scroller: Nullable<HTMLElement> = scrollerRef.current;

    if (!scroller || index < 0) {
      return;
    }

    const top: number = index * CODE.lineHeight;

    // Scrolls even when the line is already visible; the scroller clamps the last screenful itself.
    if (reveal === ECodeLineReveal.START) {
      scroller.scrollTop = top;

      return;
    }

    const bottom: number = top + CODE.lineHeight;

    if (top < scroller.scrollTop) {
      scroller.scrollTop = top;
    } else if (bottom > scroller.scrollTop + scroller.clientHeight) {
      scroller.scrollTop = bottom - scroller.clientHeight;
    }
  }, []);

  const moveTo = useCallback(
    (index: number): void => {
      const next: number = clamp(index, 0, count - 1);
      const line: Nullable<ICodeLine> = next < 0 ? null : source.getLine(next);

      if (line) {
        select(line);
        revealLine(next, ECodeLineReveal.NEAREST);
      }
    },
    [count, revealLine, select, source]
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>): void => {
      switch (event.key) {
        case "ArrowDown":
          event.preventDefault();

          return moveTo(selectedIndex + 1);

        case "ArrowUp":
          event.preventDefault();

          return moveTo(selectedIndex - 1);

        case "Home":
          event.preventDefault();

          return moveTo(0);

        case "End":
          event.preventDefault();

          return moveTo(count - 1);

        default:
          return;
      }
    },
    [count, moveTo, selectedIndex]
  );

  // A different document starts at its beginning.
  useEffect(() => {
    if (scrollerRef.current) {
      scrollerRef.current.scrollTop = 0;
    }
  }, [source.layout]);

  useEffect(() => revealLine(selectedIndex, ECodeLineReveal.NEAREST), [revealLine, selectedIndex]);

  useEffect(() => {
    if (scrollToLine !== null) {
      revealLine(source.indexOfLine(scrollToLine), ECodeLineReveal.START);
    }
  }, [revealLine, scrollToLine, source]);

  useEffect(() => {
    if (!onVisibleRangeChange) {
      return;
    }

    // The virtualizer's last position is exclusive and may lie past the end of a document that just got shorter.
    const first: number = Math.max(renderContext.firstRowIndex, 0);
    const last: number = Math.min(renderContext.lastRowIndex, count) - 1;

    if (last < first) {
      return;
    }

    const range: ICodeLineRange = {
      firstLine: source.getLine(first).number,
      lastLine: source.getLine(last).number,
    };
    const reported: Nullable<IReportedWindow> = reportedWindowRef.current;

    // The layout is compared too, because every resolved document is numbered from one and shows the same numbers over
    // different content.
    if (
      reported &&
      reported.layout === source.layout &&
      reported.range.firstLine === range.firstLine &&
      reported.range.lastLine === range.lastLine
    ) {
      return;
    }

    reportedWindowRef.current = { layout: source.layout, range };
    onVisibleRangeChange(range);
  }, [count, onVisibleRangeChange, renderContext, source]);

  return (
    <div
      {...containerProps}
      ref={handleScrollerRef}
      // `LayoutList` hides horizontal overflow when no columns are declared, but a long line must scroll.
      style={{ ...containerProps.style, overflowX: "auto" }}
      aria-activedescendant={selectedIndex === -1 ? undefined : rowIdOf(selectedIndex)}
      aria-label={ariaLabel}
      data-testid={dataTestId}
      id={id}
      className={cn("h-full overflow-auto outline-none", className)}
      role={"listbox"}
      tabIndex={0}
      onKeyDown={onKeyDown}
    >
      <div {...contentProps} />
      <div {...positionerProps} role={"presentation"} />

      {virtualizer.api.getters.getRows()}
    </div>
  );
}
