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
import { cn } from "@xrf/ui/theme";
import { ReactElement, useCallback, useState } from "react";

import { EditedDocument } from "@/core/editing";
import { EditorPanel } from "@/core/shell/chrome/EditorPanel";
import { TextureSelectionService } from "@/core/textures/services/texture-selection";
import { TextureSaveAsDialog } from "@/tools/textures-editor/components/TextureSaveAsDialog";
import { hasTextureFlag, withTextureFlag } from "@/tools/textures-editor/lib/texture-descriptor-flags";
import { withTextureType } from "@/tools/textures-editor/lib/texture-type-change";
import { TextureDescriptorService } from "@/tools/textures-editor/services/texture-descriptor";
import { ITextureSource, TextureDocumentService } from "@/tools/textures-editor/services/texture-document";
import { TextureSaveService } from "@/tools/textures-editor/services/texture-save";
import { TextureSaveAsService } from "@/tools/textures-editor/services/texture-save-as";

import { TextureSelectField } from "./TextureSelectField";
import { IRevealedFieldProps, useRevealedFields } from "./use-revealed-fields";

/**
 * Flags shown among the primary fields, since they change how a surface looks.
 *
 * They are labelled by SDK identifier, such as `flHasAlpha`, the name `.thm` authors and other tools use.
 */
const PRIMARY_FLAG_LABELS: ReadonlyArray<string> = ["flDiffuseDetail", "flBumpDetail", "flHasAlpha", "flBinaryAlpha"];

/**
 * Panel that edits the `.thm` descriptor: the fields the engine reads, then those only the converter reads.
 */
