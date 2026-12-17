import { clamp } from "@xrf/math";
import { Nullable } from "@xrf/types";
import { KeyboardEvent, ReactElement, ReactNode, useCallback, useEffect, useId, useMemo, useRef } from "react";

import { BaseComponentProps } from "#/element-types";
import { useForkRef } from "#/react/fork-ref";
import { cn, TREE } from "#/theme";
import { LayoutList, useVirtualizer } from "#/virtualizer";

import { flattenTree, IFlatTreeRow } from "./flatten";
import { ITreeNode } from "./tree-node";
import { VirtualizedTreeRow } from "./VirtualizedTreeRow";

/**
 * How one row's icon is tinted, and what the tint says.
 */
export interface ITreeIconDecoration {
  /** Theme colour path the icon inherits, such as `primary.main`. */
  color: string;
  /** What the tint means, shown on hover. */
  title: string;
}

/** How a row was chosen by pointer: what a tree selecting more than one row tells a toggle and a range by. */
export interface ITreeSelectGesture {
  /** Ctrl (Cmd on macOS) was held: the row joins the selection, or leaves it. */
  isToggling: boolean;
  /** Shift was held: the rows from the last chosen to this one are the selection. */
  isExtending: boolean;
}

/** Icons the tree draws beside the chevron, chosen per row by what the row is. */
export interface IVirtualizedTreeIcons {
  /** A node with children that is closed. */
  collapsed: ReactNode;
  /** A node with children that is open. */
  expanded: ReactNode;
  /** A leaf. */
  leaf: ReactNode;
}

export interface IVirtualizedTreeProps<T> extends BaseComponentProps {
  items: ReadonlyArray<ITreeNode<T>>;
  expandedIds: ReadonlySet<string>;
  /** Where the keyboard stands. Moving it opens nothing, so it is safe to move on every arrow key. */
  selectedId: Nullable<string>;
  /** The row whose subject the editor has open, marked apart from the cursor. */
  activeId?: Nullable<string>;
  /** Rows selected beside the cursor, for a tree selecting more than one; drawn as selected, the cursor ringed. */
  markedIds?: ReadonlySet<string>;
  ariaLabel: string;
  /** Height of every row in pixels, for a tree whose labels are taller than a line of text. */
  rowHeight?: number;
  /** Omitted by a tree whose rows are all one kind of thing, which then draws the chevron alone. */
  icons?: IVirtualizedTreeIcons;
  /** Decorates a row's label, for a consumer that marks where the entry came from. */
  renderLabel?: (item: ITreeNode<T>) => ReactNode;
  /** Tints a row's icon, for a tree whose rows come from sources worth telling apart. */
  decorateIcon?: (item: ITreeNode<T>) => Nullable<ITreeIconDecoration>;
  /** Controls drawn at a row's end, such as a visibility toggle; their clicks neither select nor open the row. */
  renderActions?: (item: ITreeNode<T>) => ReactNode;
  onToggleExpanded: (id: string) => void;
  /** A row was chosen for inspection, by click, with how it was clicked, or by arrow key, with no gesture. */
  onSelect: (item: ITreeNode<T>, gesture?: ITreeSelectGesture) => void;
  /** A row was activated, by double click or by `Enter`. */
  onActivate: (item: ITreeNode<T>) => void;
}

/**
 * A tree that renders only the rows on screen.
 *
 * Cost is the size of the viewport rather than the size of the directory, which is the whole point: MUI's
 * `RichTreeView` renders every revealed row, and a directory of two thousand entries costs a third of a
 * second to open. Virtualizing requires a flat DOM - a window of rows cannot be sliced out of nested
 * lists - so this owns the tree semantics that nesting used to provide.
 */
