import { useInjection } from "@wirestate/react";
import { filterByName } from "@xrf/search";
import { Nullable } from "@xrf/types";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { PlayArrowIcon } from "@xrf/ui/icons/play-arrow";
import { Tooltip } from "@xrf/ui/overlay";
import { cn } from "@xrf/ui/theme";
import { ITreeNode, IUseTreeState, useTreeState, VirtualizedTree } from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useEffect, useMemo } from "react";

import { VisualMotionService } from "@/core/visuals/services/visual-motion";

import { getMotionNodeName, groupMotionNames, listMotionGroupIds } from "./motion-groups";

export interface IVisualMotionListProps extends BaseComponentProps {
  /** Text of the panel's filter field. */
  filter: string;
}

/**
 * Tree of the motions the open visual can play, grouped by the first token of the name.
 */
export function VisualMotionList({
  "data-testid": dataTestId = "visual-motion-list",
  id,
  className,
  filter,
}: IVisualMotionListProps): ReactElement {
  const service: VisualMotionService = useInjection(VisualMotionService);
  const tree: IUseTreeState = useTreeState();
  const { expandAll, select } = tree;

  // Kept nullable for the memo below, since a default of `[]` is a new array on every render and would regroup each
  // time.
  const listed: Nullable<Array<string>> = service.motions.value;
  const posed: Nullable<string> = service.posed.value?.name ?? null;

  const matched: Array<string> = useMemo(() => {
    return filterByName(listed ?? [], filter, (name: string) => name);
  }, [filter, listed]);

  const nodes: Array<ITreeNode<string>> = useMemo(() => groupMotionNames(matched), [matched]);

  /**
   * Renders the label of a row, marking the motion posed in the viewport, which can differ from the selected one.
   */
  const renderLabel = useCallback(
    (item: ITreeNode<string>): ReactNode =>
      item.payload === posed ? (
        <div className={"flex min-w-0 items-center gap-1"}>
          <span className={"min-w-0 overflow-hidden text-ellipsis"}>{item.label}</span>

          <Tooltip title={"Posed in the viewport"}>
            <PlayArrowIcon fontSize={"inherit"} className={"shrink-0 text-primary"} />
          </Tooltip>
        </div>
      ) : (
        item.label
      ),
    [posed]
  );

  const onSelect = useCallback((item: ITreeNode<string>) => select(item.id), [select]);

  /**
   * Poses the activated motion. Selecting a row does not pose it, since each pose reads and bakes a motion.
   */
  const onActivate = useCallback(
    (item: ITreeNode<string>) => {
      const name: Nullable<string> = getMotionNodeName(item.id);

      if (name) {
        void service.open(name);
      }
    },
    [service]
  );

  // A filter expands the groups it matched, so the matches show. Groups opened by hand stay open once it is cleared.
  useEffect(() => {
    if (filter.trim()) {
      expandAll(listMotionGroupIds(nodes));
    }
  }, [expandAll, filter, nodes]);

  if (service.motions.isLoading) {
    return (
      <EditorPanelEmpty
        data-testid={dataTestId}
        id={id}
        className={className}
        label={"Listing motions. Every animation file the visual references is read once."}
      />
    );
  }

  if (!listed?.length) {
    return (
      <EditorPanelEmpty
        data-testid={dataTestId}
        id={id}
        className={className}
        label={service.motions.error?.message ?? "This visual references animation files that name no motions."}
      />
    );
  }

  if (!nodes.length) {
    return (
      <EditorPanelEmpty
        data-testid={dataTestId}
        id={id}
        className={className}
        label={`No motion of the ${listed.length} this visual plays matches that.`}
      />
    );
  }

  return (
    <VirtualizedTree<string>
      data-testid={dataTestId}
      id={id}
      className={cn("min-h-40 p-0", className)}
      ariaLabel={"Motions"}
      items={nodes}
      expandedIds={tree.expandedIds}
      selectedId={tree.selectedId}
      renderLabel={renderLabel}
      onSelect={onSelect}
      onActivate={onActivate}
      onToggleExpanded={tree.toggleExpanded}
    />
  );
}
