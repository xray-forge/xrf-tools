import { Nullable } from "@xrf/types";
import { CSSProperties, MouseEvent, ReactElement, ReactNode } from "react";

import { ChevronRightIcon } from "#/icons/chevron-right";
import { ExpandMoreIcon } from "#/icons/expand-more";
import { TREE } from "#/theme";

import { IFlatTreeRow } from "./flatten";
import { stopPropagation } from "./propagation";
import { ITreeNode } from "./tree-node";
import { ITreeIconDecoration, ITreeSelectGesture } from "./VirtualizedTree";

/** A theme colour path as the variable the theme emits for it, since a plain element has no `sx` to resolve it. */
function toPaletteColor(path: string): string {
  return `var(--mui-palette-${path.replaceAll(".", "-")})`;
}

interface IVirtualizedTreeRowProps<T> {
  row: IFlatTreeRow<T>;
  /** Element id, so the tree can point `aria-activedescendant` at the selected row. */
  rowId: string;
  /** In pixels, the same for every row of the tree. */
  height: number;
  /** Whether the keyboard stands here, which is where a selection moves and what a focus ring surrounds. */
  isSelected: boolean;
  /** Whether it is selected beside the cursor, in a tree selecting more than one row. */
  isMarked: boolean;
  /** Whether the editor has this row's subject open, which outlasts wherever the keyboard wandered since. */
  isActive: boolean;
  /** Drawn beside the chevron: open, closed, or leaf, chosen by the tree. Null for a tree that types nothing. */
  icon: Nullable<ReactNode>;
  /** How to tint that icon and what the tint says. Null leaves it in the neutral colour every other row uses. */
  iconDecoration: Nullable<ITreeIconDecoration>;
  /** Overrides the plain label, for a consumer that decorates its rows. */
  label?: ReactNode;
  /** Controls at the row's end, whose clicks stay theirs. */
  actions?: ReactNode;
  onSelect: (row: IFlatTreeRow<T>, gesture: ITreeSelectGesture) => void;
  onActivate: (row: IFlatTreeRow<T>) => void;
  onToggleExpanded: (id: string) => void;
}

/**
 * One row of a virtualized tree.
 *
 * A sibling of every other row rather than a nested list item, because a window of rows is what can be
 * virtualized at all. Everything nesting used to say is stated instead: `aria-level` for the depth the
 * indentation shows, and `aria-setsize` with `aria-posinset` for the position among siblings that a
 * flat DOM no longer implies.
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
