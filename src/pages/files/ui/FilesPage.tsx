import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import {
  AlertTriangle,
  ArrowUp,
  FileText,
  Folder,
  RefreshCw,
  RotateCcw,
  Save,
  ServerCrash,
} from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import {
  listRemoteDir,
  readRemoteFile,
  writeRemoteFile,
} from "../../../entities/remote-file/api/remoteFileApi";
import type { RemoteFileContent } from "../../../entities/remote-file/model/types";
import type { Project } from "../../../entities/project/model/types";
import { formatDate } from "../../../shared/lib/date";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { PanelState } from "../../../shared/ui/PanelState";

export function FilesPage({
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
  const [currentPath, setCurrentPath] = useState("/");
  const [selectedFilePath, setSelectedFilePath] = useState("");
  const [openFile, setOpenFile] = useState<RemoteFileContent | null>(null);
  const [draft, setDraft] = useState("");
  const [lastBackup, setLastBackup] = useState<string | null>(null);
  const parentPath = useMemo(() => parentOf(currentPath), [currentPath]);
  const dirQuery = useQuery({
    queryKey: ["remote-dir", selectedProject?.id, currentPath],
    queryFn: () => listRemoteDir(selectedProject?.id ?? "", currentPath),
    enabled: Boolean(selectedProject?.id),
  });
  const readMutation = useMutation({
    mutationFn: ({ projectId, path }: { projectId: string; path: string }) =>
      readRemoteFile(projectId, path),
    onSuccess: (file) => {
      setOpenFile(file);
      setSelectedFilePath(file.path);
      setDraft(file.content ?? "");
      setLastBackup(null);
    },
    onError: () => {
      setOpenFile(null);
      setDraft("");
      setLastBackup(null);
    },
  });
  const writeMutation = useMutation({
    mutationFn: () =>
      writeRemoteFile({
        projectId: openFile?.projectId ?? "",
        path: openFile?.path ?? "",
        content: draft,
        expectedVersion: openFile?.version,
      }),
    onSuccess: (result) => {
      setOpenFile((file) =>
        file
          ? {
              ...file,
              content: draft,
              size: draft.length,
              version: result.version,
            }
          : file,
      );
      setLastBackup(result.backupPath ?? null);
      queryClient.invalidateQueries({ queryKey: ["remote-dir", result.projectId] });
    },
  });

  useEffect(() => {
    setCurrentPath("/");
    setSelectedFilePath("");
    setOpenFile(null);
    setDraft("");
    setLastBackup(null);
    readMutation.reset();
    writeMutation.reset();
  }, [selectedProject?.id]);

  const isDirty = Boolean(
    openFile && !openFile.binary && draft !== (openFile.content ?? ""),
  );
  const canSave = Boolean(openFile && !openFile.binary && isDirty);
  const isSecretFile = Boolean(openFile && isSecretLikePath(openFile.path));
  const hasConflict = isConflictError(writeMutation.error);
  const openingFilePath = readMutation.isPending ? selectedFilePath : "";

  function openRemoteFile(path: string) {
    if (!selectedProject || readMutation.isPending) {
      return;
    }

    setSelectedFilePath(path);
    setOpenFile(null);
    setDraft("");
    setLastBackup(null);
    readMutation.reset();
    writeMutation.reset();
    readMutation.mutate({
      projectId: selectedProject.id,
      path,
    });
  }

  function reloadOpenFile() {
    const path = openFile?.path ?? selectedFilePath;

    if (!selectedProject || !path) {
      return;
    }

    openRemoteFile(path);
  }

  if (projectItems.length === 0) {
    return (
      <section className="panel placeholder-panel">
        <PanelState title="No projects" detail="Create a project before browsing files." />
      </section>
    );
  }

  return (
    <section className="files-grid">
      <div className="panel file-browser-panel">
        <div className="panel-toolbar stacked-toolbar files-toolbar">
          <select
            aria-label="Project"
            onChange={(event) => onProjectChange(event.target.value)}
            value={selectedProject?.id ?? ""}
          >
            {projectItems.map((project) => (
              <option key={project.id} value={project.id}>
                {project.name}
              </option>
            ))}
          </select>
          <button
            className="secondary-button"
            disabled={currentPath === "/"}
            onClick={() => setCurrentPath(parentPath)}
            type="button"
          >
            <ArrowUp size={17} />
            <span>Up</span>
          </button>
          <button
            className="secondary-button"
            onClick={() =>
              queryClient.invalidateQueries({
                queryKey: ["remote-dir", selectedProject?.id, currentPath],
              })
            }
            type="button"
          >
            <RefreshCw size={17} />
            <span>Refresh</span>
          </button>
        </div>

        <div className="path-bar">
          <span>{selectedProject?.remotePath ?? "No project"}</span>
          <strong>{currentPath}</strong>
        </div>

        {dirQuery.error ? (
          <PanelState
            icon={<ServerCrash size={20} />}
            title="Directory unavailable"
            detail={readError(dirQuery.error)}
          />
        ) : dirQuery.isLoading ? (
          <PanelState title="Loading directory" detail="Opening remote path." />
        ) : (
          <div className="file-list" role="table" aria-label="Remote files">
            {dirQuery.data?.length === 0 ? (
              <div className="table-empty">Directory is empty.</div>
            ) : (
              dirQuery.data?.map((entry) => (
                <button
                  className={
                    selectedFilePath === entry.path ? "file-row selected" : "file-row"
                  }
                  disabled={!entry.isDir && readMutation.isPending}
                  key={entry.path}
                  onClick={() => {
                    if (entry.isDir) {
                      setCurrentPath(entry.path);
                      setSelectedFilePath("");
                      setOpenFile(null);
                      setDraft("");
                      return;
                    }

                    openRemoteFile(entry.path);
                  }}
                  type="button"
                >
                  {entry.isDir ? <Folder size={17} /> : <FileText size={17} />}
                  <span>
                    <strong>{entry.name}</strong>
                    <small>
                      {openingFilePath === entry.path
                        ? "Opening..."
                        : entry.isDir
                        ? "Directory"
                        : `${formatSize(entry.size)} - ${
                            entry.modifiedAt ? formatDate(entry.modifiedAt) : "mtime unknown"
                          }`}
                    </small>
                  </span>
                </button>
              ))
            )}
          </div>
        )}
      </div>

      <aside className="panel editor-panel">
        {readMutation.error ? (
          <div className="file-error-state">
            <ErrorBanner message={readError(readMutation.error)} />
            <PanelState
              icon={<AlertTriangle size={20} />}
              title="File did not open"
              detail={
                selectedFilePath
                  ? `Could not read ${selectedFilePath}.`
                  : "Could not read the selected file."
              }
            />
          </div>
        ) : null}
        {writeMutation.error && !hasConflict ? (
          <ErrorBanner message={readError(writeMutation.error)} />
        ) : null}

        {readMutation.isPending ? (
          <PanelState
            icon={<FileText size={20} />}
            title="Opening file..."
            detail={
              selectedFilePath
                ? `Reading ${selectedFilePath}.`
                : "Reading remote file."
            }
          />
        ) : openFile ? (
          <>
            <div className="detail-header">
              <div>
                <p className="eyebrow">Remote file</p>
                <h3>{openFile.path}</h3>
                {isDirty ? (
                  <span className="dirty-indicator">Unsaved changes</span>
                ) : null}
              </div>
              <div className="editor-actions">
                <button
                  className="secondary-button"
                  disabled={readMutation.isPending}
                  onClick={reloadOpenFile}
                  type="button"
                >
                  <RotateCcw size={17} />
                  <span>Reload file</span>
                </button>
                <button
                  className="primary-button"
                  disabled={!canSave || writeMutation.isPending}
                  onClick={() => writeMutation.mutate()}
                  type="button"
                >
                  <Save size={17} />
                  <span>{writeMutation.isPending ? "Saving" : "Save"}</span>
                </button>
              </div>
            </div>

            {isSecretFile ? (
              <div className="secret-file-warning" role="status">
                <AlertTriangle size={17} />
                <span>
                  This looks like a sensitive file. Review edits carefully before
                  saving.
                </span>
              </div>
            ) : null}

            {hasConflict ? (
              <div className="file-conflict-state" role="alert">
                <div>
                  <strong>Remote file changed</strong>
                  <span>{readError(writeMutation.error)}</span>
                </div>
                <div className="editor-actions">
                  <button
                    className="secondary-button"
                    onClick={reloadOpenFile}
                    type="button"
                  >
                    <RotateCcw size={17} />
                    <span>Reload</span>
                  </button>
                  <button
                    className="secondary-button"
                    onClick={() => writeMutation.reset()}
                    type="button"
                  >
                    <span>Keep local draft</span>
                  </button>
                  <button
                    className="secondary-button"
                    onClick={() => {
                      void navigator.clipboard?.writeText(draft);
                    }}
                    type="button"
                  >
                    <span>Copy draft</span>
                  </button>
                </div>
              </div>
            ) : null}

            {openFile.binary ? (
              <PanelState
                title="Binary file"
                detail="Binary files are protected from text editing."
              />
            ) : (
              <textarea
                className="code-editor"
                onChange={(event) => setDraft(event.target.value)}
                spellCheck={false}
                value={draft}
              />
            )}

            <div className="file-meta">
              <span>Version {openFile.version}</span>
              <span>{formatSize(openFile.size)}</span>
              {lastBackup ? <span>Backup {lastBackup}</span> : null}
            </div>
          </>
        ) : (
          <PanelState title="No file selected" detail="Choose a text file to preview it." />
        )}
      </aside>
    </section>
  );
}

function parentOf(path: string) {
  const parts = path.split("/").filter(Boolean);
  parts.pop();
  return parts.length ? `/${parts.join("/")}` : "/";
}

function formatSize(size?: number) {
  if (size === undefined) {
    return "size unknown";
  }

  if (size < 1024) {
    return `${size} B`;
  }

  return `${(size / 1024).toFixed(1)} KB`;
}

function isSecretLikePath(path: string) {
  const name = path.split("/").pop()?.toLowerCase() ?? path.toLowerCase();

  return (
    name === ".env" ||
    name.endsWith(".env") ||
    name.endsWith(".pem") ||
    name.endsWith(".key") ||
    name === "id_rsa" ||
    /^secrets?(\.|$)/.test(name)
  );
}

function isConflictError(error: unknown) {
  if (!error || typeof error !== "object") {
    return false;
  }

  const code = "code" in error ? (error as { code?: unknown }).code : undefined;
  const message =
    "message" in error ? (error as { message?: unknown }).message : undefined;

  return (
    code === "remote_file_conflict" ||
    (typeof message === "string" &&
      message.toLowerCase().includes("remote file changed"))
  );
}
