import { IContainerDefinition } from "@/lib/container/container-definition";
import { TranslationsService } from "@/tools/translations-editor/services/translations";
import { TranslationsDocumentService } from "@/tools/translations-editor/services/translations-document";
import { TranslationsSaveService } from "@/tools/translations-editor/services/translations-save";
import { TranslationsTableService } from "@/tools/translations-editor/services/translations-table";

export { TranslationsEditorTool as Component } from "./TranslationsEditorTool";

export const container: IContainerDefinition = {
  bindings: [TranslationsService, TranslationsDocumentService, TranslationsSaveService, TranslationsTableService],
};
