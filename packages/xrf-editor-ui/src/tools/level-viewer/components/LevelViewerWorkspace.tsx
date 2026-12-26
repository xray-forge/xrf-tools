import { useInjection } from "@wirestate/react";
import { Nullable, Optional } from "@xrf/types";
import { EditorFileHeader } from "@xrf/ui/editor/file-header";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { InfoOutlinedIcon } from "@xrf/ui/icons/info-outlined";
import { LayersIcon } from "@xrf/ui/icons/layers";
import { SpeedIcon } from "@xrf/ui/icons/speed";
import { TuneIcon } from "@xrf/ui/icons/tune";
import { VolumeUpIcon } from "@xrf/ui/icons/volume-up";
import { WarningAmberIcon as WarningIcon } from "@xrf/ui/icons/warning-amber";
import { WbCloudyIcon } from "@xrf/ui/icons/wb-cloudy";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { ILevelViewportProps, LevelViewport } from "@/core/level/components/viewport/LevelViewport";
import { LevelViewportCover } from "@/core/level/components/viewport/LevelViewportCover";
import { LevelViewportGoTo } from "@/core/level/components/viewport/LevelViewportGoTo";
import { LevelViewportPick } from "@/core/level/components/viewport/LevelViewportPick";
import { ILevelViewOptions } from "@/core/level/lib/view/level-view-options";
import { LevelViewService } from "@/core/level/services/level-view";
import { LevelViewportService } from "@/core/level/services/level-viewport";
import { useShellPanels } from "@/core/shell/contributions";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { LevelViewerCaptureCover } from "@/tools/level-viewer/components/capture/LevelViewerCaptureCover";
import { LevelViewerCaptureDialogHost } from "@/tools/level-viewer/components/capture/LevelViewerCaptureDialogHost";
import { LevelViewerToolbar } from "@/tools/level-viewer/components/LevelViewerToolbar";
import { LevelViewerActionsMenu } from "@/tools/level-viewer/components/menus/LevelViewerActionsMenu";
import { LevelViewerViewMenu } from "@/tools/level-viewer/components/menus/LevelViewerViewMenu";
import { LevelFindingsPanel } from "@/tools/level-viewer/components/panels/LevelFindingsPanel";
import { LevelHeaderPanel } from "@/tools/level-viewer/components/panels/LevelHeaderPanel";
import { LevelInspectorPanel } from "@/tools/level-viewer/components/panels/LevelInspectorPanel";
import { LevelOutlinerPanel } from "@/tools/level-viewer/components/panels/LevelOutlinerPanel";
import { LevelRendererPanel } from "@/tools/level-viewer/components/panels/LevelRendererPanel";
import { LevelSoundPanel } from "@/tools/level-viewer/components/panels/LevelSoundPanel";
import { LevelSurfacesPanel } from "@/tools/level-viewer/components/panels/LevelSurfacesPanel";
import { LevelWeatherPanel } from "@/tools/level-viewer/components/panels/LevelWeatherPanel";
import { LevelViewerRecordingStatus } from "@/tools/level-viewer/components/recording/LevelViewerRecordingStatus";
import { LevelViewerRecordingToast } from "@/tools/level-viewer/components/recording/LevelViewerRecordingToast";
import { LevelViewerScreenshotDialogHost } from "@/tools/level-viewer/components/screenshot/LevelViewerScreenshotDialogHost";
import { LevelViewerScreenshotToast } from "@/tools/level-viewer/components/screenshot/LevelViewerScreenshotToast";
import { LevelViewerSnapshotActions } from "@/tools/level-viewer/components/snapshot/LevelViewerSnapshotActions";
import { LevelViewportCoordinates } from "@/tools/level-viewer/components/viewport/LevelViewportCoordinates";
import { LevelViewportEmpty } from "@/tools/level-viewer/components/viewport/LevelViewportEmpty";
import { LevelViewportMetrics } from "@/tools/level-viewer/components/viewport/LevelViewportMetrics";
import { LevelViewportSpot } from "@/tools/level-viewer/components/viewport/LevelViewportSpot";
import { ELevelViewerPanelId } from "@/tools/level-viewer/lib/panels/level-viewer-panel-id";
import { LevelViewerCaptureService } from "@/tools/level-viewer/services/level-viewer-capture";

interface ILevelViewerWorkspaceProps extends BaseComponentProps {
  /** Name of the open level, shown in the header; the overlays need it. */
  name?: Nullable<string>;
  /**
   * Name of the level being opened, shown in the header until it is open.
   *
   * Showing the header early keeps the viewport from shrinking on open, which would resize every render target.
   */
  pending?: Nullable<string>;
  /** Whether the level is being opened, before its sectors are read. */
  isLoading?: boolean;
  /** Reason the last open failed, shown with `onRetry` while no level is open. */
  error?: string;
  /** Replaces the native viewport where there is no GPU, as in tests. */
  renderViewport?: (props: ILevelViewportProps) => ReactNode;
  onRetry?: () => void;
  onBack?: () => void;
  onDeselect?: Nullable<() => void>;
}

