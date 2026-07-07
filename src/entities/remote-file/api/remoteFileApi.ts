import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  RemoteFileContent,
  RemoteFileEntry,
  RemoteWriteResult,
} from "../model/types";

type MockFile = {
  content: string;
  updatedAt: string;
  version: number;
};

const webFiles = new Map<string, Map<string, MockFile>>([
  [
    "project-api",
    new Map([
      [
        "/.env",
        {
          content: "NODE_ENV=production\nPORT=8080\n",
          updatedAt: "2026-06-06T18:20:00Z",
          version: 1,
        },
      ],
      [
        "/config/app.toml",
        {
          content: "[server]\nworkers = 4\nlog_level = \"info\"\n",
          updatedAt: "2026-06-06T18:20:00Z",
          version: 1,
        },
      ],
    ]),
  ],
  [
    "project-web",
    new Map([
      [
        "/nginx/site.conf",
        {
          content: "server {\n  listen 80;\n  server_name example.com;\n}\n",
          updatedAt: "2026-06-06T18:12:00Z",
          version: 1,
        },
      ],
    ]),
  ],
  [
    "project-worker",
    new Map([
      [
        "/worker.env",
        {
          content: "QUEUE=critical\nCONCURRENCY=2\n",
          updatedAt: "2026-06-06T18:11:00Z",
          version: 1,
        },
      ],
    ]),
  ],
]);

export async function listRemoteDir(
  projectId: string,
  path = "/",
): Promise<RemoteFileEntry[]> {
  if (!isTauriRuntime()) {
    return listWebDir(projectId, path);
  }

  return invoke<RemoteFileEntry[]>("remote_list_dir", { projectId, path });
}

export async function readRemoteFile(
  projectId: string,
  path: string,
): Promise<RemoteFileContent> {
  if (!isTauriRuntime()) {
    return readWebFile(projectId, path);
  }

  return invoke<RemoteFileContent>("remote_read_file", { projectId, path });
}

export async function writeRemoteFile(input: {
  projectId: string;
  path: string;
  content: string;
  expectedVersion?: string;
}): Promise<RemoteWriteResult> {
  if (!isTauriRuntime()) {
    return writeWebFile(input);
  }

  return invoke<RemoteWriteResult>("remote_write_file", input);
}

function listWebDir(projectId: string, path: string): RemoteFileEntry[] {
  const normalized = normalizePath(path);
  const files = webFiles.get(projectId) ?? new Map();
  const directories = new Set<string>();
  const entries: RemoteFileEntry[] = [];

  for (const [filePath, file] of files.entries()) {
    const relative = childName(normalized, filePath);

    if (!relative) {
      continue;
    }

    if (relative.includes("/")) {
      directories.add(relative.split("/")[0]);
      continue;
    }

    entries.push({
      name: relative,
      path: joinPath(normalized, relative),
      isDir: false,
      isFile: true,
      size: file.content.length,
      modifiedAt: file.updatedAt,
      version: versionFor(file),
    });
  }

  for (const directory of directories) {
    entries.push({
      name: directory,
      path: joinPath(normalized, directory),
      isDir: true,
      isFile: false,
    });
  }

  return entries.sort((left, right) => {
    if (left.isDir !== right.isDir) {
      return left.isDir ? -1 : 1;
    }

    return left.name.localeCompare(right.name);
  });
}

function readWebFile(projectId: string, path: string): RemoteFileContent {
  const normalized = normalizePath(path);
  const file = webFiles.get(projectId)?.get(normalized);

  if (!file) {
    throw { code: "not_found", message: `Remote file '${normalized}' was not found` };
  }

  return {
    projectId,
    path: normalized,
    content: file.content,
    binary: false,
    size: file.content.length,
    version: versionFor(file),
  };
}

function writeWebFile(input: {
  projectId: string;
  path: string;
  content: string;
  expectedVersion?: string;
}): RemoteWriteResult {
  const normalized = normalizePath(input.path);
  const files = webFiles.get(input.projectId) ?? new Map<string, MockFile>();
  const current = files.get(normalized);

  if (current && input.expectedVersion && input.expectedVersion !== versionFor(current)) {
    throw {
      code: "remote_file_conflict",
      message: "Remote file changed since it was opened",
    };
  }

  const updated: MockFile = {
    content: input.content,
    updatedAt: new Date().toISOString(),
    version: (current?.version ?? 0) + 1,
  };
  files.set(normalized, updated);
  webFiles.set(input.projectId, files);

  return {
    projectId: input.projectId,
    path: normalized,
    version: versionFor(updated),
    backupPath: current
      ? `/.codex-devops-backups${normalized}.${Date.now().toString(36)}.bak`
      : undefined,
    savedAt: updated.updatedAt,
  };
}

function childName(parent: string, child: string) {
  const prefix = parent === "/" ? "/" : `${parent}/`;

  if (!child.startsWith(prefix) || child === parent) {
    return null;
  }

  return child.slice(prefix.length);
}

function joinPath(parent: string, child: string) {
  return parent === "/" ? `/${child}` : `${parent}/${child}`;
}

function normalizePath(path: string) {
  const parts = path
    .split("/")
    .map((part) => part.trim())
    .filter(Boolean);

  return parts.length ? `/${parts.join("/")}` : "/";
}

function versionFor(file: MockFile) {
  return `${file.content.length}:${file.version}`;
}
