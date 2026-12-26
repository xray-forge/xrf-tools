import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { EditorFileHeader } from "@xrf/ui/editor/file-header";
import { EditorLayout } from "@xrf/ui/editor/layout";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { AccountTreeIcon } from "@xrf/ui/icons/account-tree";
import { DelayedProgress } from "@xrf/ui/layout/delayed-progress";
import { cn } from "@xrf/ui/theme";
import { ReactElement, ReactNode, useMemo } from "react";

import { isAlphaRenderSurfaceDraw } from "@/core/render/lib/surface/render-surface-draw";
import { useShellPanels, useShellStatus } from "@/core/shell/contributions";
import { IShellPanel } from "@/core/shell/panels/shell-panel";
import { VisualPreviewEmpty } from "@/core/visuals/components/preview/VisualPreviewEmpty";
import { VisualPreviewToolbar } from "@/core/visuals/components/preview/VisualPreviewToolbar";
import { VisualPreviewViewport } from "@/core/visuals/components/preview/VisualPreviewViewport";
import { IVisualRenderSource, VISUAL_RENDER_SOURCE } from "@/core/visuals/lib/render";
import { countVisualTriangles, IVisualModelViews } from "@/core/visuals/lib/visual-views";
import { VisualViewService } from "@/core/visuals/services/visual-view";

interface IVisualPreviewLayoutProps extends BaseComponentProps {
  /** Toolbar subtitle, usually the source of the model. */
  subtitle?: ReactNode;
  /** Name of the open visual. The file header shows only when it is given. */
  name?: Nullable<string>;
  /** Browser tree shown as a left panel; absent when a single visual is open. */
  tree?: ReactNode;
  /** Panels of the tool for the right stripe. */
  panels?: Array<IShellPanel>;
  /** Overlay shown over the viewport instead of the camera controls. */
  overlay?: ReactNode;
  /** Reason the view options are disabled, while the tool shows the model in another form. */
  unavailableReason?: string;
  /** Content below the viewport, at its own height. */
  footer?: ReactNode;
  /** Whether a model is loading, shown over the viewport. */
  isLoading?: boolean;
  /** Error of the last open, shown when there is no model. */
  error?: string;
  /** Repeats the failed open; absent when the tool cannot. */
  onRetry?: () => void;
  /** Returns to the picker; absent when the tool cannot choose another visual. */
  onBack?: () => void;
  /** Browses the folder of a single open model; absent while already browsing. */
  onBrowse?: () => void;
  /** Closes the visual but not the session. The file header shows its close action only when this is given. */
  onDeselect?: Nullable<() => void>;
}

/**
 * Preview page of a visual: the toolbar, the file header, the viewport, the panels and a footer.
 */
export function VisualPreviewLayout({
  "data-testid": dataTestId = "visual-preview-layout",
  id = "visual-preview-layout",
  className,
  subtitle,
  name = null,
  tree,
  panels,
  overlay,
  unavailableReason,
  footer,
  isLoading = false,
  error,
  onRetry,
  onBack,
  onBrowse,
  onDeselect = null,
}: IVisualPreviewLayoutProps): ReactElement {
  const viewService: VisualViewService = useInjection(VisualViewService);
  const source: IVisualRenderSource = useInjection(VISUAL_RENDER_SOURCE);

  const model: Nullable<IVisualModelViews> = source.model;
  const triangleCount: number = model ? countVisualTriangles(model, viewService.detail) : 0;
  const hasDetailLevels: boolean = (model?.levelCount ?? 1) > 1;
  const hasSkeleton: boolean = Boolean(model?.hasSkeleton);
  // A dummy pair counts too, because it is shaded.
  const hasBump: boolean = Boolean(model && source.hasBump);
  const hasAlpha: boolean = Boolean(model?.submeshes.some((submesh) => isAlphaRenderSurfaceDraw(submesh.surface)));

  const status: Array<string> = useMemo(() => {
    if (isLoading) {
      return ["Loading visual"];
    }

    return model
      ? [`${model.submeshes.length} submeshes`, `${model.vertexCount} vertices`, `${triangleCount} triangles`]
      : ["No visual open"];
  }, [isLoading, model, triangleCount]);

  useShellPanels(() => {
    const stripe: Array<IShellPanel> = panels ? [...panels] : [];

    return tree
      ? [
          {
            icon: <AccountTreeIcon />,
            id: "project",
            isOpenByDefault: true,
            label: "Project",
            render: () => tree,
            side: "left",
          },
          ...stripe,
        ]
      : stripe;
  }, [tree, panels]);

  useShellStatus(status);

  return (
    <EditorLayout
      toolbar={
        <VisualPreviewToolbar
          hasDetailLevels={hasDetailLevels}
          hasSkeleton={hasSkeleton}
          hasBump={hasBump}
          hasAlpha={hasAlpha}
          subtitle={subtitle}
          options={viewService.options}
          lighting={viewService.lighting}
          detail={viewService.detail}
          unavailableReason={unavailableReason}
          onChangeOptions={viewService.setOptions}
          onChangeLighting={viewService.setLighting}
          onChangeDetail={viewService.setDetail}
          onBack={onBack}
          onBrowse={onBrowse}
        />
      }
      footer={footer}
    >
      <div className={"flex min-h-0 min-w-0 grow flex-col"}>
        {name ? (
          <EditorFileHeader
            data-testid={"visual-file-header"}
            name={name}
            closeLabel={"Close visual"}
            closeDescription={"Clear the selection and close this visual"}
            onClose={onDeselect ?? undefined}
          />
        ) : null}

        <div
          data-testid={dataTestId}
          id={id}
          className={cn("relative flex min-h-0 min-w-0 flex-1 overflow-hidden", className)}
        >
          <VisualPreviewViewport overlay={overlay} />

          {!model && !isLoading ? <VisualPreviewEmpty error={error} onRetry={onRetry} /> : null}

          {isLoading ? (
            <div className={"pointer-events-none absolute inset-0 flex items-center justify-center"}>
              <DelayedProgress isOnViewport={true} label={"Loading visual…"} />
            </div>
          ) : null}
        </div>
      </div>
    </EditorLayout>
  );
}
