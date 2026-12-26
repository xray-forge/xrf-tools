import { useInjection } from "@wirestate/react";
import { TextureBumpFormatEntry, TextureDescription } from "@xrf/ipc/types/xrf-editor-textures";
import { EXrayExtension } from "@xrf/ipc/types/xrf-extension";
import { EGenerateBumpFormat, GenerateBumpFormat } from "@xrf/ipc/types/xrf-texture";
import { Nullable, Optional } from "@xrf/types";
import { Chip } from "@xrf/ui/badge";
import { Button } from "@xrf/ui/button";
import { EditorPanelEmpty, EditorPanelProperty, EditorPanelSection } from "@xrf/ui/editor/panel";
import { EditorPopoverChoiceRow, EditorPopoverNote, EditorPopoverSwitchRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement, useCallback, useState } from "react";

import { EToolId } from "@/core/routing/tool";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { IPathField, PathPanelRow, usePathField } from "@/core/ui/form";
import { DEFAULT_GLOSS_POWER, toBumpGloss } from "@/tools/textures-editor/lib/texture-bump-gloss";
import { TextureBumpService } from "@/tools/textures-editor/services/texture-bump";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { TextureDocumentService } from "@/tools/textures-editor/services/texture-document";

import { TextureGlossField } from "./TextureGlossField";

/**
 * File filter of the source images, for the formats the generator can decode.
 */
const IMAGE_FILTERS = [
  {
    extensions: [EXrayExtension.PNG, EXrayExtension.TGA, EXrayExtension.BMP, EXrayExtension.JPG, EXrayExtension.JPEG],
    name: "Image",
  },
];

/**
 * Panel that generates the texture's `_bump` and `_bump#` pair from a height map, as the SDK's generator does.
 *
 * Only the height map is required. The names of the pair are derived from the open texture.
 */
