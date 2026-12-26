import { EXrayEngineChoice } from "@xrf/ipc/types/xrf-engine-target";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { ReactElement, useMemo } from "react";

import { toAutoEngineLabel } from "@/core/engine-target/lib/engine-target-label";
import { IEngineChoice } from "@/core/engine-target/lib/use-engine-choice";

interface IEngineChoiceFormRowProps {
  engine: IEngineChoice;
  isDisabled?: boolean;
}

/**
 * Form row that selects the engine a game root is read as: detected from its files, or named explicitly.
 */
export function EngineChoiceFormRow({ engine, isDisabled }: IEngineChoiceFormRowProps): ReactElement {
  const auto: string = toAutoEngineLabel(engine.detection, engine.isDetecting);

  const options: ReadonlyArray<IChoiceFormRowOption<EXrayEngineChoice>> = useMemo(
    () => [
      { "aria-label": auto, label: "Auto", value: EXrayEngineChoice.AUTO },
      { label: "Vanilla", value: EXrayEngineChoice.VANILLA },
      { label: "Extended", value: EXrayEngineChoice.EXTENDED },
    ],
    [auto]
  );

  return (
    <ChoiceFormRow
      label={"Engine"}
      description={`${auto}. Vanilla: stock Call of Pripyat; Extended: the extended engine. Remembered per root.`}
      options={options}
      value={engine.choice}
      isDisabled={isDisabled}
      onChange={engine.setChoice}
    />
  );
}
