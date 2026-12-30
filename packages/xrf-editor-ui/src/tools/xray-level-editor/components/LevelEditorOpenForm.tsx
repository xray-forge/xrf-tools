import { useInjection } from "@wirestate/react";
import { Nullable } from "@xrf/types";
import { BaseComponentProps } from "@xrf/ui/element-types";
import { StringListFormRow } from "@xrf/ui/form/string-list-row";
import { ReactElement, useCallback, useState } from "react";

import { createRoots } from "@/core/assets/lib/roots";
import { EngineChoiceFormRow } from "@/core/engine-target/components/EngineChoiceFormRow";
import { IEngineChoice, useEngineChoice } from "@/core/engine-target/lib/use-engine-choice";
import { ELevelEditorField } from "@/core/level/lib/editor/level-editor-field";
import { ConfigsDialectFormRow } from "@/core/ltx/components/ConfigsDialectFormRow";
import { LEVEL_SCENE_FILE_FILTERS } from "@/core/path/file-filters";
import { EToolId } from "@/core/routing/tool";
import { PickerForm } from "@/core/shell/chrome/PickerForm";
import { IPathField, PathFormRow, usePathField, useRememberedPaths } from "@/core/ui/form";
import { LevelEditorSceneService } from "@/tools/xray-level-editor/services/level-editor-scene";

/**
 * Returns the trimmed paths of a list row, without empty ones.
 */
function toPaths(values: ReadonlyArray<string>): Array<string> {
  return values.map((value: string) => value.trim()).filter(Boolean);
}

interface ILevelEditorOpenFormProps extends BaseComponentProps {
  /** Called once an open has finished, whether it succeeded or failed. */
  onFinished?: () => void;
}

/**
 * Form that opens a scene's `.level`, with its objects roots and the game roots for textures and configs.
 */
export function LevelEditorOpenForm({
  "data-testid": dataTestId = "level-editor-open-form",
  id,
  className,
  onFinished,
}: ILevelEditorOpenFormProps): ReactElement {
  const sceneService: LevelEditorSceneService = useInjection(LevelEditorSceneService);

  // Remembered, so a scene passed from the decompiler comes with its objects roots.
  const [objectsRoots, setObjectsRoots] = useRememberedPaths({
    tool: EToolId.XRAY_LEVEL_EDITOR,
    id: ELevelEditorField.OBJECTS,
  });
  const [gameRoots, setGameRoots] = useRememberedPaths({ tool: EToolId.XRAY_LEVEL_EDITOR, id: ELevelEditorField.GAME });
  const [isDltx, setDltx] = useState<boolean>(false);

  const isLoading: boolean = sceneService.scene.isLoading;

  const scene: IPathField = usePathField({
    tool: EToolId.XRAY_LEVEL_EDITOR,
    id: ELevelEditorField.SCENE,
    title: "Select scene file",
    filters: LEVEL_SCENE_FILE_FILTERS,
    isDisabled: isLoading,
  });

  const path: Nullable<string> = scene.value;

  // The scene's configs are read from the first game root, so its engine choice applies.
  const engine: IEngineChoice = useEngineChoice(toPaths(gameRoots)[0] ?? null);

  const onOpen = useCallback(async () => {
    if (!path) {
      return;
    }

    const objects: Array<string> = toPaths(objectsRoots);
    const game: Array<string> = toPaths(gameRoots);

    await sceneService.open({
      engine: engine.choice,
      gameRoots: game.length ? createRoots(game) : null,
      isDltx,
      objectsRoots: objects.length ? objects : null,
      source: { path },
    });

    onFinished?.();
  }, [engine.choice, gameRoots, isDltx, objectsRoots, onFinished, path, sceneService]);

  return (
    <PickerForm
      data-testid={dataTestId}
      id={id}
      className={className}
      isLoading={isLoading}
      title={"Open scene"}
      description={"Reads a Level Editor scene and its part files to list, inspect and draw them. Nothing is written."}
      error={sceneService.scene.error?.message}
      submitLabel={"Open"}
      isSubmitDisabled={!scene.isValid}
      onSubmit={onOpen}
    >
      <PathFormRow
        label={"Scene"}
        description={"The scene's .level, rawdata\\levels\\<level>.level; its parts lie beside it"}
        isDisabled={isLoading}
        field={scene}
      />

      <StringListFormRow
        label={"Objects roots"}
        description={
          "Where its library objects are looked for, in order; none for objects beside the scene's directory"
        }
        values={objectsRoots}
        addLabel={"Add objects root"}
        emptyLabel={"None: objects beside the scene's directory"}
        placeholder={"C:\\SDK\\editors\\rawdata\\objects"}
        isDisabled={isLoading}
        onChange={setObjectsRoots}
      />

      <StringListFormRow
        label={"Game roots"}
        description={
          "Installation or gamedata directories holding its textures and shaders, in order; none for gamedata beside " +
          "the scene's rawdata"
        }
        values={gameRoots}
        addLabel={"Add game root"}
        emptyLabel={"None: gamedata beside the scene's rawdata"}
        placeholder={"C:\\SDK\\editors\\gamedata"}
        isDisabled={isLoading}
        onChange={setGameRoots}
      />

      <ConfigsDialectFormRow isDltx={isDltx} isDisabled={isLoading} onChange={setDltx} />

      <EngineChoiceFormRow engine={engine} isDisabled={isLoading} />
    </PickerForm>
  );
}
