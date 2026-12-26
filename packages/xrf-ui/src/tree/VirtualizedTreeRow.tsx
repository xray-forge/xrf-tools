import { Nullable } from "@xrf/types";
import { CSSProperties, MouseEvent, ReactElement, ReactNode } from "react";

import { ChevronRightIcon } from "#/icons/chevron-right";
import { ExpandMoreIcon } from "#/icons/expand-more";
import { TREE } from "#/theme";

import { IFlatTreeRow } from "./flatten";
import { stopPropagation } from "./propagation";
import { ITreeNode } from "./tree-node";
import { ITreeIconDecoration, ITreeSelectGesture } from "./VirtualizedTree";

/**
 * Converts a theme colour path to its CSS variable, since a plain element has no `sx`.
 */
function toPaletteColor(path: string): string {
  return `var(--mui-palette-${path.replaceAll(".", "-")})`;
}

interface IVirtualizedTreeRowProps<T> {
  row: IFlatTreeRow<T>;
  /** Element id, which the tree's `aria-activedescendant` points at when the row is selected. */
  rowId: string;
  /** Height in pixels, the same for every row. */
  height: number;
  /** Whether the keyboard cursor is on this row, which draws the focus ring. */
  isSelected: boolean;
  /** Whether the row is selected besides the cursor row, in a tree with multiple selection. */
  isMarked: boolean;
  /** Whether the row's content is open in the editor, regardless of the cursor. */
  isActive: boolean;
  /** Icon beside the chevron, or null for a tree without icons. */
  icon: Nullable<ReactNode>;
  /** Tint of the icon, or null for the neutral colour. */
  iconDecoration: Nullable<ITreeIconDecoration>;
  /** Label shown in place of the item's own. */
  label?: ReactNode;
  /** Controls at the row's end, whose clicks and keys do not reach the row. */
  actions?: ReactNode;
  onSelect: (row: IFlatTreeRow<T>, gesture: ITreeSelectGesture) => void;
  onActivate: (row: IFlatTreeRow<T>) => void;
  onToggleExpanded: (id: string) => void;
}

/**
 * Row of a virtualized tree.
 *
 * Rows are siblings in a flat DOM, so `aria-level`, `aria-setsize` and `aria-posinset` state the depth and position
 * that nesting would imply.
 */
export function VirtualizedTreeRow<T>({
  row,
  rowId,
  height,
  isSelected,
  isMarked,
  isActive,
  icon,
  iconDecoration,
  label,
  actions,
  onSelect,
  onActivate,
  onToggleExpanded,
}: IVirtualizedTreeRowProps<T>): ReactElement {
  const item: ITreeNode<T> = row.item;

  return (
    <div
      aria-current={isActive ? true : undefined}
      aria-expanded={row.hasChildren ? row.isExpanded : undefined}
      aria-level={row.depth + 1}
      aria-posinset={row.posInSet}
      aria-selected={isSelected || isMarked}
      aria-setsize={row.setSize}
      data-active={isActive}
      data-marked={isMarked}
      data-selected={isSelected}
      data-testid={"virtualized-tree-row"}
      id={rowId}
      role={"treeitem"}
      className={
        "box-border flex h-[var(--row-height)] cursor-pointer items-center gap-tree-gap rounded-surface pr-1 pl-[var(--row-indent)] select-none hover:bg-action-hover data-[marked=true]:bg-action-selected data-[marked=true]:hover:bg-action-selected data-[active=true]:data-[selected=false]:bg-action-current data-[active=true]:data-[selected=false]:hover:bg-action-current data-[selected=true]:bg-action-selected data-[selected=true]:hover:bg-action-selected"
      }
      style={{ "--row-height": `${height}px`, "--row-indent": `${row.depth * TREE.indent + 4}px` } as CSSProperties}
      onClick={(event: MouseEvent<HTMLElement>) =>
        onSelect(row, { isExtending: event.shiftKey, isToggling: event.ctrlKey || event.metaKey })
      }
      onDoubleClick={() => onActivate(row)}
    >
      <div
        data-testid={"virtualized-tree-chevron"}
        className={"flex w-tree-icon shrink-0 items-center justify-center text-text-secondary [&_svg]:text-tree-icon"}
        onClick={(event: MouseEvent<HTMLElement>) => {
          event.stopPropagation();

          if (row.hasChildren) {
            onToggleExpanded(item.id);
          }
        }}
        onDoubleClick={stopPropagation}
      >
        {row.hasChildren ? row.isExpanded ? <ExpandMoreIcon /> : <ChevronRightIcon /> : null}
      </div>

      {icon === null ? null : (
        <div
          title={iconDecoration?.title}
          className={"flex w-tree-icon shrink-0 items-center justify-center text-text-secondary [&_svg]:text-tree-icon"}
          style={iconDecoration ? { color: toPaletteColor(iconDecoration.color) } : undefined}
        >
          {icon}
        </div>
      )}

      <span
        className={
          "min-w-0 overflow-hidden text-ellipsis whitespace-nowrap [font:var(--mui-font-body2)] data-[active=true]:font-medium"
        }
        data-active={isActive}
      >
        {label ?? item.label}
      </span>

      {actions ? (
        <div
          data-testid={"virtualized-tree-actions"}
          className={"ml-auto flex shrink-0 items-center"}
          onClick={stopPropagation}
          onDoubleClick={stopPropagation}
          onKeyDown={stopPropagation}
        >
          {actions}
        </div>
      ) : null}
    </div>
  );
}
