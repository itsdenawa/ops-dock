import { invoke } from "@tauri-apps/api/core";
import { mockProjects } from "../model/mock";
import type {
  HealthProbeResult,
  Project,
  ProjectFilter,
  ProjectHealthResult,
  ProjectInput,
  ProjectStatus,
} from "../model/types";
import { mockServers } from "../../server/model/mock";
import type { Server, ServerInput } from "../../server/model/types";
import { isTauriRuntime } from "../../../shared/api/runtime";
import {
  aggregateProjectStatus,
  summaryForProjectStatus,
} from "../model/health";

let webProjects = mockProjects.map((project) => ({ ...project }));
let webServers = mockServers.map((server) => ({ ...server }));
const webHealthResults = new Map<string, ProjectHealthResult>();

export async function listProjects(filter?: ProjectFilter): Promise<Project[]> {
  if (!isTauriRuntime()) {
    return applyProjectFilter(webProjects, filter).map((project) => ({ ...project }));
  }

  return invoke<Project[]>("projects_list", { filter: filter ?? null });
}

export async function listServers(): Promise<Server[]> {
  if (!isTauriRuntime()) {
    return webServers.map((server) => ({ ...server }));
  }

  return invoke<Server[]>("servers_list");
}

export async function saveProject(input: ProjectInput): Promise<Project> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const id = input.id?.trim() || createId("project");
    const existing = webProjects.find((project) => project.id === id);
    const project: Project = {
      id,
      name: input.name.trim(),
      environment: input.environment.trim(),
      serverId: input.serverId,
      remotePath: input.remotePath.trim(),
      repoUrl: cleanOptional(input.repoUrl),
      healthUrl: cleanOptional(input.healthUrl),
      status: input.status ?? "unknown",
      tags: normalizeTags(input.tags),
      notes: cleanOptional(input.notes),
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
    };

    if (existing) {
      webProjects = webProjects.map((item) => (item.id === id ? project : item));
    } else {
      webProjects = [project, ...webProjects];
    }

    return { ...project };
  }

  return invoke<Project>("project_save", { input });
}

export async function deleteProject(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    webProjects = webProjects.filter((project) => project.id !== id);
    return;
  }

  return invoke<void>("project_delete", { id });
}

export async function saveServer(input: ServerInput): Promise<Server> {
  if (!isTauriRuntime()) {
    const now = new Date().toISOString();
    const id = input.id?.trim() || createId("server");
    const existing = webServers.find((server) => server.id === id);
    const server: Server = {
      id,
      name: input.name.trim(),
      host: input.host.trim(),
      port: input.port ?? 22,
      user: input.user.trim(),
      authMethod: input.authMethod ?? "key",
      keyPath: cleanOptional(input.keyPath),
      credentialRef: cleanOptional(input.credentialRef),
      fingerprint: cleanOptional(input.fingerprint),
      notes: cleanOptional(input.notes),
      lastSuccessfulCheckAt: existing?.lastSuccessfulCheckAt,
      createdAt: existing?.createdAt ?? now,
      updatedAt: now,
    };

    if (existing) {
      webServers = webServers.map((item) => (item.id === id ? server : item));
    } else {
      webServers = [server, ...webServers];
    }

    return { ...server };
  }

  return invoke<Server>("server_save", { input });
}

export async function deleteServer(id: string): Promise<void> {
  if (!isTauriRuntime()) {
    if (webProjects.some((project) => project.serverId === id)) {
      throw {
        code: "server_in_use",
        message: "Server has linked projects and cannot be deleted",
      };
    }

    webServers = webServers.filter((server) => server.id !== id);
    return;
  }

  return invoke<void>("server_delete", { id });
}

export async function runProjectHealthCheck(
  projectId: string,
): Promise<ProjectHealthResult> {
  if (!isTauriRuntime()) {
    return simulateProjectHealthCheck(projectId);
  }

  return invoke<ProjectHealthResult>("health_run_project_check", { projectId });
}

export async function runAllProjectHealthChecks(): Promise<ProjectHealthResult[]> {
  if (!isTauriRuntime()) {
    return Promise.all(webProjects.map((project) => simulateProjectHealthCheck(project.id)));
  }

  return invoke<ProjectHealthResult[]>("health_run_all_checks");
}

export async function getLatestProjectHealth(
  projectId: string,
): Promise<ProjectHealthResult | null> {
  if (!isTauriRuntime()) {
    return webHealthResults.get(projectId) ?? null;
  }

  return invoke<ProjectHealthResult | null>("health_get_latest", { projectId });
}

function applyProjectFilter(projects: Project[], filter?: ProjectFilter) {
  const search = filter?.search?.trim().toLowerCase();
  const status = filter?.status?.trim();
  const serverId = filter?.serverId?.trim();
  const tag = filter?.tag?.trim();

  return projects.filter((project) => {
    if (status && status !== "all" && project.status !== status) {
      return false;
    }

    if (serverId && serverId !== "all" && project.serverId !== serverId) {
      return false;
    }

    if (tag && !project.tags.includes(tag)) {
      return false;
    }

    if (!search) {
      return true;
    }

    const text = [
      project.name,
      project.environment,
      project.remotePath,
      project.repoUrl,
      project.healthUrl,
      project.tags.join(" "),
    ]
      .filter(Boolean)
      .join(" ")
      .toLowerCase();

    return text.includes(search);
  });
}

function createId(prefix: string) {
  if ("crypto" in window && "randomUUID" in window.crypto) {
    return `${prefix}-${window.crypto.randomUUID()}`;
  }

  return `${prefix}-${Date.now().toString(36)}`;
}

function cleanOptional(value?: string) {
  const cleaned = value?.trim();
  return cleaned ? cleaned : undefined;
}

function normalizeTags(tags: string[]) {
  return Array.from(
    new Set(tags.map((tag) => tag.trim()).filter((tag) => tag.length > 0)),
  );
}

function simulateProjectHealthCheck(projectId: string) {
  const project = webProjects.find((item) => item.id === projectId);

  if (!project) {
    throw { code: "not_found", message: `Project '${projectId}' was not found` };
  }

  const now = new Date().toISOString();
  const http = simulateHttpProbe(project);
  const ssh = probe("ssh", "ok", "Web preview simulated SSH reachability", true);
  const ssl = project.tags.includes("ssl")
    ? probe("ssl", "warning", "SSL certificate expires soon", true)
    : probe("ssl", "skipped", "No SSL expiry signal is configured", false);
  const payment = project.tags.includes("billing")
    ? probe("payment", "warning", "Payment date needs attention", true)
    : probe("payment", "skipped", "No payment records are configured", false);
  const status = aggregateProjectStatus(http, ssh, ssl, payment);
  const result: ProjectHealthResult = {
    projectId,
    status,
    summary: summaryForProjectStatus(status, http, ssh, ssl, payment),
    http,
    ssh,
    ssl,
    payment,
    checkedAt: now,
  };

  webHealthResults.set(projectId, result);
  webProjects = webProjects.map((item) =>
    item.id === projectId ? { ...item, status, updatedAt: now } : item,
  );

  return result;
}

function simulateHttpProbe(project: Project): HealthProbeResult {
  if (!project.healthUrl) {
    return probe("http", "skipped", "No health URL is configured", false);
  }

  return {
    ...probe("http", "ok", "HTTP health endpoint returned 200", true),
    statusCode: 200,
    durationMs: 84,
  };
}

function probe(
  name: string,
  status: string,
  message: string,
  checked: boolean,
): HealthProbeResult {
  return {
    name,
    status,
    message,
    checked,
  };
}
