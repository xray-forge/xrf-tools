import { useInjection } from "@wirestate/react";
import { formatCount } from "@xrf/format";
import { AssetRule, EGamedataProfile, GamedataProfile, GamedataSurvey } from "@xrf/ipc/types/xrf-asset-pipeline";
import { GamedataCompileRequest, GamedataCompileSummary } from "@xrf/ipc/types/xrf-editor-gamedata";
import { Logger } from "@xrf/logging";
import { useLogger } from "@xrf/logging/react";
import { Nullable } from "@xrf/types";
import { Button } from "@xrf/ui/button";
import { CheckboxFormRow } from "@xrf/ui/form/checkbox-row";
import { ChoiceFormRow, IChoiceFormRowOption } from "@xrf/ui/form/choice-row";
import { FormRow } from "@xrf/ui/form/row";
import { RefreshIcon } from "@xrf/ui/icons/refresh";
import { ReactElement, useCallback, useEffect, useMemo, useState } from "react";

import { EToolId } from "@/core/routing/tool";
import { JobPickerForm } from "@/core/shell/chrome/JobPickerForm";
import { IPathField, PathFormRow, usePathField, useRememberedValue } from "@/core/ui/form";
import { GamedataCompileResultView } from "@/tools/gamedata-compiler/components/GamedataCompileResultView";
import { GamedataSurveyRows } from "@/tools/gamedata-compiler/components/GamedataSurveyRows";
import {
  IGamedataSurveyEntry,
  keepShown,
  listKindEntries,
  listLevelEntries,
} from "@/tools/gamedata-compiler/lib/survey-entries";
import { GamedataCompilerService } from "@/tools/gamedata-compiler/services/gamedata-compiler.service";

const PROFILE_OPTIONS: ReadonlyArray<IChoiceFormRowOption<GamedataProfile>> = [
  { value: EGamedataProfile.DEV, label: "Dev: levels lit quickly, unchanged files left as built" },
  { value: EGamedataProfile.RELEASE, label: "Release: levels lit in full, every file chosen built" },
];

const PROFILES: ReadonlyArray<GamedataProfile> = PROFILE_OPTIONS.map(
  (option: IChoiceFormRowOption<GamedataProfile>) => option.value
);

