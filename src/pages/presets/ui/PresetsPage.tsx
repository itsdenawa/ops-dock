import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  CircleStop,
  FileText,
  Pencil,
  Play,
  Save,
  TerminalSquare,
  Trash2,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import {
  cancelCommandRun,
  deletePreset,
  listCommandRuns,
  listPresets,
  onCommandFinished,
  onCommandOutput,
  previewPreset,
  runPreset,
  savePreset,
} from "../../../entities/command-preset/api/commandPresetApi";
import type {
  CommandPreset,
  CommandPresetInput,
  CommandPreview,
  CommandRun,
} from "../../../entities/command-preset/model/types";
import type { Project } from "../../../entities/project/model/types";
import { formatDate } from "../../../shared/lib/date";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { PanelState } from "../../../shared/ui/PanelState";

type PresetFormState = {
  id?: string;
  name: string;
  scope: "global" | "project";
  projectId: string;
  commandTemplate: string;
  workingDirectory: string;
  timeoutSeconds: string;
  confirmationRequired: boolean;
};

const emptyForm: PresetFormState = {
  name: "",
  scope: "global",
  projectId: "",
  commandTemplate: "",
  workingDirectory: "{{project.remote_path}}",
  timeoutSeconds: "300",
  confirmationRequired: true,
};

