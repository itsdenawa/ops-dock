import type { Project } from "../../project/model/types";

export type CommandPresetScope = "global" | "project";
export type CommandRunStatus =
  | "running"
  | "success"
  | "failed"
  | "cancelled"
  | "timeout";

export type CommandPreset = {
  id: string;
  name: string;
  scope: CommandPresetScope;
  projectId?: Project["id"];
  commandTemplate: string;
  workingDirectory?: string;
  timeoutSeconds?: number;
  confirmationRequired: boolean;
  createdAt: string;
  updatedAt: string;
};

export type CommandPresetInput = {
  id?: string;
  name: string;
  scope?: CommandPresetScope;
  projectId?: Project["id"];
  commandTemplate: string;
  workingDirectory?: string;
  timeoutSeconds?: number;
  confirmationRequired: boolean;
};

export type CommandPreview = {
  projectId: Project["id"];
  presetId: CommandPreset["id"];
  command: string;
  workingDirectory?: string;
  confirmationRequired: boolean;
  timeoutSeconds?: number;
};

export type CommandRun = {
  id: string;
  projectId: Project["id"];
  presetId?: CommandPreset["id"];
  commandPreview: string;
  startedAt: string;
  finishedAt?: string;
  exitCode?: number;
  status: CommandRunStatus;
  outputTail?: string;
};

export type CommandOutputEvent = {
  runId: string;
  stream: "stdout" | "stderr" | "system";
  data: string;
};

export type CommandFinishedEvent = {
  runId: string;
  status: CommandRunStatus;
  exitCode?: number;
  message?: string;
};
