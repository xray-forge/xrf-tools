import { TextureVocabularyEntry } from "@xrf/ipc/types/xrf-editor-textures";
import { EditorPopoverSelectRow } from "@xrf/ui/editor/popover-row";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { MenuItem } from "@xrf/ui/menu";
import { ReactElement } from "react";

import { toVocabularyOptions } from "@/tools/textures-editor/lib/texture-vocabulary";

interface ITextureSelectFieldProps extends BaseComponentProps {
  label: string;
  /** Values the SDK names for this field. */
  entries: ReadonlyArray<TextureVocabularyEntry>;
  value: number;
  /** Meaning of the field, shown on hovering its label. */
  description?: string;
  onChange: (value: number) => void;
}

/**
 * Select of an enumerated descriptor field, with the SDK's values and the stored one if the SDK does not name it.
 */
export function TextureSelectField({
  "data-testid": dataTestId = "texture-select-field",
  id,
  className,
  label,
  entries,
  value,
  description,
  onChange,
}: ITextureSelectFieldProps): ReactElement {
  return (
    <EditorPopoverSelectRow<string>
      data-testid={dataTestId}
      id={id}
      className={className}
      label={label}
      description={description}
      value={String(value)}
      onChange={(selected: string) => onChange(Number(selected))}
    >
      {toVocabularyOptions(entries, value).map((entry: TextureVocabularyEntry) => (
        <MenuItem key={entry.value} value={String(entry.value)}>
          {entry.label}
        </MenuItem>
      ))}
    </EditorPopoverSelectRow>
  );
}
