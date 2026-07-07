import { statusLabels } from "../model/status";
import type { ProjectStatus } from "../model/types";

export function StatusBadge({ status }: { status: ProjectStatus }) {
  return <span className={`status-badge ${status}`}>{statusLabels[status]}</span>;
}
