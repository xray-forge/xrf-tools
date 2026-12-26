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
 * Tint of a row's icon and its meaning.
 */
export interface ITreeIconDecoration {
  /** Theme colour path of the icon, such as `primary.main`. */
  color: string;
  /** Meaning of the tint, shown on hover. */
  title: string;
}

/**
 * Modifier keys held while a row was clicked, for a tree with multiple selection.
 */
export interface ITreeSelectGesture {
  /** Whether Ctrl (Cmd on macOS) was held, which adds the row to the selection or removes it. */
  isToggling: boolean;
  /** Whether Shift was held, which selects the rows from the last chosen one to this one. */
  isExtending: boolean;
}

/**
 * Icons drawn beside the chevron, chosen by the kind of row.
 */
export interface IVirtualizedTreeIcons {
  /** Icon of a closed node with children. */
  collapsed: ReactNode;
  /** Icon of an open node with children. */
  expanded: ReactNode;
  /** Icon of a leaf. */
  leaf: ReactNode;
}

export interface IVirtualizedTreeProps<T> extends BaseComponentProps {
  items: ReadonlyArray<ITreeNode<T>>;
  expandedIds: ReadonlySet<string>;
  /** Row under the keyboard cursor; moving it opens nothing. */
  selectedId: Nullable<string>;
  /** Row whose content is open in the editor, marked apart from the cursor. */
  activeId?: Nullable<string>;
  /** Rows selected besides the cursor row, for a tree with multiple selection. */
  markedIds?: ReadonlySet<string>;
  ariaLabel: string;
  /** Height of every row in pixels. */
  rowHeight?: number;
  /** Omit for a tree whose rows are all of one kind, which then draws only the chevron. */
  icons?: IVirtualizedTreeIcons;
  /** Renders a row's label in place of its text. */
  renderLabel?: (item: ITreeNode<T>) => ReactNode;
  /** Returns the tint of a row's icon, or null for the neutral colour. */
  decorateIcon?: (item: ITreeNode<T>) => Nullable<ITreeIconDecoration>;
  /** Renders controls at a row's end, such as a visibility toggle; their clicks and keys do not reach the row. */
  renderActions?: (item: ITreeNode<T>) => ReactNode;
  onToggleExpanded: (id: string) => void;
  /** Called when a row is selected, by click with its gesture or by keyboard without one. */
  onSelect: (item: ITreeNode<T>, gesture?: ITreeSelectGesture) => void;
  /** Called when a row is activated, by double click or `Enter`. */
  onActivate: (item: ITreeNode<T>) => void;
}

/**
 * Tree that renders only the rows on screen, so its cost does not grow with the number of revealed rows.
 *
 * Virtualization needs a flat DOM, so the rows state the tree semantics through ARIA attributes instead of nesting.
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
    // The constructor requires these refs but never writes to them: `LayoutList.use` reads the ones in `layoutParams`.
    // The scroller node is captured below.
    layoutRef.current = new LayoutList({ container: { current: null }, scroller: { current: null } });
  }

  const virtualizerRows = useMemo(() => rows.map((row: IFlatTreeRow<T>) => ({ id: row.item.id, model: row })), [rows]);

  const range = useMemo(() => ({ firstRowIndex: 0, lastRowIndex: rows.length }), [rows.length]);

  const rowIdOf = useCallback((index: number) => `${treeId}-row-${index}`, [treeId]);

  // A selected row that is no longer visible draws nothing, and the next Up or Down press selects the first row.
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
      // A node with children is toggled and still reported, so the consumer decides whether activating it means
      // anything.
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

  // Both the virtualizer and keyboard scrolling need the scroller node.
  const handleScrollerRef = useForkRef(scrollerRef, containerProps.ref);

  /**
   * Scrolls a row into view, computing its position from the fixed row height.
   *
   * @returns Whether the row could be reached; false while the content is still shorter than the row's end.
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
  /**
   * Index of a selected row past the content's end, revealed once the virtualizer has grown the content; -1 for none.
   */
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

          // Opens a closed node; otherwise moves to the next visible row, which is the first child of an open node.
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

          // Otherwise moves to the parent row.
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

  // Reveals a selection made outside the tree, such as a filter result or a restored session.
  useEffect(() => {
    pendingRevealRef.current = revealRow(selectedIndex) ? -1 : selectedIndex;
  }, [revealRow, selectedIndex]);

  // Reveals the pending row once the virtualizer has sized the content.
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
