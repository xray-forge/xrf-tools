import { useInjection } from "@wirestate/react";
import {
  TextureDescription,
  TextureDescriptorForm,
  TextureFlagEntry,
  TextureVocabulary,
} from "@xrf/ipc/types/xrf-editor-textures";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { EditorPanelEmpty, EditorPanelSection } from "@xrf/ui/editor/panel";
import {
  EditorPopoverNote,
  EditorPopoverNumberRow,
  EditorPopoverSwitchRow,
  EditorPopoverTextRow,
} from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { Alert } from "@xrf/ui/feedback";
import { Stack } from "@xrf/ui/layout/stack";
import { ReactElement, useCallback, useState } from "react";

import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureSaveAsDialog } from "@/tools/textures-editor/components/TextureSaveAsDialog";
import { hasTextureFlag, withTextureFlag } from "@/tools/textures-editor/lib/texture-descriptor-flags";
import { withTextureType } from "@/tools/textures-editor/lib/texture-type-change";
import { TextureEditorService } from "@/tools/textures-editor/services/texture-editor";
import { TextureSaveAsService } from "@/tools/textures-editor/services/texture-save-as";

import { TextureSelectField } from "./TextureSelectField";

/**
 * Flags that belong with the fields a person changes to change how a surface looks.
 *
 * Labelled by SDK identifier (`flHasAlpha`, not "Has alpha"), the name `.thm` authors and other tools use.
 */
const PRIMARY_FLAG_LABELS: ReadonlyArray<string> = ["flDiffuseDetail", "flBumpDetail", "flHasAlpha", "flBinaryAlpha"];

/**
 * The `.thm` as a form: what the engine reads above, what only the converter reads behind a disclosure.
 */
