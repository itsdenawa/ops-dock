import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  CommandFinishedEvent,
  CommandOutputEvent,
  CommandPreset,
  CommandPresetInput,
  CommandPreview,
  CommandRun,
} from "../model/types";

const now = "2026-06-06T18:00:00Z";
let webPresets: CommandPreset[] = [
  {
    id: "preset-redeploy-api",
    name: "Redeploy API",
    scope: "project",
    projectId: "project-api",
    commandTemplate: "git pull && docker compose up -d --build",
    workingDirectory: "{{project.remote_path}}",
    timeoutSeconds: 600,
    confirmationRequired: true,
    createdAt: now,
    updatedAt: now,
  },
  {
    id: "preset-compose-ps",
    name: "Docker Compose PS",
    scope: "global",
    commandTemplate: "docker compose ps",
    workingDirectory: "{{project.remote_path}}",
    timeoutSeconds: 60,
    confirmationRequired: false,
    createdAt: now,
    updatedAt: now,
  },
  {
    id: "preset-service-restart",
    name: "Restart service",
    scope: "global",
    commandTemplate: "sudo systemctl restart {{project.name}}",
    timeoutSeconds: 120,
    confirmationRequired: true,
    createdAt: now,
    updatedAt: now,
  },
];
let webRuns: CommandRun[] = [];
const outputListeners = new Set<(event: CommandOutputEvent) => void>();
const finishedListeners = new Set<(event: CommandFinishedEvent) => void>();
const cancelledRuns = new Set<string>();

export async function listPresets(projectId?: string): Promise<CommandPreset[]> {
  if (!isTauriRuntime()) {
    return webPresets
      .filter((preset) => preset.scope === "global" || preset.projectId === projectId)
      .map((preset) => ({ ...preset }));
  }

  return invoke<CommandPreset[]>("presets_list", { projectId: projectId ?? null });
}

export async function savePreset(input: CommandPresetInput): Promise<CommandPreset> {
  if (!isTauriRuntime()) {
    const id = input.id?.trim() || createId("preset");
    const timestamp = new Date().toISOString();
    const existing = webPresets.find((preset) => preset.id === id);
    const preset: CommandPreset = {
      id,
      name: input.name.trim(),
      scope: input.scope ?? "global",
      projectId: input.scope === "project" ? cleanOptional(input.projectId) : undefined,
      commandTemplate: input.commandTemplate.trim(),
      workingDirectory: cleanOptional(input.workingDirectory),
      timeoutSeconds: input.timeoutSeconds,
      confirmationRequired: input.confirmationRequired,
      createdAt: existing?.createdAt ?? timestamp,
      updatedAt: timestamp,
    };

    webPresets = existing
      ? webPresets.map((item) => (item.id === id ? preset : item))
      : [preset, ...webPresets];

    return { ...preset };
  }

  return invoke<CommandPreset>("preset_save", { input });
}

export async function deletePreset(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    webPresets = webPresets.filter((preset) => preset.id !== id);
    return;
  }

  return invoke<void>("preset_delete", { id });
}

export async function previewPreset(
  projectId: string,
  presetId: string,
): Promise<CommandPreview> {
  if (!isTauriRuntime()) {
    const preset = findWebPreset(presetId);
    const command = renderWebTemplate(preset.commandTemplate, projectId);
    const workingDirectory = preset.workingDirectory
      ? renderWebTemplate(preset.workingDirectory, projectId)
      : undefined;

    return {
      projectId,
      presetId,
      command,
      workingDirectory,
      confirmationRequired: preset.confirmationRequired,
      timeoutSeconds: preset.timeoutSeconds,
    };
  }

  return invoke<CommandPreview>("preset_preview", { projectId, presetId });
}

export async function runPreset(
  projectId: string,
  presetId: string,
): Promise<CommandRun> {
  if (!isTauriRuntime()) {
    const preview = await previewPreset(projectId, presetId);
    const run: CommandRun = {
      id: createId("run"),
      projectId,
      presetId,
      commandPreview: preview.command,
      startedAt: new Date().toISOString(),
      status: "running",
    };

    webRuns = [run, ...webRuns];
    simulateWebRun(run, preview);

    return { ...run };
  }

  return invoke<CommandRun>("preset_run", { projectId, presetId });
}

