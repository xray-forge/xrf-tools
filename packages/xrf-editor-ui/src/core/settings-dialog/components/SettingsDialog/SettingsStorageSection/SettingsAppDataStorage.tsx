import { useInjection } from "@wirestate/react";
import { formatBytes, formatCount } from "@xrf/format";
import { AppCacheEviction, AppCachePolicy } from "@xrf/ipc/types/xrf-cache";
import { EditorStorageArea, EditorStorageUsage, EEditorStorageKind } from "@xrf/ipc/types/xrf-editor-system";
import { useMountEffect } from "@xrf/react/mount-effect";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { ConfirmDialog } from "@xrf/ui/dialog/confirm";
import { SliderFormRow } from "@xrf/ui/form/slider-row";
import { DetailSection } from "@xrf/ui/layout/detail-section";
import { Divider, Stack } from "@xrf/ui/layout/stack";
import { Typography } from "@xrf/ui/typography";
import { ReactElement, useCallback, useState } from "react";

import { APP_CACHE_POLICY_CODEC, APP_CACHE_POLICY_LIMITS } from "@/core/settings/lib/app-cache";
import { describeLastUse } from "@/core/settings/lib/editor-storage";
import { SettingsStorageService } from "@/core/settings-dialog/services/settings-storage";
import { APP_CACHE_POLICY_STORAGE_KEY, useStoredValue } from "@/core/storage";

/**
 * Label and description of each kind of application data.
 */
const EDITOR_STORAGE_KINDS: Record<EEditorStorageKind, { label: string; description: string }> = {
  [EEditorStorageKind.RENDERER_CACHE]: {
    description: "What the renderer prepares once and reuses, so it starts faster. Rebuilt when needed.",
    label: "Renderer cache",
  },
  [EEditorStorageKind.OTHER_CACHES]: {
    description: "Every other cache, rebuilt when needed.",
    label: "Other caches",
  },
  [EEditorStorageKind.LOGS]: {
    description: "This run's log and the last run's.",
    label: "Logs",
  },
  [EEditorStorageKind.PREFERENCES]: {
    description: "The backend's own preferences.",
    label: "Preferences",
  },
  [EEditorStorageKind.SAVED_FILES]: {
    description: "Screenshots, captures and saved views the tools keep for you. The application never removes them.",
    label: "Saved files",
  },
  [EEditorStorageKind.OTHER]: {
    description: "Anything else kept in the application's folder.",
    label: "Other",
  },
};

/**
 * Kinds the section offers to clear, because they are rebuilt automatically.
 */
const CLEARABLE_KINDS: ReadonlyArray<EEditorStorageKind> = [EEditorStorageKind.RENDERER_CACHE];

/**
 * Formats a file count.
 *
 * @param files - Number of files.
 * @returns The count with its noun.
 */
function describeFileCount(files: number): string {
  return files === 1 ? "1 file" : `${formatCount(files)} files`;
}

/**
 * Describes the result of a prune in one sentence.
 *
 * @param prune - Result of the prune.
 * @returns The sentence.
 */
function describePrune(prune: AppCacheEviction): string {
  if (!prune.isDone) {
    return "Another instance of the application is pruning the caches.";
  }

  return prune.removedEntries
    ? `Removed ${formatCount(prune.removedEntries)} unused, ${formatBytes(prune.removedBytes)}; kept ${formatBytes(prune.keptBytes)}.`
    : `Nothing to remove; the caches hold ${formatBytes(prune.keptBytes)}.`;
}

/**
 * Application data on disk by kind, measured when the section opens, with the cache limits and cleanup actions.
 */