export function VirtualizedTree<T>({
  "data-testid": dataTestId = "virtualized-tree",
  id,
  className,
  items,
  expandedIds,
  selectedId,
  activeId = null,
  markedIds,
  ariaLabel,
  rowHeight = TREE.rowHeight,
  icons,
  renderLabel,
  decorateIcon,
  renderActions,
  onToggleExpanded,
  onSelect,
  onActivate,
}: IVirtualizedTreeProps<T>): ReactElement {
  const treeId: string = useId();

  const rows: Array<IFlatTreeRow<T>> = useMemo(() => flattenTree(items, expandedIds), [items, expandedIds]);

  const scrollerRef = useRef<HTMLElement | null>(null);
  const layoutRef = useRef<Nullable<LayoutList>>(null);

  if (!layoutRef.current) {
    // The constructor takes these, but `LayoutList.use` reads the refs it is handed in `layoutParams`
    // instead, so nothing ever writes to them. The scroller node is captured below rather than here.
    layoutRef.current = new LayoutList({ container: { current: null }, scroller: { current: null } });
  }

  const virtualizerRows = useMemo(() => rows.map((row: IFlatTreeRow<T>) => ({ id: row.item.id, model: row })), [rows]);

  const range = useMemo(() => ({ firstRowIndex: 0, lastRowIndex: rows.length }), [rows.length]);

  const rowIdOf = useCallback((index: number) => `${treeId}-row-${index}`, [treeId]);

  // A selection that no longer exists - its directory closed, its listing replaced - simply draws nothing, and
  // the first arrow key lands on the first row.
  const selectedIndex: number = useMemo(
    () => (selectedId ? rows.findIndex((row: IFlatTreeRow<T>) => row.item.id === selectedId) : -1),
    [rows, selectedId]
  );

  const select = useCallback(
    (row: IFlatTreeRow<T>, gesture?: ITreeSelectGesture) => onSelect(row.item, gesture),
    [onSelect]
  );

  const labelOf = useMemo(() => {
    if (!renderLabel) {
      return undefined;
    }

    const cache: WeakMap<ITreeNode<T>, ReactNode> = new WeakMap();

    return (item: ITreeNode<T>): ReactNode => {
      if (!cache.has(item)) {
        cache.set(item, renderLabel(item));
      }

      return cache.get(item);
    };
  }, [renderLabel]);

  const activate = useCallback(
    (row: IFlatTreeRow<T>) => {
      // Opening a node with children is opening the node: the consumer hears about it either way, and decides
      // for itself whether standing on a directory means anything.
      if (row.hasChildren) {
        onToggleExpanded(row.item.id);
      }

      onActivate(row.item);
    },
    [onActivate, onToggleExpanded]
  );

  const virtualizer = useVirtualizer({
    layout: layoutRef.current,
    dimensions: { rowHeight },
    virtualization: {},
    rows: virtualizerRows,
    range,
    rowCount: rows.length,
    renderRow: (params) => {
      const row: IFlatTreeRow<T> = params.model as unknown as IFlatTreeRow<T>;
      const icon: Nullable<ReactNode> = icons
        ? row.hasChildren
          ? row.isExpanded
            ? icons.expanded
            : icons.collapsed
          : icons.leaf
        : null;

      return (
        <VirtualizedTreeRow<T>
          key={row.item.id}
          row={row}
          rowId={rowIdOf(params.rowIndex)}
          height={rowHeight}
          icon={icon}
          iconDecoration={decorateIcon?.(row.item) ?? null}
          isSelected={row.item.id === selectedId}
          isMarked={markedIds?.has(row.item.id) ?? false}
          isActive={row.item.id === activeId}
          label={labelOf?.(row.item)}
          actions={renderActions?.(row.item)}
          onSelect={select}
          onActivate={activate}
          onToggleExpanded={onToggleExpanded}
        />
      );
    },
  });

  const containerProps = virtualizer.store.use(LayoutList.selectors.containerProps);
  const contentProps = virtualizer.store.use(LayoutList.selectors.contentProps);
  const positionerProps = virtualizer.store.use(LayoutList.selectors.positionerProps);

  // Both the virtualizer's listeners and keyboard scrolling need the scroller node.
  const handleScrollerRef = useForkRef(scrollerRef, containerProps.ref);

  /**
   * Scrolls a row into view by arithmetic, since every row is exactly `rowHeight` tall.
   *
   * @returns Whether the scroller could reach it: not while its content is shorter than the rows ending with it.
   */
  const revealRow = useCallback(
    (index: number): boolean => {
      const scroller: Nullable<HTMLElement> = scrollerRef.current;

      if (!scroller || index < 0) {
        return true;
      }

      const top: number = index * rowHeight;
      const bottom: number = top + rowHeight;

      if (top < scroller.scrollTop) {
        scroller.scrollTop = top;
      } else if (bottom > scroller.scrollTop + scroller.clientHeight) {
        scroller.scrollTop = bottom - scroller.clientHeight;
      }

      return scroller.scrollHeight >= bottom;
    },
    [rowHeight]
  );
  /** A row chosen past the content's end, which the virtualizer grows a render later: revealed once it has. */
  const pendingRevealRef = useRef<number>(-1);

  const moveTo = useCallback(
    (index: number): void => {
      const next: number = clamp(index, 0, rows.length - 1);
      const row: Nullable<IFlatTreeRow<T>> = rows[next] ?? null;

      if (row) {
        onSelect(row.item);
        revealRow(next);
      }
    },
    [onSelect, revealRow, rows]
  );

  const onKeyDown = useCallback(
    (event: KeyboardEvent<HTMLElement>): void => {
      const row: Nullable<IFlatTreeRow<T>> = rows[selectedIndex] ?? null;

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

          return moveTo(rows.length - 1);

        case "ArrowRight": {
          event.preventDefault();

          if (!row) {
            return;
          }

          // Open what is closed; everything else steps to the next visible row - into the first child of a
          // directory already open, and past a leaf, which has nothing of its own to open.
          if (row.hasChildren && !row.isExpanded) {
            return onToggleExpanded(row.item.id);
          }

          return moveTo(selectedIndex + 1);
        }

        case "ArrowLeft": {
          event.preventDefault();

          if (!row) {
            return;
          }

          if (row.isExpanded) {
            return onToggleExpanded(row.item.id);
          }

          // Otherwise leave the directory, which is the row the flattening recorded as the parent.
          if (row.parentId) {
            const parentIndex: number = rows.findIndex((it: IFlatTreeRow<T>) => it.item.id === row.parentId);

            if (parentIndex !== -1) {
              return moveTo(parentIndex);
            }
          }

          return;
        }

        case "Enter": {
          event.preventDefault();

          if (row) {
            activate(row);
          }

          return;
        }

        default:
          return;
      }
    },
    [activate, moveTo, onToggleExpanded, rows, selectedIndex]
  );

  // Covers a selection the tree did not make: a filter result, or a session restored into a directory that had
  // to be opened before the row existed at all.
  useEffect(() => {
    pendingRevealRef.current = revealRow(selectedIndex) ? -1 : selectedIndex;
  }, [revealRow, selectedIndex]);

  // A row opened in the same change that chose it lies past the content until the virtualizer has sized it.
  useEffect(() => {
    if (pendingRevealRef.current !== -1 && revealRow(pendingRevealRef.current)) {
      pendingRevealRef.current = -1;
    }
  }, [contentProps, revealRow]);

  return (
    <div
      {...containerProps}
      ref={handleScrollerRef}
      aria-activedescendant={selectedIndex === -1 ? undefined : rowIdOf(selectedIndex)}
      aria-label={ariaLabel}
      aria-multiselectable={markedIds ? true : undefined}
      data-testid={dataTestId}
      id={id}
      className={cn(
        "h-full overflow-auto p-1 outline-none [&:focus_[data-selected=true]]:outline-1 [&:focus_[data-selected=true]]:-outline-offset-1 [&:focus_[data-selected=true]]:outline-primary",
        className
      )}
      role={"tree"}
      tabIndex={0}
      onKeyDown={onKeyDown}
    >
      <div {...contentProps} />
      <div {...positionerProps} role={"presentation"} />

      {virtualizer.api.getters.getRows()}
    </div>
  );
}
