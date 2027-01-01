import {
  describeDefinitionValue,
  findPart,
  isWord,
  isWordOrName,
  joinPath,
} from "#/reference/game/definition/definition-text";
import type {
  IGameDefinitionKind,
  IGameDefinitionPart,
  IGameDefinitionVariants,
  IGameValue,
  TGameField,
} from "#/reference/game/game-description";
import { getValue } from "#/reference/game/game-text";

/**
 * Width that comments wrap at, in columns.
 */
const WIDTH: number = 100;

/**
 * Words after what each value of a field takes, for one that holds several.
 */
const SEVERAL: Partial<Record<TGameField["shape"], string>> = {
  list: "; several are split by commas",
  named_values: "; each stands under a name of your own",
  reference_values: "; each stands under the name of a definition",
};

/**
 * Writes a definition of one kind with every field it may hold, for a person to copy and fill in.
 *
 * A required field is left empty, so the game reports each one not filled in. Any other is a comment at its default.
 * Every field has its whole path under one header, so a line works as soon as it is uncommented.
 */
export function writeDefinitionTemplate(kind: IGameDefinitionKind): string {
  const [definition] = kind.parts;
  const template: DefinitionTemplate = new DefinitionTemplate(kind);

  return [
    ...wrapComment(definition.about),
    "",
    `[${kind.name}.my_${kind.name}]`,
    ...template.listFields(definition, "", null),
  ].join("\n");
}

class DefinitionTemplate {
  private readonly kind: IGameDefinitionKind;

  /** Path of each part already written, by its name, so a later field that holds the same part refers to it. */
  private readonly written: Map<string, string> = new Map();

  public constructor(kind: IGameDefinitionKind) {
    this.kind = kind;
  }

  /**
   * Lists the lines of a part's fields.
   *
   * @param part - Part of the kind.
   * @param owner - Path of the part.
   * @param optional - Path of the nearest enclosing part that may be left out. A field required inside it is not required
   *   of the definition.
   */
  public listFields(part: IGameDefinitionPart, owner: string, optional: string | null): Array<string> {
    return [
      ...part.fields.flatMap((field) => ["", ...this.listField(field, joinPath(owner, field.name), optional)]),
      ...(part.variants ? listVariants(part.variants, owner) : []),
    ];
  }

  private listField(field: TGameField, path: string, optional: string | null): Array<string> {
    switch (field.shape) {
      case "value":
      case "list":
        return listValue(field, field.value, path, optional);

      case "named_values":
        return listValue(field, field.value, `${path}.my_name`, optional);

      case "reference_values":
        return listValue(field, field.value, `${path}.my_${field.kind}`, optional);

      case "part":
        return [
          ...wrapComment(`--- ${path}: ${field.about}`),
          ...this.listPart(field.part, path, field.optional ? path : optional),
        ];

      case "records":
        return [
          ...wrapComment(`--- ${path}: ${field.about} A list: the next is ${path}.2, then ${path}.3.`),
          ...this.listPart(field.part, `${path}.1`, `${path}.1`),
        ];

      case "map":
        return [
          ...wrapComment(`--- ${path}: ${field.about} Each stands under a name of your own, as ${path}.my_name.`),
          ...this.listPart(field.part, `${path}.my_name`, `${path}.my_name`),
        ];
    }
  }

  /**
   * Lists the lines of a part, or a reference to the same part written earlier.
   */
  private listPart(name: string, path: string, optional: string | null): Array<string> {
    const part: IGameDefinitionPart | undefined = findPart(this.kind, name);
    const written: string | undefined = this.written.get(name);

    if (!part) {
      return [];
    }

    // Fields the definition requires are always written in full; an optional part only lists its required ones.
    if (written !== undefined && (optional !== null || !part.fields.some((field) => field.required))) {
      return [
        ...wrapComment(`Its fields are those of ${written}, written ${path}.<field>.`),
        ...this.listRequired(part, path),
      ];
    }

    if (written === undefined) {
      this.written.set(name, path);
    }

    return this.listFields(part, path, optional);
  }

  /**
   * Lists the required fields of a part without help, which stands where the part is written.
   */
  private listRequired(part: IGameDefinitionPart, owner: string): Array<string> {
    return part.fields
      .filter((field) => field.required)
      .flatMap((field) => {
        const path: string = joinPath(owner, field.name);

        if (field.shape === "value" || field.shape === "list") {
          return [`; ${path} =`];
        }

        const held: IGameDefinitionPart | undefined =
          field.shape === "part" ? findPart(this.kind, field.part) : undefined;

        return held ? this.listRequired(held, path) : [];
      });
  }
}

/**
 * Lists the lines of the fields that each word of a field adds, all as comments.
 */
function listVariants({ field: picker, variants }: IGameDefinitionVariants, owner: string): Array<string> {
  return variants.flatMap(({ call, fields, name }) => {
    const picked: string = `${owner}.${picker} = ${name}`;

    return [
      "",
      ...wrapComment(
        call ? `--- ${owner} = ${call}. A patch changes one of its values by its path:` : `--- Beside ${picked}:`
      ),
      ...fields.flatMap((field) => {
        const value: IGameValue | undefined = getValue(field);

        return value ? ["", ...listValue(field, value, joinPath(owner, field.name), picked)] : [];
      }),
    ];
  });
}

function listValue(field: TGameField, value: IGameValue, path: string, optional: string | null): Array<string> {
  const isNeeded: boolean = field.required && optional === null;
  const need: string = field.required ? ` Required${isNeeded ? "" : ` where ${optional} is written`}.` : "";
  const isEmpty: boolean = isNeeded && field.default === null;

  return [
    ...wrapComment(field.about),
    ...wrapComment(`Takes ${describeDefinitionValue(value)}${SEVERAL[field.shape] ?? ""}.${need}`),
    ...(isWord(value) || isWordOrName(value)
      ? wrapComment(`Words: ${value.words.map((word) => word.name).join(", ")}.`)
      : []),
    `${isEmpty ? "" : "; "}${path} =${field.default === null ? "" : ` ${field.default}`}`,
  ];
}

/**
 * Wraps a text into comment lines.
 */
function wrapComment(text: string): Array<string> {
  const lines: Array<string> = [";"];

  for (const word of text.split(/\s+/).filter(Boolean)) {
    const line: string = lines[lines.length - 1];

    if (line.length + 1 + word.length > WIDTH && line.length > 1) {
      lines.push(`; ${word}`);
    } else {
      lines[lines.length - 1] = `${line} ${word}`;
    }
  }

  return lines;
}
