import type { Server } from "../../server/model/types";

export type ProjectStatus =
  | "unknown"
  | "ok"
  | "warning"
  | "down"
  | "ssh_unreachable"
  | "payment_due"
  | "ssl_expiring";

export type Project = {
  id: string;
  name: string;
  environment: "production" | "staging" | "dev" | string;
  serverId: string;
  remotePath: string;
  repoUrl?: string;
  healthUrl?: string;
  status: ProjectStatus;
  tags: string[];
  notes?: string;
  createdAt: string;
  updatedAt: string;
};

export type HealthProbeResult = {
  name: string;
  status: string;
  message: string;
  checked: boolean;
  statusCode?: number;
  durationMs?: number;
};

export type ProjectHealthResult = {
  projectId: string;
  status: ProjectStatus;
  summary: string;
  http: HealthProbeResult;
  ssh: HealthProbeResult;
  ssl: HealthProbeResult;
  payment: HealthProbeResult;
  checkedAt: string;
};

export type ProjectInput = {
  id?: string;
  name: string;
  environment: string;
  serverId: Server["id"];
  remotePath: string;
  repoUrl?: string;
  healthUrl?: string;
  status?: ProjectStatus;
  tags: string[];
  notes?: string;
};

export type ProjectFilter = {
  search?: string;
  status?: string;
  serverId?: string;
  tag?: string;
};