export async function listCommandRuns(projectId: string): Promise<CommandRun[]> {
  if (!isTauriRuntime()) {
    return webRuns
      .filter((run) => run.projectId === projectId)
      .map((run) => ({ ...run }));
  }

  return invoke<CommandRun[]>("command_runs_list", { projectId });
}

export async function cancelCommandRun(runId: string): Promise<void> {
  if (!isTauriRuntime()) {
    cancelledRuns.add(runId);
    return;
  }

  return invoke<void>("command_run_cancel", { runId });
}

export async function onCommandOutput(
  handler: (event: CommandOutputEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    outputListeners.add(handler);
    return () => outputListeners.delete(handler);
  }

  return listen<CommandOutputEvent>("command_output", (event) =>
    handler(event.payload),
  );
}

export async function onCommandFinished(
  handler: (event: CommandFinishedEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    finishedListeners.add(handler);
    return () => finishedListeners.delete(handler);
  }

  return listen<CommandFinishedEvent>("command_finished", (event) =>
    handler(event.payload),
  );
}

function simulateWebRun(run: CommandRun, preview: CommandPreview) {
  const chunks = [
    `$ cd ${preview.workingDirectory ?? "~"}\n`,
    `$ ${preview.command}\n`,
    "web-preview: connecting over simulated SSH\n",
    "web-preview: command completed\n",
  ];

  chunks.forEach((data, index) => {
    setTimeout(() => {
      if (cancelledRuns.has(run.id)) {
        finishWebRun(run.id, "cancelled", undefined, "Command run was cancelled\n");
        return;
      }

      emitWebOutput({ runId: run.id, stream: "stdout", data });

      if (index === chunks.length - 1) {
        finishWebRun(run.id, "success", 0, chunks.join(""));
      }
    }, 180 + index * 220);
  });
}

function finishWebRun(
  runId: string,
  status: CommandRun["status"],
  exitCode?: number,
  outputTail?: string,
) {
  const current = webRuns.find((run) => run.id === runId);

  if (!current || current.status !== "running") {
    return;
  }

  const finishedAt = new Date().toISOString();

  webRuns = webRuns.map((run) =>
    run.id === runId
      ? { ...run, status, exitCode, outputTail, finishedAt }
      : run,
  );
  cancelledRuns.delete(runId);
  emitWebFinished({ runId, status, exitCode });
}

function findWebPreset(presetId: string) {
  const preset = webPresets.find((item) => item.id === presetId);

  if (!preset) {
    throw { code: "not_found", message: `Preset '${presetId}' was not found` };
  }

  return preset;
}

function renderWebTemplate(template: string, projectId: string) {
  const projectName = projectId === "project-web" ? "Web Portal" : "API";
  const remotePath =
    projectId === "project-web"
      ? "/srv/web"
      : projectId === "project-worker"
        ? "/srv/worker"
        : "/srv/api";

  return template
    .replaceAll("{{project.name}}", projectName)
    .replaceAll("{{project.remote_path}}", remotePath)
    .replaceAll("{{project.environment}}", "production")
    .replaceAll("{{repo.url}}", "https://github.com/example/api")
    .replaceAll("{{project.repo_url}}", "https://github.com/example/api")
    .replaceAll("{{server.host}}", "203.0.113.10")
    .replaceAll("{{server.user}}", "deploy")
    .replaceAll("{{server.port}}", "22");
}

function emitWebOutput(event: CommandOutputEvent) {
  for (const listener of outputListeners) {
    listener(event);
  }
}

function emitWebFinished(event: CommandFinishedEvent) {
  for (const listener of finishedListeners) {
    listener(event);
  }
}

function cleanOptional(value?: string) {
  const cleaned = value?.trim();
  return cleaned ? cleaned : undefined;
}

function createId(prefix: string) {
  if ("crypto" in window && "randomUUID" in window.crypto) {
    return `${prefix}-${window.crypto.randomUUID()}`;
  }

  return `${prefix}-${Date.now().toString(36)}`;
}
