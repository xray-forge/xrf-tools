import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { TranslationFile, TranslationProjectDescriptor } from "@xrf/ipc/types/xrf-translation";
import { Nullable } from "@xrf/types";
import { EditorFileHeader } from "@xrf/ui/editor/file-header";
import { EmptyState } from "@xrf/ui/layout/empty-state";
import { ReactElement, useCallback } from "react";

import { ITranslationCell } from "@/tools/translations-editor/lib/translation-cell";
import {
  ITranslationValidation,
  useTranslationValidation,
} from "@/tools/translations-editor/lib/use-translation-validation";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";
import { TranslationsTableService } from "@/tools/translations-editor/services/translations-table";

import { TranslationsFilesMenu } from "./TranslationsFilesMenu";
import { TranslationsLanguageBar } from "./TranslationsLanguageBar";
import { ITranslationRow, TranslationsTable } from "./TranslationsTable";

export function TranslationsTableView(): ReactElement {
  const translationsService: TranslationsService = useInjection(TranslationsService);
  const documentService: TranslationsDocumentService = useInjection(TranslationsDocumentService);
  const tableService: TranslationsTableService = useInjection(TranslationsTableService);

  const project: Nullable<TranslationProjectDescriptor> = translationsService.project.value;
  const { file: fileName, reference, target } = tableService;

  const { getErrorOf, validate }: ITranslationValidation = useTranslationValidation({
    language: target,
    validateText: (language: string, text: string) => translationsService.validateText(language, text),
  });

  const file: Nullable<TranslationFile> = fileName ? (project?.files[fileName] ?? null) : null;

  // Not memoised: the values come from observables, so a cache on props would keep rows from before the last edit.
  const rows: Array<ITranslationRow> =
    fileName && file
      ? Object.keys(file.entries).map((id: string): ITranslationRow => {
          const cell: ITranslationCell = { file: fileName, language: target, id };
          const text: Nullable<string> = documentService.getText(cell);

          return {
            id,
            reference: documentService.getText({ ...cell, language: reference }),
            target: text,
            isEdited: documentService.isEdited(cell),
            error: getErrorOf(text),
          };
        })
      : [];

  const onCommit = useCallback(
    (id: string, text: string) => {
      const cell: Nullable<ITranslationCell> = tableService.toTargetCell(id);

      if (!cell) {
        return;
      }

      documentService.edit(cell, text);

      // Asked at commit rather than at save, so a character the code page cannot hold is reported
      // where it was typed instead of at the end of a batch.
      validate(text);
    },
    [documentService, tableService, validate]
  );

  if (!project) {
    return <EmptyState title={"Nothing open"} description={"Open a translations directory to edit it."} />;
  }

  return (
    <div className={"flex h-full min-h-0 w-full"}>
      <div className={"w-70 shrink-0 border-r border-divider"}>
        <TranslationsFilesMenu
          files={project.files}
          changedFiles={documentService.changedFiles}
          selected={fileName}
          onSelect={tableService.showFile}
        />
      </div>

      <div className={"flex min-h-0 min-w-0 grow flex-col"}>
        {fileName ? (
          <EditorFileHeader
            data-testid={"translations-file-header"}
            name={fileName}
            caption={file ? `${formatCount(Object.keys(file.entries).length)} entries` : undefined}
            closeLabel={"Close file"}
            closeDescription={"Clear the selection and close this translation file"}
            onClose={tableService.closeFile}
          />
        ) : null}

        <div className={"flex min-h-0 min-w-0 grow flex-col gap-2 p-3"}>
          <TranslationsLanguageBar
            languages={project.languages}
            encodings={project.encodings}
            reference={reference}
            target={target}
            onReferenceChange={tableService.setReference}
            onTargetChange={tableService.setTarget}
          />

          {fileName && file ? (
            <TranslationsTable
              rows={rows}
              targetLanguage={target}
              isDisabled={!project.isEditable}
              selectedId={tableService.entry}
              revealed={tableService.revealed}
              onCommit={onCommit}
              onSelect={tableService.selectEntry}
            />
          ) : (
            <EmptyState title={"Select a file"} description={"Pick a translation file to see its entries."} />
          )}
        </div>
      </div>
    </div>
  );
}
