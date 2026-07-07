import type { HealthProbeResult, ProjectStatus } from "./types";

export function aggregateProjectStatus(
  http: HealthProbeResult,
  ssh: HealthProbeResult,
  ssl: HealthProbeResult,
  payment: HealthProbeResult,
): ProjectStatus {
  if (ssh.checked && ssh.status !== "ok") {
    return "ssh_unreachable";
  }

  if (http.checked && http.status !== "ok") {
    return "down";
  }

  if (payment.checked && payment.status === "warning") {
    return "payment_due";
  }

  if (ssl.checked && ssl.status === "warning") {
    return "ssl_expiring";
  }

  return [http, ssh, ssl, payment].some(
    (item) => item.checked && item.status === "ok",
  )
    ? "ok"
    : "unknown";
}

export function summaryForProjectStatus(
  status: ProjectStatus,
  http: HealthProbeResult,
  ssh: HealthProbeResult,
  ssl: HealthProbeResult,
  payment: HealthProbeResult,
) {
  switch (status) {
    case "ok":
      return "HTTP and SSH checks passed";
    case "ssh_unreachable":
      return ssh.message;
    case "down":
      return http.message;
    case "payment_due":
      return payment.message;
    case "ssl_expiring":
      return ssl.message;
    default:
      return "No actionable checks have run yet";
  }
}