/**
 * Layout of the level viewer: menus, toolbar, viewport with its overlays, and side panels.
 */
export function LevelViewerWorkspace({
  "data-testid": dataTestId = "level-viewer-workspace",
  id = "level-viewer-workspace",
  className,
  name = null,
  pending = null,
  isLoading = false,
  error,
  renderViewport,
  onRetry,
  onBack,
  onDeselect = null,
}: ILevelViewerWorkspaceProps): ReactElement {
  const viewService: LevelViewService = useInjection(LevelViewService);
  const viewportService: LevelViewportService = useInjection(LevelViewportService);
  const captureService: LevelViewerCaptureService = useInjection(LevelViewerCaptureService);

  const viewOptions: ILevelViewOptions = viewService.options;
  // The go-to field replaces the camera readout in its corner.
  const isGoingTo: boolean = viewportService.isGoingTo;

  // Hidden during a map capture, since drawing it would cost more of each frame than the capture.
  const viewport: Optional<string> = captureService.isCapturing ? "hidden" : undefined;

  const isOpen: boolean = Boolean(name);
  const heading: Nullable<string> = name ?? pending;

  useShellPanels(
    (): Array<IShellPanel> => [
      {
        icon: <WbCloudyIcon />,
        id: ELevelViewerPanelId.WEATHER,
        isOpenByDefault: true,
        label: "Weather",
        render: () => <LevelWeatherPanel />,
        side: "left",
      },
      {
        icon: <VolumeUpIcon />,
        id: ELevelViewerPanelId.SOUND,
        label: "Sound",
        render: () => <LevelSoundPanel />,
        side: "left",
      },
      {
        icon: <AccountTreeIcon />,
        id: ELevelViewerPanelId.OUTLINER,
        label: "Outliner",
        render: () => <LevelOutlinerPanel />,
        side: "left",
      },
      {
        icon: <TuneIcon />,
        id: ELevelViewerPanelId.INSPECTOR,
        label: "Inspector",
        render: () => <LevelInspectorPanel />,
      },
      {
        icon: <InfoOutlinedIcon />,
        id: ELevelViewerPanelId.LEVEL,
        isOpenByDefault: true,
        label: "Level",
        render: () => <LevelHeaderPanel />,
      },
      {
        icon: <SpeedIcon />,
        id: ELevelViewerPanelId.RENDERER,
        label: "Renderer",
        render: () => <LevelRendererPanel />,
      },
      {
        icon: <LayersIcon />,
        id: ELevelViewerPanelId.SURFACES,
        label: "Surfaces",
        render: () => <LevelSurfacesPanel />,
        side: "left",
      },
      {
        icon: <WarningIcon />,
        id: ELevelViewerPanelId.PROBLEMS,
        label: "Problems",
        render: () => <LevelFindingsPanel />,
      },
    ],
    []
  );

  return (
    <EditorLayout toolbar={<LevelViewerToolbar onBack={onBack} />}>
      <LevelViewerViewMenu />
      <LevelViewerActionsMenu />
      <LevelViewerSnapshotActions />
      <LevelViewerScreenshotDialogHost />
      <LevelViewerRecordingStatus />
      <LevelViewerCaptureDialogHost />

      <div className={"flex min-h-0 min-w-0 grow flex-col"}>
        {heading ? (
          <EditorFileHeader
            data-testid={"level-file-header"}
            name={heading}
            closeLabel={"Close level"}
            closeDescription={"Clear the selection and close this level"}
            onClose={onDeselect ?? undefined}
          />
        ) : null}

        <div
          data-testid={dataTestId}
          id={id}
          className={cn("relative flex min-h-0 min-w-0 flex-1 overflow-hidden", className)}
        >
          {renderViewport ? renderViewport({ className: viewport }) : <LevelViewport className={viewport} />}

          {isOpen && viewOptions.isStatsVisible ? (
            <>
              <LevelViewportMetrics />
              {isGoingTo ? null : <LevelViewportCoordinates />}
            </>
          ) : null}

          {isOpen && isGoingTo ? <LevelViewportGoTo /> : null}

          {isOpen && viewOptions.isMetered ? <LevelViewportSpot /> : null}

          {isOpen ? <LevelViewportPick /> : null}

          {isOpen ? <LevelViewerScreenshotToast /> : null}

          {isOpen ? <LevelViewerRecordingToast /> : null}

          {isOpen ? <LevelViewerCaptureCover /> : null}

          {!isOpen && !isLoading ? <LevelViewportEmpty error={error} onRetry={onRetry} /> : null}

          {isOpen || isLoading ? <LevelViewportCover isLoading={isLoading} /> : null}
        </div>
      </div>
    </EditorLayout>
  );
}