export function TextureDescriptorPanel({
  "data-testid": dataTestId = "texture-descriptor-panel",
  id,
  className,
}: BaseComponentProps): ReactElement {
  const selectionService: TextureSelectionService = useInjection(TextureSelectionService);
  const descriptorService: TextureDescriptorService = useInjection(TextureDescriptorService);
  const documentService: TextureDocumentService = useInjection(TextureDocumentService);
  const saveService: TextureSaveService = useInjection(TextureSaveService);
  const saveAsService: TextureSaveAsService = useInjection(TextureSaveAsService);

  const reveal: (key: keyof TextureDescriptorForm) => IRevealedFieldProps = useRevealedFields(
    descriptorService.revealed
  );

  const [isSaveAsOpen, setIsSaveAsOpen] = useState<boolean>(false);

  const description: Nullable<TextureDescription> = selectionService.selected.value;
  const vocabulary: Nullable<TextureVocabulary> = descriptorService.vocabulary.value;
  const form: Nullable<TextureDescriptorForm> = documentService.form;
  const edited: EditedDocument<ITextureSource> = documentService.document;

  const onEdit = useCallback(
    (label: string, patch: Partial<TextureDescriptorForm>) => descriptorService.edit(label, patch),
    [descriptorService]
  );

  const onOpenSaveAs = useCallback(() => setIsSaveAsOpen(true), []);

  const onCloseSaveAs = useCallback(() => setIsSaveAsOpen(false), []);

  const onFlag = useCallback(
    (label: string, bit: number, isSet: boolean) =>
      descriptorService.edit(label, { flags: withTextureFlag(documentService.form?.flags ?? 0, bit, isSet) }),
    [descriptorService, documentService]
  );

  const onSave = useCallback(() => void saveService.save(), [saveService]);

  if (!description || !form || !vocabulary) {
    return (
      <EditorPanel data-testid={dataTestId} id={id} className={className} title={"X-Ray descriptor"}>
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
    <EditorPanel data-testid={dataTestId} id={id} className={className} title={"X-Ray descriptor"}>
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
          {...reveal("textureType")}
          label={"Texture type"}
          entries={vocabulary.textureTypes}
          value={form.textureType}
          description={
            "LoadTHM skips a cube or bump map's descriptor whole; choosing a type applies the SDK's defaults"
          }
          onChange={(textureType: number) =>
            onEdit("Texture type", withTextureType(form, textureType, vocabulary.typeChanges))
          }
        />

        <TextureSelectField
          data-testid={"texture-field-bump-mode"}
          {...reveal("bumpMode")}
          label={"Bump mode"}
          entries={vocabulary.bumpModes}
          value={form.bumpMode}
          onChange={(bumpMode: number) => onEdit("Bump mode", { bumpMode })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-bump-name"}
          {...reveal("bumpName")}
          label={"Bump texture"}
          value={form.bumpName}
          description={"Taken verbatim; there is no _bump naming convention behind it"}
          onChange={(bumpName: string) => onEdit("Bump texture", { bumpName })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-detail-name"}
          {...reveal("detailName")}
          label={"Detail texture"}
          value={form.detailName}
          onChange={(detailName: string) => onEdit("Detail texture", { detailName })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-detail-scale"}
          {...reveal("detailScale")}
          label={"Detail scale"}
          value={form.detailScale}
          onChange={(detailScale: number) => onEdit("Detail scale", { detailScale })}
        />

        <div id={reveal("flags").id} className={cn("mt-1 flex flex-col", reveal("flags").className)}>
          {primaryFlags.map((flag: TextureFlagEntry) => (
            <EditorPopoverSwitchRow
              key={flag.bit}
              data-testid={`texture-flag-${flag.label}`}
              label={flag.label}
              isChecked={hasTextureFlag(form.flags, flag.bit)}
              onChange={(isSet: boolean) => onFlag(flag.label, flag.bit, isSet)}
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
          {...reveal("format")}
          label={"Format"}
          entries={vocabulary.formats}
          value={form.format}
          onChange={(format: number) => onEdit("Format", { format })}
        />

        <TextureSelectField
          data-testid={"texture-field-mip-filter"}
          {...reveal("mipFilter")}
          label={"Mip filter"}
          entries={vocabulary.mipFilters}
          value={form.mipFilter}
          onChange={(mipFilter: number) => onEdit("Mip filter", { mipFilter })}
        />

        <TextureSelectField
          data-testid={"texture-field-material"}
          {...reveal("material")}
          label={"Material"}
          entries={vocabulary.materials}
          value={form.material}
          description={"Reaches the renderer through the descriptor manager, unlike the rest of this group"}
          onChange={(material: number) => onEdit("Material", { material })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-material-weight"}
          {...reveal("materialWeight")}
          label={"Material weight"}
          value={form.materialWeight}
          onChange={(materialWeight: number) => onEdit("Material weight", { materialWeight })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-virtual-height"}
          {...reveal("virtualHeight")}
          label={"Virtual height"}
          value={form.virtualHeight}
          description={"Not read at runtime; the bump generator reads it"}
          onChange={(virtualHeight: number) => onEdit("Virtual height", { virtualHeight })}
        />

        <EditorPopoverTextRow
          data-testid={"texture-field-ext-normal-map"}
          {...reveal("extNormalMapName")}
          label={"Normal map"}
          value={form.extNormalMapName}
          description={"The external normal map the SDK names, in place of one generated from the bump"}
          onChange={(extNormalMapName: string) => onEdit("Normal map", { extNormalMapName })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-fade-delay"}
          {...reveal("fadeDelay")}
          label={"Fade delay"}
          value={form.fadeDelay}
          onChange={(fadeDelay: number) => onEdit("Fade delay", { fadeDelay })}
        />

        <EditorPopoverNumberRow
          data-testid={"texture-field-width"}
          label={"Width"}
          value={form.width}
          description={"From the DDS header; the descriptor's own copy is refreshed on save"}
          isReadOnly
        />

        <EditorPopoverNumberRow data-testid={"texture-field-height"} label={"Height"} value={form.height} isReadOnly />

        <div className={cn("mt-1 flex flex-col", reveal("flags").className)}>
          {vocabulary.flags
            .filter((flag: TextureFlagEntry) => !PRIMARY_FLAG_LABELS.includes(flag.label))
            .map((flag: TextureFlagEntry) => (
              <EditorPopoverSwitchRow
                key={flag.bit}
                data-testid={`texture-flag-${flag.label}`}
                label={flag.label}
                isChecked={hasTextureFlag(form.flags, flag.bit)}
                onChange={(isSet: boolean) => onFlag(flag.label, flag.bit, isSet)}
              />
            ))}
        </div>
      </EditorPanelSection>

      <EditorPanelSection title={"Changes"}>
        <div className={"flex flex-wrap gap-2"}>
          <Button
            data-testid={"texture-descriptor-save"}
            size={"small"}
            variant={"contained"}
            disabled={!saveService.published.canSave}
            onClick={onSave}
          >
            Save
          </Button>

          <Button
            data-testid={"texture-descriptor-save-as"}
            size={"small"}
            variant={"outlined"}
            disabled={!saveAsService.canSaveAs || edited.isSaving}
            onClick={onOpenSaveAs}
          >
            Save as…
          </Button>

          <Button
            data-testid={"texture-descriptor-discard"}
            size={"small"}
            variant={"outlined"}
            disabled={edited.unsavedCount === 0 || edited.isSaving}
            onClick={edited.discard}
          >
            Discard
          </Button>
        </div>

        {saveService.saving.error ? (
          <Alert className={"mt-2"} severity={"error"}>
            {saveService.saving.error}
          </Alert>
        ) : null}
      </EditorPanelSection>

      <TextureSaveAsDialog isOpen={isSaveAsOpen} onClose={onCloseSaveAs} />
    </EditorPanel>
  );
}