export function SettingsAppDataStorage(): ReactElement {
  const storageService: SettingsStorageService = useInjection(SettingsStorageService);

  /**
   * Area to clear once the user confirms, or null.
   */
  const [pending, setPending] = useState<Nullable<EditorStorageArea>>(null);
  const [policy, setPolicy] = useStoredValue<AppCachePolicy>(APP_CACHE_POLICY_STORAGE_KEY, APP_CACHE_POLICY_CODEC);
  const usage: Nullable<EditorStorageUsage> = storageService.usage.value;
  const failure: Nullable<Error> = storageService.usage.error;
  const pruned: Nullable<AppCacheEviction> = storageService.prune.value;
  const now: number = Date.now();

  const onConfirmClear = useCallback((): void => {
    setPending(null);

    if (pending) {
      void storageService.clear(pending.kind as EEditorStorageKind);
    }
  }, [pending, storageService]);

  useMountEffect(() => {
    void storageService.show();
  });

  return (
    <DetailSection
      title={"Application data"}
      description={
        usage
          ? `What the application keeps on disk, in ${usage.root}.`
          : "What the application keeps on disk, in its own folder."
      }
      fact={usage ? formatBytes(usage.bytes) : "Measuring…"}
    >
      {failure ? (
        <Typography className={"mt-2 block text-error"} variant={"caption"}>
          {failure.message}
        </Typography>
      ) : null}

      <Stack className={"mt-2"} divider={<Divider flexItem />}>
        {(usage?.areas ?? []).map((area: EditorStorageArea) => (
          <div key={area.kind} className={"flex items-center gap-4 py-2"}>
            <div className={"min-w-0 grow"}>
              <Typography variant={"body2"}>{EDITOR_STORAGE_KINDS[area.kind as EEditorStorageKind].label}</Typography>

              <Typography className={"block text-text-secondary"} variant={"caption"}>
                {EDITOR_STORAGE_KINDS[area.kind as EEditorStorageKind].description}
              </Typography>
            </div>

            <div className={"shrink-0 text-right"}>
              <Typography className={"block text-text-secondary"} variant={"caption"}>
                {describeFileCount(area.files)}
              </Typography>

              {area.lastUsed === null ? null : (
                <Typography className={"block text-text-secondary"} variant={"caption"}>
                  {describeLastUse(area.lastUsed, now)}
                </Typography>
              )}
            </div>

            <Typography className={"w-18 shrink-0 text-right"} variant={"body2"}>
              {formatBytes(area.bytes)}
            </Typography>

            <div className={"w-18 shrink-0"}>
              {CLEARABLE_KINDS.includes(area.kind as EEditorStorageKind) && area.files ? (
                <Button color={"inherit"} size={"small"} onClick={() => setPending(area)}>
                  Clear
                </Button>
              ) : null}

              {area.kind === EEditorStorageKind.SAVED_FILES && area.files && usage ? (
                <Button color={"inherit"} size={"small"} onClick={() => void storageService.reveal()}>
                  Show
                </Button>
              ) : null}
            </div>
          </div>
        ))}
      </Stack>

      <div className={"mt-4 flex flex-col gap-4"}>
        <Typography variant={"subtitle2"}>Caches</Typography>

        <SliderFormRow
          label={"Remove unused after"}
          description={"A cache entry nothing has read for this long is removed as the application starts."}
          value={policy.unusedDays}
          {...APP_CACHE_POLICY_LIMITS.unusedDays}
          format={(days: number) => (days === 1 ? "1 day" : `${days} days`)}
          onChange={(unusedDays: number) => setPolicy({ ...policy, unusedDays })}
        />

        <SliderFormRow
          label={"Size limit"}
          description={"Past it, the least recently used cache entries are removed first."}
          value={policy.sizeLimit}
          {...APP_CACHE_POLICY_LIMITS.sizeLimit}
          format={formatBytes}
          onChange={(sizeLimit: number) => setPolicy({ ...policy, sizeLimit })}
        />

        <div className={"flex items-center gap-4"}>
          <Button
            size={"small"}
            disabled={storageService.prune.isLoading}
            onClick={() => void storageService.pruneNow()}
          >
            Tidy now
          </Button>

          {pruned ? (
            <Typography className={"text-text-secondary"} variant={"caption"}>
              {describePrune(pruned)}
            </Typography>
          ) : null}
        </div>
      </div>

      <ConfirmDialog
        isOpen={Boolean(pending)}
        isDestructive={true}
        title={`Clear ${pending ? EDITOR_STORAGE_KINDS[pending.kind as EEditorStorageKind].label.toLowerCase() : "storage"}?`}
        description={
          pending
            ? `Removes ${describeFileCount(pending.files)}, ${formatBytes(pending.bytes)}. They are rebuilt when needed.`
            : ""
        }
        confirmLabel={"Clear"}
        onConfirm={onConfirmClear}
        onClose={() => setPending(null)}
      />
    </DetailSection>
  );
}
