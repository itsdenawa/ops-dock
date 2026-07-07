import { useEffect, useState, type FormEvent } from "react";
import { statusOptions } from "../../../entities/project/model/status";
import type {
  Project,
  ProjectInput,
  ProjectStatus,
} from "../../../entities/project/model/types";
import type { Server } from "../../../entities/server/model/types";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { Modal } from "../../../shared/ui/Modal";
import { ModalActions } from "../../../shared/ui/ModalActions";

export function ProjectFormModal({
  error,
  isSaving,
  mode,
  onClose,
  onSubmit,
  project,
  serverItems,
}: {
  error: unknown;
  isSaving: boolean;
  mode: "create" | "edit";
  onClose: () => void;
  onSubmit: (input: ProjectInput) => void;
  project?: Project;
  serverItems: Server[];
}) {
  const [name, setName] = useState(project?.name ?? "");
  const [environment, setEnvironment] = useState(project?.environment ?? "production");
  const [serverId, setServerId] = useState(
    project?.serverId ?? serverItems[0]?.id ?? "",
  );
  const [remotePath, setRemotePath] = useState(project?.remotePath ?? "");
  const [repoUrl, setRepoUrl] = useState(project?.repoUrl ?? "");
  const [healthUrl, setHealthUrl] = useState(project?.healthUrl ?? "");
  const [status, setStatus] = useState<ProjectStatus>(
    project?.status ?? "unknown",
  );
  const [tags, setTags] = useState(project?.tags.join(", ") ?? "");
  const [notes, setNotes] = useState(project?.notes ?? "");

  useEffect(() => {
    if (!serverId && serverItems[0]) {
      setServerId(serverItems[0].id);
    }
  }, [serverId, serverItems]);

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    onSubmit({
      id: project?.id,
      name,
      environment,
      serverId,
      remotePath,
      repoUrl,
      healthUrl,
      status,
      tags: tags.split(","),
      notes,
    });
  }

  return (
    <Modal
      onClose={onClose}
      title={mode === "create" ? "New project" : "Edit project"}
    >
      <form className="modal-form" onSubmit={submit}>
        {serverItems.length === 0 && (
          <ErrorBanner message="Add a server before creating a project." />
        )}
        {error ? <ErrorBanner message={readError(error)} /> : null}

        <div className="form-grid">
          <label className="form-field">
            <span>Name</span>
            <input
              onChange={(event) => setName(event.target.value)}
              required
              value={name}
            />
          </label>
          <label className="form-field">
            <span>Environment</span>
            <input
              onChange={(event) => setEnvironment(event.target.value)}
              required
              value={environment}
            />
          </label>
          <label className="form-field">
            <span>Server</span>
            <select
              onChange={(event) => setServerId(event.target.value)}
              required
              value={serverId}
            >
              {serverItems.map((server) => (
                <option key={server.id} value={server.id}>
                  {server.name}
                </option>
              ))}
            </select>
          </label>
          <label className="form-field">
            <span>Status</span>
            <select
              onChange={(event) => setStatus(event.target.value as ProjectStatus)}
              value={status}
            >
              {statusOptions.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
          <label className="form-field full-span">
            <span>Remote path</span>
            <input
              onChange={(event) => setRemotePath(event.target.value)}
              required
              value={remotePath}
            />
          </label>
          <label className="form-field full-span">
            <span>Repository</span>
            <input
              onChange={(event) => setRepoUrl(event.target.value)}
              type="url"
              value={repoUrl}
            />
          </label>
          <label className="form-field full-span">
            <span>Health URL</span>
            <input
              onChange={(event) => setHealthUrl(event.target.value)}
              type="url"
              value={healthUrl}
            />
          </label>
          <label className="form-field full-span">
            <span>Tags</span>
            <input
              onChange={(event) => setTags(event.target.value)}
              value={tags}
            />
          </label>
          <label className="form-field full-span">
            <span>Notes</span>
            <textarea
              onChange={(event) => setNotes(event.target.value)}
              rows={3}
              value={notes}
            />
          </label>
        </div>

        <ModalActions
          disabled={isSaving || serverItems.length === 0}
          isSaving={isSaving}
          onClose={onClose}
        />
      </form>
    </Modal>
  );
}
