import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { EditorIconAction } from "@xrf/ui/editor/icon-action";
import { SaveIcon } from "@xrf/ui/icons/save";
import { ReactElement, useCallback } from "react";

import { WrittenDocument } from "@/core/editing";
import {
  TranslationsDocumentService,
  TTranslationsSource,
} from "@/tools/translations-editor/services/translations-document";
import { TranslationsSaveService } from "@/tools/translations-editor/services/translations-save";

export function TranslationsEditorActions(): ReactElement {
  const documentService: TranslationsDocumentService = useInjection(TranslationsDocumentService);
  const saveService: TranslationsSaveService = useInjection(TranslationsSaveService);

  const document: WrittenDocument<TTranslationsSource> = saveService.published;
  const changedCount: number = documentService.changedFiles.length;

  const onSave = useCallback(() => void saveService.save(), [saveService]);

  return (
    <EditorIconAction
      label={"Save translations"}
      description={
        changedCount
          ? `Write ${formatCount(changedCount)} changed ${changedCount === 1 ? "file" : "files"}`
          : "Nothing to save"
      }
      icon={<SaveIcon />}
      isDisabled={!document.canSave}
      onClick={onSave}
    />
  );
}
