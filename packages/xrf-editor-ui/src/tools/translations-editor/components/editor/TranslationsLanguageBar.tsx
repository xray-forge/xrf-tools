import { BaseComponentProps } from "@xrf/ui/element-types";
import { TextField } from "@xrf/ui/input";
import { MenuItem } from "@xrf/ui/menu";
import { cn } from "@xrf/ui/theme";
import { Typography } from "@xrf/ui/typography";
import { ReactElement } from "react";

function describe(language: string, encodings: Record<string, string>): string {
  return encodings[language] ? `${language} · ${encodings[language]}` : language;
}

export interface ITranslationsLanguageBarProps extends BaseComponentProps {
  languages: ReadonlyArray<string>;
  encodings: Record<string, string>;
  reference: string;
  target: string;
  onReferenceChange: (language: string) => void;
  onTargetChange: (language: string) => void;
}

/**
 * Selectors of the reference language and the target language.
 */
export function TranslationsLanguageBar({
  "data-testid": dataTestId = "translations-language-bar",
  id,
  className,
  languages,
  encodings,
  reference,
  target,
  onReferenceChange,
  onTargetChange,
}: ITranslationsLanguageBarProps): ReactElement {
  return (
    <div data-testid={dataTestId} id={id} className={cn("flex flex-wrap items-center gap-3", className)}>
      <TextField
        className={"min-w-45"}
        select={true}
        size={"small"}
        label={"Reference"}
        value={languages.includes(reference) ? reference : ""}
        onChange={(event) => onReferenceChange(event.target.value)}
      >
        {languages.map((it: string) => (
          <MenuItem key={it} value={it}>
            {describe(it, encodings)}
          </MenuItem>
        ))}
      </TextField>

      <Typography aria-hidden={true} className={"text-text-secondary"} variant={"body2"}>
        →
      </Typography>

      <TextField
        className={"min-w-45"}
        select={true}
        size={"small"}
        label={"Target"}
        value={languages.includes(target) ? target : ""}
        onChange={(event) => onTargetChange(event.target.value)}
      >
        {languages.map((it: string) => (
          <MenuItem key={it} value={it}>
            {describe(it, encodings)}
          </MenuItem>
        ))}
      </TextField>
    </div>
  );
}