export function PresetsPage({
  projectItems,
  selectedProjectId,
  onProjectChange,
}: {
  projectItems: Project[];
  selectedProjectId: string;
  onProjectChange: (projectId: string) => void;
}) {
  const queryClient = useQueryClient();
  const selectedProject =
    projectItems.find((project) => project.id === selectedProjectId) ??
    projectItems[0];
  const activeProjectId = selectedProject?.id ?? selectedProjectId;
  const [selectedPresetId, setSelectedPresetId] = useState("");
  const [form, setForm] = useState<PresetFormState>(emptyForm);
  const [preview, setPreview] = useState<CommandPreview | null>(null);
  const [confirmArmed, setConfirmArmed] = useState(false);
  const [activeRunId, setActiveRunId] = useState<string | null>(null);
  const [liveOutput, setLiveOutput] = useState("");

  const presetsQuery = useQuery({
    queryKey: ["command-presets", activeProjectId],
    queryFn: () => listPresets(activeProjectId),
    enabled: Boolean(activeProjectId),
  });
  const runsQuery = useQuery({
    queryKey: ["command-runs", activeProjectId],
    queryFn: () => listCommandRuns(activeProjectId),
    enabled: Boolean(activeProjectId),
  });
  const presets = presetsQuery.data ?? [];
  const runs = runsQuery.data ?? [];
  const selectedPreset =
    presets.find((preset) => preset.id === selectedPresetId) ?? presets[0];

  const saveMutation = useMutation({
    mutationFn: savePreset,
    onSuccess: (preset) => {
      queryClient.invalidateQueries({ queryKey: ["command-presets"] });
      setSelectedPresetId(preset.id);
      setPreview(null);
      setConfirmArmed(false);
    },
  });
  const deleteMutation = useMutation({
    mutationFn: deletePreset,
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ["command-presets"] });
      queryClient.invalidateQueries({ queryKey: ["command-runs"] });
      setSelectedPresetId("");
      setPreview(null);
      setForm({ ...emptyForm, projectId: activeProjectId });
    },
  });
  const previewMutation = useMutation({
    mutationFn: () => previewPreset(activeProjectId, selectedPreset?.id ?? ""),
    onSuccess: (result) => {
      setPreview(result);
      setConfirmArmed(false);
    },
  });
  const runMutation = useMutation({
    mutationFn: () => runPreset(activeProjectId, selectedPreset?.id ?? ""),
    onSuccess: (run) => {
      queryClient.invalidateQueries({ queryKey: ["command-runs", activeProjectId] });
      setActiveRunId(run.id);
      setLiveOutput(`$ ${run.commandPreview}\n`);
      setConfirmArmed(false);
    },
  });
  const cancelMutation = useMutation({
    mutationFn: cancelCommandRun,
  });

  useEffect(() => {
    if (projectItems.length > 0 && !selectedProjectId) {
      onProjectChange(projectItems[0].id);
    }
  }, [onProjectChange, projectItems, selectedProjectId]);

  useEffect(() => {
    if (!selectedPreset && presets.length > 0) {
      setSelectedPresetId(presets[0].id);
    }
  }, [presets, selectedPreset]);

  useEffect(() => {
    if (selectedPreset) {
      setForm(formFromPreset(selectedPreset, activeProjectId));
      setPreview(null);
      setConfirmArmed(false);
    }
  }, [activeProjectId, selectedPreset]);

  useEffect(() => {
    let outputUnlisten: (() => void) | undefined;
    let finishedUnlisten: (() => void) | undefined;
    let cancelled = false;

    void onCommandOutput((event) => {
      if (event.runId === activeRunId) {
        setLiveOutput((output) => `${output}${event.data}`);
      }
    }).then((unlisten) => {
      if (cancelled) {
        unlisten();
      } else {
        outputUnlisten = unlisten;
      }
    });

    void onCommandFinished((event) => {
      if (event.runId === activeRunId) {
        setLiveOutput((output) => `${output}\n[${event.status}]\n`);
        setActiveRunId(null);
        queryClient.invalidateQueries({ queryKey: ["command-runs", activeProjectId] });
      }
    }).then((unlisten) => {
      if (cancelled) {
        unlisten();
      } else {
        finishedUnlisten = unlisten;
      }
    });

    return () => {
      cancelled = true;
      outputUnlisten?.();
      finishedUnlisten?.();
    };
  }, [activeProjectId, activeRunId, queryClient]);

  const selectedRun = useMemo(
    () => runs.find((run) => run.id === activeRunId),
    [activeRunId, runs],
  );
  const isRunning = Boolean(activeRunId || selectedRun?.status === "running");
  const error =
    presetsQuery.error ??
    runsQuery.error ??
    saveMutation.error ??
    deleteMutation.error ??
    previewMutation.error ??
    runMutation.error ??
    cancelMutation.error;

  function submitPreset() {
    saveMutation.mutate(inputFromForm(form, activeProjectId));
  }

  function createPreset() {
    setSelectedPresetId("");
    setPreview(null);
    setConfirmArmed(false);
    setForm({ ...emptyForm, projectId: activeProjectId });
  }

  function runSelectedPreset() {
    if (!selectedPreset) {
      return;
    }

    if (!preview) {
      previewMutation.mutate();
      return;
    }

    if (preview.confirmationRequired && !confirmArmed) {
      setConfirmArmed(true);
      return;
    }

    runMutation.mutate();
  }

  if (projectItems.length === 0) {
    return (
      <section className="panel placeholder-panel">
        <PanelState title="No projects" detail="Create a project before running presets." />
      </section>
    );
  }

  return (
    <section className="presets-grid">
      <div className="panel preset-list-panel">
        <div className="preset-toolbar">
          <select
            aria-label="Preset project"
            onChange={(event) => onProjectChange(event.target.value)}
            value={selectedProject?.id ?? ""}
          >
            {projectItems.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
          <button className="secondary-button" onClick={createPreset} type="button">
            <Pencil size={17} />
            <span>New</span>
          </button>
        </div>

        {presets.length === 0 ? (
          <PanelState title="No presets" detail="Create a command preset for this project." />
        ) : (
          <div className="preset-list" role="list" aria-label="Command presets">
            {presets.map((preset) => (
              <button
                className={
                  selectedPreset?.id === preset.id ? "preset-row selected" : "preset-row"
                }
                key={preset.id}
                onClick={() => setSelectedPresetId(preset.id)}
                type="button"
              >
                <FileText size={18} />
                <span>
                  <strong>{preset.name}</strong>
                  <small>
                    {preset.scope === "global" ? "Global" : "Project"} ·{" "}
                    {preset.timeoutSeconds ?? 300}s
                  </small>
                </span>
              </button>
            ))}
          </div>
        )}

        <div className="run-history">
          <strong>Run history</strong>
          {runs.length === 0 ? (
            <span>No command runs yet.</span>
          ) : (
            runs.slice(0, 8).map((run) => <RunHistoryItem key={run.id} run={run} />)
          )}
        </div>
      </div>

      <div className="panel preset-editor-panel">
        {error ? <ErrorBanner message={readError(error)} /> : null}

        <div className="preset-form-grid">
          <label className="form-field">
            Name
            <input
              onChange={(event) => setForm({ ...form, name: event.target.value })}
              value={form.name}
            />
          </label>
          <label className="form-field">
            Scope
            <select
              onChange={(event) =>
                setForm({
                  ...form,
                  scope: event.target.value as PresetFormState["scope"],
                })
              }
              value={form.scope}
            >
              <option value="global">Global</option>
              <option value="project">Project</option>
            </select>
          </label>
          <label className="form-field">
            Timeout
            <input
              min="1"
              onChange={(event) =>
                setForm({ ...form, timeoutSeconds: event.target.value })
              }
              type="number"
              value={form.timeoutSeconds}
            />
          </label>
          <label className="form-field checkbox-field">
            <input
              checked={form.confirmationRequired}
              onChange={(event) =>
                setForm({ ...form, confirmationRequired: event.target.checked })
              }
              type="checkbox"
            />
            Confirmation
          </label>
          <label className="form-field full-span">
            Working directory
            <input
              onChange={(event) =>
                setForm({ ...form, workingDirectory: event.target.value })
              }
              value={form.workingDirectory}
            />
          </label>
          <label className="form-field full-span">
            Command template
            <textarea
              onChange={(event) =>
                setForm({ ...form, commandTemplate: event.target.value })
              }
              value={form.commandTemplate}
            />
          </label>
        </div>

        <div className="preset-actions">
          <button
            className="primary-button"
            disabled={saveMutation.isPending}
            onClick={submitPreset}
            type="button"
          >
            <Save size={17} />
            <span>{saveMutation.isPending ? "Saving" : "Save"}</span>
          </button>
          <button
            className="secondary-button"
            disabled={!selectedPreset || previewMutation.isPending}
            onClick={() => selectedPreset && previewMutation.mutate()}
            type="button"
          >
            <TerminalSquare size={17} />
            <span>{previewMutation.isPending ? "Rendering" : "Preview"}</span>
          </button>
          <button
            className={confirmArmed ? "danger-button" : "primary-button"}
            disabled={!selectedPreset || runMutation.isPending || isRunning}
            onClick={runSelectedPreset}
            type="button"
          >
            <Play size={17} />
            <span>
              {!preview
                ? "Preview first"
                : confirmArmed
                  ? "Confirm run"
                  : runMutation.isPending
                    ? "Starting"
                    : "Run"}
            </span>
          </button>
          <button
            className="secondary-button"
            disabled={!activeRunId}
            onClick={() => activeRunId && cancelMutation.mutate(activeRunId)}
            type="button"
          >
            <CircleStop size={17} />
            <span>Cancel</span>
          </button>
          <button
            className="secondary-danger-button"
            disabled={!selectedPreset || deleteMutation.isPending}
            onClick={() => selectedPreset && deleteMutation.mutate(selectedPreset.id)}
            type="button"
          >
            <Trash2 size={17} />
            <span>Delete</span>
          </button>
        </div>

        {preview ? (
          <div className="command-preview">
            <span>Command preview</span>
            {preview.workingDirectory ? <small>cwd {preview.workingDirectory}</small> : null}
            <code>{preview.command}</code>
          </div>
        ) : null}

        <div className="command-output-panel">
          <div className="terminal-status">
            <TerminalSquare size={16} />
            <span>{activeRunId ? `Run ${activeRunId}` : "No active command run"}</span>
          </div>
          <pre>{liveOutput || "Output will appear here."}</pre>
        </div>
      </div>
    </section>
  );
}

