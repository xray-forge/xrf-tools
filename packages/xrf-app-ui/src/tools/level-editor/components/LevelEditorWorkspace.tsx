import { Nullable } from "@xrf/types";
import { EditorFileHeader } from "@xrf/ui/editor/file-header";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { InfoOutlinedIcon } from "@xrf/ui/icons/info-outlined";
import { TuneIcon } from "@xrf/ui/icons/tune";
import { WarningAmberIcon as WarningIcon } from "@xrf/ui/icons/warning-amber";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode } from "react";

import { LevelCameraAction } from "@/core/level/components/viewport/toolbar/view/LevelCameraAction";
import { EditorToolbar } from "@/core/shell/chrome/EditorToolbar";
import { useShellPanels } from "@/core/shell/contributions";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { LevelEditorFindingsPanel } from "@/tools/level-editor/components/panels/LevelEditorFindingsPanel";
import { LevelEditorInspectorPanel } from "@/tools/level-editor/components/panels/LevelEditorInspectorPanel";
import { LevelEditorOutlinerPanel } from "@/tools/level-editor/components/panels/LevelEditorOutlinerPanel";
import { LevelEditorScenePanel } from "@/tools/level-editor/components/panels/LevelEditorScenePanel";
import { LevelEditorBuildAction } from "@/tools/level-editor/components/toolbar/LevelEditorBuildAction";
import { LevelEditorShowAction } from "@/tools/level-editor/components/toolbar/LevelEditorShowAction";
import { LevelEditorViewport } from "@/tools/level-editor/components/viewport/LevelEditorViewport";
import { ELevelEditorPanelId } from "@/tools/level-editor/lib/panels/level-editor-panel-id";

interface ILevelEditorWorkspaceProps extends BaseComponentProps {
  /**
   * The open scene's name, heading the workspace. Its presence decides only the viewport's cover; what the viewport
   * draws is the render service's.
   */
  name?: Nullable<string>;
  /** The name of the scene being opened, heading the workspace until it is open. */
  pending?: Nullable<string>;
  isLoading?: boolean;
  /** Whether the open scene's sources changed since it was read. */
  isStale?: boolean;
  /** Why the last open failed, shown with `onRetry` while no scene is open. */
  error?: string;
  /** Draws the native viewport, for a surface with no GPU to give one - a test. */
  renderViewport?: (props: BaseComponentProps) => ReactNode;
  onRetry?: () => void;
  onBack?: () => void;
  onClose?: Nullable<() => void>;
}

/**
 * The level editor's chrome: toolbar, scene header, viewport, and the panel stripe.
 */
export function LevelEditorWorkspace({
  "data-testid": dataTestId = "level-editor-workspace",
  id = "level-editor-workspace",
  className,
  name = null,
  pending = null,
  isLoading = false,
  isStale = false,
  error,
  renderViewport,
  onRetry,
  onBack,
  onClose = null,
}: ILevelEditorWorkspaceProps): ReactElement {
  const isOpen: boolean = Boolean(name);
  const heading: Nullable<string> = name ?? pending;

  useShellPanels(
    (): Array<IShellPanel> => [
      {
        icon: <AccountTreeIcon />,
        id: ELevelEditorPanelId.OUTLINER,
        isOpenByDefault: true,
        label: "Outliner",
        render: () => <LevelEditorOutlinerPanel />,
        side: "left",
      },
      {
        icon: <TuneIcon />,
        id: ELevelEditorPanelId.INSPECTOR,
        isOpenByDefault: true,
        label: "Inspector",
        render: () => <LevelEditorInspectorPanel />,
      },
      {
        icon: <InfoOutlinedIcon />,
        id: ELevelEditorPanelId.SCENE,
        label: "Scene",
        render: () => <LevelEditorScenePanel />,
      },
      {
        icon: <WarningIcon />,
        id: ELevelEditorPanelId.PROBLEMS,
        label: "Problems",
        render: () => <LevelEditorFindingsPanel />,
      },
    ],
    []
  );

  return (
    <EditorLayout
      toolbar={
        <EditorToolbar
          onBack={onBack}
          actions={
            <>
              <LevelEditorShowAction />
              <LevelCameraAction />
              <LevelEditorBuildAction />
            </>
          }
        />
      }
    >
      <div className={"flex min-h-0 min-w-0 grow flex-col"}>
        {heading ? (
          <EditorFileHeader
            data-testid={"level-editor-file-header"}
            name={heading}
            caption={isStale ? "Changed since read" : undefined}
            closeLabel={"Close scene"}
            closeDescription={"Close this scene"}
            onClose={onClose ?? undefined}
          />
        ) : null}

        <div
          data-testid={dataTestId}
          id={id}
          className={cn("relative flex min-h-0 min-w-0 flex-1 overflow-hidden", className)}
        >
          <LevelEditorViewport
            isOpen={isOpen}
            isLoading={isLoading}
            error={isOpen ? undefined : error}
            renderViewport={renderViewport}
            onRetry={onRetry}
          />
        </div>
      </div>
    </EditorLayout>
  );
}
