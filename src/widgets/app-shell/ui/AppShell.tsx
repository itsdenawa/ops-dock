import { Database, Plus, RefreshCw } from "lucide-react";
import type { ReactNode } from "react";
import { navItems, screenTitle, type Screen } from "../../../app/model/navigation";
import type { AppHealth } from "../../../shared/api/app";

export function AppShell({
  activeScreen,
  addLabel,
  children,
  health,
  onCreate,
  onRefresh,
  onScreenChange,
}: {
  activeScreen: Screen;
  addLabel: string;
  children: ReactNode;
  health?: AppHealth;
  onCreate: () => void;
  onRefresh: () => void;
  onScreenChange: (screen: Screen) => void;
}) {
  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <img className="brand-mark" src="/brand/opsdock-icon.svg" alt="" aria-hidden="true" />
          <div>
            <img className="brand-wordmark" src="/brand/opsdock-wordmark.svg" alt="OpsDock" />
            <p>{health?.status === "ok" ? "Desktop runtime" : "Web preview"}</p>
          </div>
        </div>

        <nav className="nav-list" aria-label="Primary navigation">
          {navItems.map((item) => (
            <button
              className={activeScreen === item.id ? "nav-item active" : "nav-item"}
              key={item.id}
              onClick={() => onScreenChange(item.id)}
              type="button"
              title={item.label}
            >
              <item.icon size={18} />
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="runtime-card">
          <Database size={18} />
          <div>
            <span>Storage</span>
            <strong>{health?.storage ?? "checking"}</strong>
          </div>
        </div>
      </aside>

      <main className="workspace">
        <header className="topbar">
          <div>
            <p className="eyebrow">MVP operations</p>
            <h2>{screenTitle(activeScreen)}</h2>
          </div>
          <div className="topbar-actions">
            <button
              className="icon-button"
              onClick={onRefresh}
              type="button"
              aria-label="Refresh data"
              title="Refresh data"
            >
              <RefreshCw size={18} />
            </button>
            {(activeScreen === "projects" || activeScreen === "servers") && (
              <button className="primary-button" onClick={onCreate} type="button">
                <Plus size={18} />
                <span>{addLabel}</span>
              </button>
            )}
          </div>
        </header>

        {children}
      </main>
    </div>
  );
}