export function GamedataCompilerTool(): ReactElement {
  const log: Logger = useLogger(__MODULE_NAME__);

  const compilerService: GamedataCompilerService = useInjection(GamedataCompilerService);

  const isRunning: boolean = compilerService.operation.isRunning;
  const compiled: Nullable<GamedataCompileSummary> = compilerService.operation.result;

  // Remembered for a new gamedata, as one works on a mod in one profile until it ships; the pipeline's own default
  // otherwise, as `xrf-cli gamedata compile` takes.
  const [chosenProfile, setChosenProfile] = useRememberedValue<GamedataProfile>({
    tool: EToolId.GAMEDATA_COMPILER,
    id: "profile",
    fallback: EGamedataProfile.RELEASE,
    allowed: PROFILES,
  });
  const [rules, setRules] = useState<ReadonlyArray<AssetRule>>([]);
  const [levels, setLevels] = useState<ReadonlyArray<string>>([]);
  const [isClean, setIsClean] = useState<boolean>(false);

  const rawdata: IPathField = usePathField({
    tool: EToolId.GAMEDATA_COMPILER,
    id: "rawdata",
    title: "Select rawdata directory",
    isDirectory: true,
    isDisabled: isRunning,
  });

  const gamedata: IPathField = usePathField({
    tool: EToolId.GAMEDATA_COMPILER,
    id: "gamedata",
    title: "Select gamedata directory to write",
    isDirectory: true,
    isSave: true,
    isDisabled: isRunning,
  });

  const rawdataPath: Nullable<string> = rawdata.value;
  const gamedataPath: Nullable<string> = gamedata.value;

  const survey: Nullable<GamedataSurvey> = compilerService.survey.value;
  const kinds: Array<IGamedataSurveyEntry<AssetRule>> = useMemo(
    () => (survey ? listKindEntries(survey) : []),
    [survey]
  );
  const surveyed: Array<IGamedataSurveyEntry<string>> = useMemo(
    () => (survey ? listLevelEntries(survey) : []),
    [survey]
  );
  // A gamedata keeps the profile it was first compiled with, so one compiled before is compiled with that one.
  const recordedProfile: Nullable<GamedataProfile> = survey?.profile ?? null;
  const profile: GamedataProfile = recordedProfile ?? chosenProfile;

  const onSurvey = useCallback(() => {
    if (!rawdataPath || !gamedataPath) {
      compilerService.resetSurvey();

      return;
    }

    void compilerService.surveyTrees(rawdataPath, gamedataPath);
  }, [compilerService, gamedataPath, rawdataPath]);

  // Surveyed again whenever either path changes, and after each compile, which changes what is up to date.
  useEffect(() => {
    onSurvey();
  }, [compiled, onSurvey]);

  // Kinds and levels a survey does not show are unticked, so Compile never names what the form does not show. The
  // request keeps its identity where nothing is, since a new one would put away what the last compile answered.
  useEffect(() => {
    if (!survey) {
      return;
    }

    setRules((previous) => keepShown(previous, kinds));
    setLevels((previous) => keepShown(previous, surveyed));
  }, [kinds, survey, surveyed]);

  const request: Nullable<GamedataCompileRequest> = useMemo(
    () =>
      rawdataPath && gamedataPath
        ? {
            rawdata: rawdataPath,
            gamedata: gamedataPath,
            profile,
            targets: { rules: [...rules], levels: [...levels] },
            isClean,
          }
        : null,
    [gamedataPath, isClean, levels, profile, rawdataPath, rules]
  );

  const onCompile = useCallback(
    async (submitted: GamedataCompileRequest) => {
      log.info("Compiling rawdata:", submitted.rawdata);

      await compilerService.compile(submitted);
    },
    [compilerService, log]
  );

  const surveyFact: Nullable<string> = compilerService.survey.isLoading
    ? "Reading how the rawdata stands against the gamedata"
    : survey === null
      ? "Name the rawdata and the gamedata to see how each kind and level stands"
      : survey.refused.length > 0
        ? `${formatCount(survey.refused.length)} file(s) of the rawdata no compile takes; a compile names each`
        : null;

  return (
    <JobPickerForm
      operation={compilerService.operation}
      request={request}
      isSubmitDisabled={!rawdata.isValid || !gamedata.isValid}
      title={"Compile a gamedata"}
      description={
        "Compiles a rawdata tree a decompile wrote into the gamedata the game loads, building the kinds and levels " +
        "ticked, or everything where none is."
      }
      submitLabel={rules.length + levels.length > 0 ? "Compile chosen" : "Compile everything"}
      renderResult={(result) => <GamedataCompileResultView result={result} outputPath={gamedataPath} />}
      onSubmit={onCompile}
    >
      <PathFormRow
        isDisabled={isRunning}
        label={"Rawdata"}
        description={"The tree a decompile wrote, with its record"}
        field={rawdata}
      />

      <PathFormRow
        isDisabled={isRunning}
        label={"Gamedata"}
        description={"The gamedata to write: a new directory, or one an earlier compile wrote"}
        field={gamedata}
      />

      <ChoiceFormRow<GamedataProfile>
        label={"Profile"}
        description={
          recordedProfile
            ? `This gamedata was compiled with the ${recordedProfile} profile, which it keeps; compile another into a ` +
              "new directory"
            : "How finely levels are lit, and whether files unchanged since the last compile are built again"
        }
        options={PROFILE_OPTIONS}
        value={profile}
        isDisabled={isRunning || recordedProfile !== null}
        onChange={setChosenProfile}
      />

      <FormRow
        label={"Kinds"}
        description={"Tick the kinds to build, or none to build everything"}
        error={compilerService.survey.error?.message ?? null}
        fact={surveyFact}
        isGroup
      >
        <GamedataSurveyRows<AssetRule> entries={kinds} chosen={rules} isDisabled={isRunning} onChange={setRules} />

        <Button
          className={"self-start"}
          size={"small"}
          startIcon={<RefreshIcon />}
          disabled={isRunning || compilerService.survey.isLoading || !rawdataPath || !gamedataPath}
          onClick={onSurvey}
        >
          Read again
        </Button>
      </FormRow>

      <FormRow
        label={"Levels"}
        description={"Tick the levels to build, each with every file in its directory"}
        fact={survey !== null && surveyed.length === 0 ? "The rawdata holds no level" : null}
        isGroup
      >
        <GamedataSurveyRows<string> entries={surveyed} chosen={levels} isDisabled={isRunning} onChange={setLevels} />
      </FormRow>

      <CheckboxFormRow
        label={"Clean"}
        description={
          survey && survey.orphans.length > 0
            ? `Delete the ${formatCount(survey.orphans.length)} file(s) of the gamedata no file of the rawdata gives`
            : "Delete the files of the gamedata no file of the rawdata gives"
        }
        isChecked={isClean}
        isDisabled={isRunning}
        onChange={setIsClean}
      />
    </JobPickerForm>
  );
}
