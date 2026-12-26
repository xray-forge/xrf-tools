import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import {
  LEVEL_OBJECT_KINDS,
  LevelObject,
  LevelObjectKind,
  LevelObjectKindEntry,
  LevelObjectsDescription,
} from "@xrf/ipc/types/xrf-level-presentation";
import { Maybe, Nullable } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { EditorPanelEmpty } from "@xrf/ui/editor/panel";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { EmptyListing } from "@xrf/ui/layout/empty-listing";
import { cn } from "@xrf/ui/theme";
import {
  ITreeNode,
  ITreeSelectGesture,
  IUseTreeState,
  TreeRowLabel,
  useTreeState,
  VirtualizedTree,
} from "@xrf/ui/tree";
import { ReactElement, ReactNode, useCallback, useEffect, useMemo, useRef, useState } from "react";

import { LevelKindIcon } from "@/core/level/components/objects/LevelKindIcon";
import { LevelOutlinerObjectActions } from "@/core/level/components/objects/LevelOutlinerObjectActions";
import { isLevelHelperOn } from "@/core/level/lib/objects/level-helper-options";
import { toLevelObjectKey } from "@/core/level/lib/objects/level-object-kinds";
import { ILevelVisibleOptionsChange, TLevelVisibleOption } from "@/core/level/lib/objects/level-object-visibility";
import { ELevelPick, TLevelPick, toLevelObjectPick } from "@/core/level/lib/pick/level-pick";
import { ILevelSpawnReport, isLevelSpawnReading } from "@/core/level/lib/spawn/level-spawn-report";
import { LevelLoadService } from "@/core/level/services/level-load";
import { LevelViewService } from "@/core/level/services/level-view";
import { ELevelSelectionMode, LevelViewportService } from "@/core/level/services/level-viewport";
import { EditorSearchHeader } from "@/core/shell/chrome/EditorSearchHeader";
import {
  ILevelOutlinerFilter,
  listLevelOutlinerGroupIds,
  listLevelOutlinerObjects,
  listLevelOutlinerParentIds,
  TLevelOutlinerRow,
  toLevelOutlinerObjectId,
  toLevelOutlinerTree,
} from "@/tools/level-viewer/lib/outliner/level-outliner-tree";
import { describeLevelSpawnRelease } from "@/tools/level-viewer/lib/spawn/level-spawn-release";
import { LevelViewerObjectsService } from "@/tools/level-viewer/services/level-viewer-objects";

import { LevelOutlinerKindActions } from "./LevelOutlinerKindActions";

/**
 * Returns the text of an empty panel: the read error, that the spawn is being read, or that it places nothing.
 */
function toEmptyLabel(report: ILevelSpawnReport): string {
  if (report.failure) {
    return `The level's spawn could not be read: ${report.failure}`;
  }

  return !report.isListed || isLevelSpawnReading(report)
    ? "Reading the level's spawn."
    : "The level's spawn places nothing.";
}

/**
 * Returns the number of objects under a row, or one for an object's row.
 */
function toCount(row: Maybe<TLevelOutlinerRow>): number {
  return row && row.kind !== "object" ? row.count : 1;
}

/**
 * Outliner panel: the level's objects as a tree of groups, kinds, spawn sections and objects.
 *
 * Text and kind filters narrow the tree. Its selection follows the viewport's, and activating a row moves the camera to
 * the object. Rows switch the visibility and helpers of kinds and hide single objects.
 */
