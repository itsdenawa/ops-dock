import type { ReactNode } from "react";

export function PanelState({
  detail,
  icon,
  title,
}: {
  detail: string;
  icon?: ReactNode;
  title: string;
}) {
  return (
    <div className="panel-state">
      {icon}
      <strong>{title}</strong>
      <span>{detail}</span>
    </div>
  );
}
