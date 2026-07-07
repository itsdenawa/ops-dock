import type { ProjectStatus } from "./types";

export const statusLabels: Record<ProjectStatus, string> = {
  unknown: "Unknown",
  ok: "OK",
  warning: "Warning",
  down: "Down",
  ssh_unreachable: "SSH",
  payment_due: "Payment",
  ssl_expiring: "SSL",
};

export const statusOptions: Array<{ value: ProjectStatus; label: string }> = [
  { value: "unknown", label: "Unknown" },
  { value: "ok", label: "OK" },
  { value: "warning", label: "Warning" },
  { value: "down", label: "Down" },
  { value: "ssh_unreachable", label: "SSH unreachable" },
  { value: "payment_due", label: "Payment due" },
  { value: "ssl_expiring", label: "SSL expiring" },
];