export function LevelOutlinerPanel({
  "data-testid": dataTestId = "level-outliner-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const loadService: LevelLoadService = useInjection(LevelLoadService);
  const viewService: LevelViewService = useInjection(LevelViewService);
  const viewportService: LevelViewportService = useInjection(LevelViewportService);
  const objectsService: LevelViewerObjectsService = useInjection(LevelViewerObjectsService);

  const tree: IUseTreeState = useTreeState();
  const { expandAll, select } = tree;
  const [text, setText] = useState<string>("");
  const [kinds, setKinds] = useState<ReadonlySet<LevelObjectKind>>(new Set());
  // Read here, not in the row callbacks, so a switch in the toolbar redraws the rows.
  const { options, helpers } = viewService;
  const { hiddenKeys, isPickRelocated, picked, selected } = viewportService;

  // An empty listing shows the empty state, as an unread one does.
  const description: Nullable<LevelObjectsDescription> = loadService.objects?.objects.length
    ? loadService.objects
    : null;
  const filter: ILevelOutlinerFilter = useMemo(() => ({ kinds, text }), [kinds, text]);
  const items: Array<ITreeNode<TLevelOutlinerRow>> = useMemo(
    () => (description ? toLevelOutlinerTree(description, filter) : []),
    [description, filter]
  );
  const listed: Array<LevelObject> = useMemo(() => listLevelOutlinerObjects(items), [items]);
  // Kinds present in the level, in kind table order, since a chip for an absent kind would match nothing.
  const present: Array<LevelObjectKindEntry> = useMemo(() => {
    const held: ReadonlySet<LevelObjectKind> = new Set(description?.objects.map((it: LevelObject) => it.kind));

    return LEVEL_OBJECT_KINDS.filter((entry: LevelObjectKindEntry) => held.has(entry.kind));
  }, [description]);
  const matched: number = useMemo(
    () => items.reduce((sum: number, it: ITreeNode<TLevelOutlinerRow>) => sum + toCount(it.payload), 0),
    [items]
  );
  const markedIds: ReadonlySet<string> = useMemo(() => new Set(selected.map(toLevelOutlinerObjectId)), [selected]);

  // Last pick the tree reacted to, so it handles each once.
  const heard = useRef<Nullable<TLevelPick>>(null);
  // Last pick made from the rows, so the tree ignores it when the viewport reports it back.
  const shown = useRef<Nullable<TLevelPick>>(null);
  // Start of a range selection: the last object chosen without Shift.
  const anchor = useRef<Nullable<LevelObject>>(null);

  const sessionId: Nullable<string> = loadService.level.value?.selected.sessionId ?? null;

  const onSelect = useCallback(
    (item: ITreeNode<TLevelOutlinerRow>, gesture?: ITreeSelectGesture) => {
      select(item.id);

      if (item.payload?.kind !== "object" || !description) {
        return;
      }

      const { object } = item.payload;
      const pick: TLevelPick = toLevelObjectPick(object, description);

      shown.current = pick;

      if (gesture?.isExtending && anchor.current) {
        const from: number = listed.indexOf(anchor.current);
        const to: number = listed.indexOf(object);

        if (from !== -1 && to !== -1) {
          viewportService.noteSelected(listed.slice(Math.min(from, to), Math.max(from, to) + 1), pick);

          return;
        }
      }

      anchor.current = object;
      viewportService.notePicked(pick, gesture?.isToggling ? ELevelSelectionMode.TOGGLE : ELevelSelectionMode.REPLACE);
    },
    [description, listed, select, viewportService]
  );

  const onActivate = useCallback(
    (item: ITreeNode<TLevelOutlinerRow>) => {
      if (item.payload?.kind === "object") {
        void objectsService.goTo([item.payload.object]);
      }
    },
    [objectsService]
  );

  const onToggleKind = useCallback((kind: LevelObjectKind) => {
    setKinds((current: ReadonlySet<LevelObjectKind>) => {
      const next: Set<LevelObjectKind> = new Set(current);

      if (!next.delete(kind)) {
        next.add(kind);
      }

      return next;
    });
  }, []);

  const renderLabel = useCallback((item: ITreeNode<TLevelOutlinerRow>): ReactNode => {
    const row: Maybe<TLevelOutlinerRow> = item.payload;

    if (!row) {
      return item.label;
    }

    if (row.kind === "object") {
      const release = row.object.spawn?.release ?? null;

      return release ? (
        <span className={"opacity-55"} title={describeLevelSpawnRelease(release)}>
          {item.label}
        </span>
      ) : (
        item.label
      );
    }

    const label: ReactElement = (
      <TreeRowLabel
        label={item.label}
        caption={
          row.released ? `${formatCount(row.count)} · ${formatCount(row.released)} released` : formatCount(row.count)
        }
        captionTitle={
          row.released
            ? `${formatCount(row.count)} placed, ${formatCount(row.released)} of them released by a new game`
            : `${formatCount(row.count)} placed`
        }
      />
    );

    // A kind's row shows its helper icon, when it has one.
    return row.kind === "kind" ? (
      <span className={"flex min-w-0 items-center gap-1"}>
        <LevelKindIcon kind={row.entry.kind} />
        {label}
      </span>
    ) : (
      label
    );
  }, []);

  const renderActions = useCallback(
    (item: ITreeNode<TLevelOutlinerRow>): ReactNode => {
      const row: Maybe<TLevelOutlinerRow> = item.payload;

      if (!row || row.kind === "section") {
        return null;
      }

      if (row.kind === "object") {
        return (
          <LevelOutlinerObjectActions
            name={row.object.name}
            isHidden={hiddenKeys.has(toLevelObjectKey(row.object.id))}
            onToggle={() => viewportService.toggleHidden(row.object)}
          />
        );
      }

      return (
        <LevelOutlinerKindActions
          label={item.label}
          kinds={row.kind === "group" ? row.kinds : [row.entry]}
          isVisible={(option: TLevelVisibleOption) => options[option]}
          isHelped={(kind: LevelObjectKind) => isLevelHelperOn(helpers, kind)}
          isHelpersShown={helpers.isShown}
          onVisibleChange={(change: ILevelVisibleOptionsChange) =>
            viewService.setOptions({
              ...options,
              ...Object.fromEntries(change.options.map((option: TLevelVisibleOption) => [option, change.isOn])),
            })
          }
          onHelperChange={viewService.setHelperKinds}
        />
      );
    },
    [helpers, hiddenKeys, options, viewService, viewportService]
  );

  // The tree's selection belongs to one level.
  useEffect(() => {
    shown.current = null;
    anchor.current = null;
    select(null);
  }, [sessionId, select]);

  // Follows the viewport's pick. An object is selected and revealed, clearing the filters; anything else clears the
  // selection. After a new listing the same object is selected again, and nothing else changes.
  useEffect(() => {
    // An object picked before the listing arrives is selected once it does.
    if (picked === heard.current || (picked?.kind === ELevelPick.OBJECT && !description)) {
      return;
    }

    heard.current = picked;

    if (picked && picked === shown.current) {
      return;
    }

    if (isPickRelocated) {
      if (shown.current) {
        shown.current = picked;
        select(picked?.kind === ELevelPick.OBJECT ? toLevelOutlinerObjectId(picked.object) : null);
      }

      return;
    }

    if (picked?.kind === ELevelPick.OBJECT) {
      shown.current = picked;
      anchor.current = picked.object;
      setText("");
      setKinds(new Set());
      expandAll(listLevelOutlinerParentIds(picked.object));
      select(toLevelOutlinerObjectId(picked.object));
    } else {
      shown.current = null;
      select(null);
    }
  }, [description, expandAll, isPickRelocated, picked, select]);

  // Filtered groups open, so the matches are visible.
  useEffect(() => {
    if (text.trim() || kinds.size) {
      expandAll(listLevelOutlinerGroupIds(items));
    }
  }, [expandAll, items, kinds, text]);

  if (!loadService.level.value) {
    return (
      <EditorPanelEmpty
        data-testid={dataTestId}
        id={id}
        className={className}
        label={"No level open. Open one to list what is placed in it."}
      />
    );
  }

  if (!description) {
    return (
      <EditorPanelEmpty
        data-testid={dataTestId}
        id={id}
        className={className}
        label={toEmptyLabel(loadService.spawnReport)}
      />
    );
  }

  return (
    <div data-testid={dataTestId} id={id} className={cn("flex h-full min-h-0 flex-col", className)}>
      <EditorSearchHeader
        title={"Outliner"}
        count={matched}
        query={text}
        placeholder={"Filter by name, section or visual"}
        ariaLabel={"Filter level objects"}
        onClear={() => setText("")}
        onQueryChange={setText}
      />

      <div className={"flex shrink-0 flex-wrap gap-1 border-b border-divider px-2 py-1"} role={"group"}>
        {present.map((entry: LevelObjectKindEntry) => (
          <Chip
            key={entry.kind}
            data-testid={"level-outliner-kind-chip"}
            size={"small"}
            label={entry.label}
            variant={kinds.has(entry.kind) ? "filled" : "outlined"}
            aria-pressed={kinds.has(entry.kind)}
            onClick={() => onToggleKind(entry.kind)}
          />
        ))}
      </div>

      {items.length ? (
        <div className={"min-h-0 grow"}>
          <VirtualizedTree<TLevelOutlinerRow>
            ariaLabel={"Level objects"}
            className={"h-full"}
            items={items}
            expandedIds={tree.expandedIds}
            selectedId={tree.selectedId}
            markedIds={markedIds}
            renderLabel={renderLabel}
            renderActions={renderActions}
            onToggleExpanded={tree.toggleExpanded}
            onSelect={onSelect}
            onActivate={onActivate}
          />
        </div>
      ) : (
        <EmptyListing label={"No level object matches that."} />
      )}
    </div>
  );
}