export function TextureBumpPanel({
  "data-testid": dataTestId = "texture-bump-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const descriptorService: TextureDescriptorService = useInjection(TextureDescriptorService);
  const documentService: TextureDocumentService = useInjection(TextureDocumentService);
  const bumpService: TextureBumpService = useInjection(TextureBumpService);

  const [glossConstant, setGlossConstant] = useState<number>(DEFAULT_GLOSS_POWER);
  const [isGlossFromHeight, setIsGlossFromHeight] = useState<boolean>(false);
  const [format, setFormat] = useState<GenerateBumpFormat>(EGenerateBumpFormat.BC3);

  const description: Nullable<TextureDescription> = selectionService.selected.value;
  const isRunning: boolean = bumpService.generate.isRunning;
  const formats: ReadonlyArray<TextureBumpFormatEntry> = descriptorService.vocabulary.value?.bumpFormats ?? [];
  const chosenFormat: Optional<TextureBumpFormatEntry> = formats.find((entry) => entry.format === format);

  const height: IPathField = usePathField({
    tool: EToolId.TEXTURES_EDITOR,
    filters: IMAGE_FILTERS,
    id: "bump-height",
    isDisabled: isRunning,
    title: "Select the height map",
  });

  const gloss: IPathField = usePathField({
    tool: EToolId.TEXTURES_EDITOR,
    filters: IMAGE_FILTERS,
    id: "bump-gloss",
    isDisabled: isRunning,
    title: "Select a gloss mask",
  });

  const normalMap: IPathField = usePathField({
    tool: EToolId.TEXTURES_EDITOR,
    filters: IMAGE_FILTERS,
    id: "bump-normal-map",
    isDisabled: isRunning,
    title: "Select an external normal map",
  });

  const onGenerate = useCallback(() => {
    // The panel has no form submit to store its paths as recent, so the run does.
    height.commit();
    normalMap.commit();

    if (!isGlossFromHeight) {
      gloss.commit();
    }

    void bumpService.run({
      format,
      gloss: toBumpGloss(isGlossFromHeight, gloss.value, glossConstant),
      height: height.value ?? "",
      normalMap: normalMap.value,
      // Taken from the descriptor, so the depth changes only when it is edited there.
      virtualHeight: documentService.form?.virtualHeight ?? null,
    });
  }, [
    bumpService,
    documentService.form?.virtualHeight,
    format,
    gloss,
    glossConstant,
    height,
    isGlossFromHeight,
    normalMap,
  ]);

  if (!description) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Bump"}>
        <EditorPanelEmpty label={"No texture selected. The generator for its bump pair shows here."} />
      </EditorPanel>
    );
  }

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Bump"}>
      {bumpService.destination === null ? (
        <EditorPopoverNote>
          This texture is served out of an archive, so there is nowhere beside it to write a pair.
        </EditorPopoverNote>
      ) : null}

      <EditorPanelSection title={"Writes"} caption={"Derived from the texture, not chosen"}>
        <EditorPanelProperty label={"Bump"} value={description.generatedBump.bump} isMonospace />
        <EditorPanelProperty label={"Companion"} value={description.generatedBump.companion} isMonospace />
      </EditorPanelSection>

      <EditorPanelSection title={"Sources"} caption={"The relief is required; everything else refines it"}>
        <PathPanelRow
          label={"Height map"}
          description={"Averaged across its colour channels, as the SDK does"}
          isDisabled={isRunning}
          field={height}
        />

        <EditorPopoverSwitchRow
          data-testid={"texture-bump-gloss-from-height"}
          label={"Gloss from the height map's alpha"}
          description={"Reads the gloss out of the height map's alpha channel, as the SDK's bump source carries it"}
          isChecked={isGlossFromHeight}
          isDisabled={isRunning}
          onChange={setIsGlossFromHeight}
        />

        {isGlossFromHeight ? null : (
          <PathPanelRow
            label={"Gloss mask"}
            description={"Optional. Without one, the level below is used everywhere"}
            isDisabled={isRunning}
            field={gloss}
          />
        )}

        {isGlossFromHeight || gloss.value ? null : (
          <TextureGlossField
            value={glossConstant}
            minimum={descriptorService.vocabulary.value?.minimumGlossPower ?? null}
            isDisabled={isRunning}
            onChange={setGlossConstant}
          />
        )}

        <PathPanelRow
          label={"Normal map"}
          description={"Optional. Replaces the normals the height implies, and must match its size"}
          isDisabled={isRunning}
          field={normalMap}
        />
      </EditorPanelSection>

      <EditorPanelSection title={"Generate"}>
        {formats.length > 0 ? (
          <EditorPopoverChoiceRow
            data-testid={"texture-bump-format"}
            label={"Format"}
            description={"Both halves are written in it, and the error plane is measured against it"}
            options={formats.map((entry) => ({ label: entry.label, value: entry.format }))}
            value={format}
            isDisabled={isRunning}
            onChange={setFormat}
          />
        ) : null}

        {chosenFormat ? (
          <Chip
            className={"mb-2"}
            size={"small"}
            variant={"outlined"}
            color={chosenFormat.isRefusedAnywhere ? "warning" : "default"}
            label={chosenFormat.supportSummary}
          />
        ) : null}

        {chosenFormat?.isRefusedAnywhere ? (
          <Alert data-testid={"texture-bump-format-warning"} className={"mb-2"} severity={"warning"}>
            A {chosenFormat.label} pair does not load on every renderer ({chosenFormat.supportSummary}). The descriptor
            cannot name it, so rebuilding the pair from the descriptor writes it as DXT5 again.
          </Alert>
        ) : null}

        <Stack direction={"row"} spacing={1}>
          <Button
            data-testid={"texture-bump-generate"}
            size={"small"}
            variant={"contained"}
            disabled={!bumpService.canGenerate || !height.isValid}
            onClick={onGenerate}
          >
            Generate pair
          </Button>

          {isRunning ? (
            <Button data-testid={"texture-bump-cancel"} size={"small"} onClick={bumpService.generate.cancel}>
              Stop
            </Button>
          ) : null}
        </Stack>

        <EditorPopoverNote className={"mt-2"}>
          Both halves are written at once, and the descriptor is pointed at them. Saving is still a separate act.
        </EditorPopoverNote>

        {bumpService.generate.error ? (
          <Alert className={"mt-2"} severity={"error"}>
            {bumpService.generate.error}
          </Alert>
        ) : null}
      </EditorPanelSection>
    </EditorPanel>
  );
}