export function TextureDescriptorPanel({
  "data-testid": dataTestId = "texture-descriptor-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const editorService: TextureEditorService = useInjection(TextureEditorService);

  const saveAsService: TextureSaveAsService = useInjection(TextureSaveAsService);

  const [isSaveAsOpen, setIsSaveAsOpen] = useState<boolean>(false);

  const description: Nullable<TextureDescription> = selectionService.selected.value;
  const vocabulary: Nullable<TextureVocabulary> = editorService.vocabulary.value;
  const draft: Nullable<TextureDescriptorForm> = editorService.draft;

  const onEdit = useCallback((patch: Partial<TextureDescriptorForm>) => editorService.edit(patch), [editorService]);

  const onOpenSaveAs = useCallback(() => setIsSaveAsOpen(true), []);

  const onCloseSaveAs = useCallback(() => setIsSaveAsOpen(false), []);

  const onFlag = useCallback(
    (bit: number, isSet: boolean) =>
      editorService.edit({ flags: withTextureFlag(editorService.draft?.flags ?? 0, bit, isSet) }),
    [editorService]
  );

  if (!description || !draft || !vocabulary) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Descriptor"}>
        <EditorPanelEmpty
          label={
            description
              ? "Reading the descriptor vocabulary."
              : "No texture selected. Its .thm fields show here, and can be edited."
          }
        />
      </EditorPanel>
    );
  }

  const isAuthoring: boolean = !description.hasDescriptor;
  const primaryFlags: Array<TextureFlagEntry> = vocabulary.flags.filter((flag: TextureFlagEntry) =>
    PRIMARY_FLAG_LABELS.includes(flag.label)
  );

  return (
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"Descriptor"}>
      {description.targets === null ? (
        <EditorPopoverNote>
          This texture is served out of an archive, so there is no file to write. Fields can be read, not saved.
        </EditorPopoverNote>
      ) : null}

      {isAuthoring ? (
        <EditorPopoverNote>
          No .thm sits beside this texture. Saving writes one, starting from the defaults the SDK begins a new
          descriptor at.
        </EditorPopoverNote>
      ) : null}

      <EditorPanelSection title={"Primary"} caption={"What the engine reads at load time"}>
        <TextureSelectField
          data-testid={"texture-field-texture-type"}
          label={"Texture type"}
          entries={vocabulary.textureTypes}
          value={draft.textureType}
          description={
            "LoadTHM skips a cube or bump map's descriptor whole; choosing a type applies the SDK's defaults"
          }
          onChange={(textureType: number) => onEdit(withTextureType(draft, textureType, vocabulary.typeChanges))}
        />

        <TextureSelectField
          data-testid={"texture-field-bump-mode"}
          label={"Bump mode"}
          entries={vocabulary.bumpModes}
          value={draft.bumpMode}
          onChange={(bumpMode: number) => onEdit({ bumpMode })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-bump-name"}
          label={"Bump texture"}
          value={draft.bumpName}
          description={"Taken verbatim; there is no _bump naming convention behind it"}
          onChange={(bumpName: string) => onEdit({ bumpName })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-detail-name"}
          label={"Detail texture"}
          value={draft.detailName}
          onChange={(detailName: string) => onEdit({ detailName })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-detail-scale"}
          label={"Detail scale"}
          value={draft.detailScale}
          onChange={(detailScale: number) => onEdit({ detailScale })}
        />

        <div className={"mt-1 flex flex-col"}>
          {primaryFlags.map((flag: TextureFlagEntry) => (
            <EditorPopoverSwitchRow
              key={flag.bit}
              data-testid={`texture-flag-${flag.label}`}
              label={flag.label}
              isChecked={hasTextureFlag(draft.flags, flag.bit)}
              onChange={(isSet: boolean) => onFlag(flag.bit, isSet)}
            />
          ))}
        </div>
      </EditorPanelSection>

      <EditorPanelSection
        title={"Authoring metadata"}
        caption={"Read by the converter that built the file, and by nothing at runtime"}
      >
        <TextureSelectField
          data-testid={"texture-field-format"}
          label={"Format"}
          entries={vocabulary.formats}
          value={draft.format}
          onChange={(format: number) => onEdit({ format })}
        />

        <TextureSelectField
          data-testid={"texture-field-mip-filter"}
          label={"Mip filter"}
          entries={vocabulary.mipFilters}
          value={draft.mipFilter}
          onChange={(mipFilter: number) => onEdit({ mipFilter })}
        />

        <TextureSelectField
          data-testid={"texture-field-material"}
          label={"Material"}
          entries={vocabulary.materials}
          value={draft.material}
          description={"Reaches the renderer through the descriptor manager, unlike the rest of this group"}
          onChange={(material: number) => onEdit({ material })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-material-weight"}
          label={"Material weight"}
          value={draft.materialWeight}
          onChange={(materialWeight: number) => onEdit({ materialWeight })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-virtual-height"}
          label={"Virtual height"}
          value={draft.virtualHeight}
          description={"Not read at runtime; the bump generator reads it"}
          onChange={(virtualHeight: number) => onEdit({ virtualHeight })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-ext-normal-map"}
          label={"Normal map"}
          value={draft.extNormalMapName}
          description={"The external normal map the SDK names, in place of one generated from the bump"}
          onChange={(extNormalMapName: string) => onEdit({ extNormalMapName })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-fade-delay"}
          label={"Fade delay"}
          value={draft.fadeDelay}
          onChange={(fadeDelay: number) => onEdit({ fadeDelay })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-width"}
          label={"Width"}
          value={draft.width}
          description={"From the DDS header; the descriptor's own copy is refreshed on save"}
          isReadOnly
        />

        <EditorPopoverNumberRow data-testid={"texture-field-height"} label={"Height"} value={draft.height} isReadOnly />

        <div className={"mt-1 flex flex-col"}>
          {vocabulary.flags
            .filter((flag: TextureFlagEntry) => !PRIMARY_FLAG_LABELS.includes(flag.label))
            .map((flag: TextureFlagEntry) => (
              <EditorPopoverSwitchRow
                key={flag.bit}
                data-testid={`texture-flag-${flag.label}`}
                label={flag.label}
                isChecked={hasTextureFlag(draft.flags, flag.bit)}
                onChange={(isSet: boolean) => onFlag(flag.bit, isSet)}
              />
            ))}
        </div>
      </EditorPanelSection>

      <EditorPanelSection title={"Changes"}>
        <Stack direction={"row"} spacing={1}>
          <Button
            data-testid={"texture-descriptor-save"}
            size={"small"}
            variant={"contained"}
            disabled={!editorService.canSave}
            onClick={() => void editorService.commit()}
          >
            Save
          </Button>

          <Button
            data-testid={"texture-descriptor-save-as"}
            size={"small"}
            variant={"outlined"}
            disabled={!saveAsService.canSaveAs || editorService.save.isRunning}
            onClick={onOpenSaveAs}
          >
            Save as…
          </Button>

          <Button
            data-testid={"texture-descriptor-discard"}
            size={"small"}
            variant={"outlined"}
            disabled={!editorService.isDirty || editorService.save.isRunning}
            onClick={editorService.discard}
          >
            Discard
          </Button>
        </Stack>

        {editorService.save.error ? (
          <Alert className={"mt-2"} severity={"error"}>
            {editorService.save.error}
          </Alert>
        ) : null}
      </EditorPanelSection>

      <TextureSaveAsDialog isOpen={isSaveAsOpen} onClose={onCloseSaveAs} />
    </EditorPanel>
  );
}