function RunHistoryItem({ run }: { run: CommandRun }) {
  return (
    <div className={`run-history-item ${run.status}`}>
      <strong>{run.status}</strong>
      <span>{formatDate(run.startedAt)}</span>
      <small>{run.commandPreview}</small>
    </div>
  );
}

function formFromPreset(
  preset: CommandPreset,
  selectedProjectId: string,
): PresetFormState {
  return {
    id: preset.id,
    name: preset.name,
    scope: preset.scope,
    projectId: preset.projectId ?? selectedProjectId,
    commandTemplate: preset.commandTemplate,
    workingDirectory: preset.workingDirectory ?? "",
    timeoutSeconds: String(preset.timeoutSeconds ?? 300),
    confirmationRequired: preset.confirmationRequired,
  };
}

function inputFromForm(
  form: PresetFormState,
  selectedProjectId: string,
): CommandPresetInput {
  const timeout = Number(form.timeoutSeconds);

  return {
    id: form.id,
    name: form.name,
    scope: form.scope,
    projectId: form.scope === "project" ? form.projectId || selectedProjectId : undefined,
    commandTemplate: form.commandTemplate,
    workingDirectory: form.workingDirectory,
    timeoutSeconds: Number.isFinite(timeout) && timeout > 0 ? timeout : undefined,
    confirmationRequired: form.confirmationRequired,
  };
}
