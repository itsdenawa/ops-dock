import { RotateCcw, Save } from "lucide-react";
import { useEffect, useMemo, useState } from "react";

type AppSettings = {
  theme: "system" | "dark" | "light";
  density: "comfortable" | "compact";
  uiFontSize: number;
  terminalFontSize: number;
  terminalFontFamily: string;
  accentColor: string;
  reduceMotion: boolean;
  defaultSshUser: string;
  defaultSshPort: number;
  defaultPrivateKeyPath: string;
  sshTimeoutSeconds: number;
  preferredAuthMethod: "key" | "agent" | "password";
  maxTextPreviewKb: number;
  showHiddenFiles: boolean;
  confirmSecretFiles: boolean;
  secretPatterns: string;
  lineWrap: boolean;
  tabSize: number;
};

const settingsKey = "ops-dock-settings";

const defaultSettings: AppSettings = {
  theme: "system",
  density: "comfortable",
  uiFontSize: 14,
  terminalFontSize: 13,
  terminalFontFamily: "Cascadia Mono, JetBrains Mono, Consolas, monospace",
  accentColor: "#3164e8",
  reduceMotion: false,
  defaultSshUser: "deploy",
  defaultSshPort: 22,
  defaultPrivateKeyPath: "~/.ssh/id_rsa",
  sshTimeoutSeconds: 15,
  preferredAuthMethod: "key",
  maxTextPreviewKb: 512,
  showHiddenFiles: true,
  confirmSecretFiles: true,
  secretPatterns: ".env, *.pem, *.key, id_rsa, secrets.*",
  lineWrap: false,
  tabSize: 2,
};

export function SettingsPage() {
  const [settings, setSettings] = useState<AppSettings>(() => loadSettings());
  const [savedAt, setSavedAt] = useState("");
  const settingsJson = useMemo(() => JSON.stringify(settings), [settings]);

  useEffect(() => {
    applySettings(settings);
    localStorage.setItem(settingsKey, settingsJson);
    setSavedAt(new Date().toLocaleTimeString());
  }, [settings, settingsJson]);

  function update<K extends keyof AppSettings>(key: K, value: AppSettings[K]) {
    setSettings((current) => ({ ...current, [key]: value }));
  }

  return (
    <section className="settings-layout" aria-label="Application settings">
      <div className="settings-summary panel">
        <div>
          <p className="eyebrow">Settings</p>
          <h3>Application preferences</h3>
          <span>Saved locally{savedAt ? ` at ${savedAt}` : ""}</span>
        </div>
        <button
          className="secondary-button"
          onClick={() => setSettings(defaultSettings)}
          type="button"
        >
          <RotateCcw size={17} />
          <span>Reset</span>
        </button>
      </div>

      <div className="settings-grid">
        <section className="panel settings-section">
          <div className="settings-section-header">
            <h3>Appearance</h3>
            <Save size={17} />
          </div>
          <label className="form-field">
            Theme
            <select
              value={settings.theme}
              onChange={(event) =>
                update("theme", event.target.value as AppSettings["theme"])
              }
            >
              <option value="system">System</option>
              <option value="dark">Dark</option>
              <option value="light">Light</option>
            </select>
          </label>
          <label className="form-field">
            UI density
            <select
              value={settings.density}
              onChange={(event) =>
                update("density", event.target.value as AppSettings["density"])
              }
            >
              <option value="comfortable">Comfortable</option>
              <option value="compact">Compact</option>
            </select>
          </label>
          <label className="form-field">
            UI font size
            <input
              min={12}
              max={17}
              type="number"
              value={settings.uiFontSize}
              onChange={(event) => update("uiFontSize", event.target.valueAsNumber)}
            />
          </label>
          <label className="form-field">
            Terminal font size
            <input
              min={11}
              max={20}
              type="number"
              value={settings.terminalFontSize}
              onChange={(event) =>
                update("terminalFontSize", event.target.valueAsNumber)
              }
            />
          </label>
          <label className="form-field">
            Terminal font family
            <input
              value={settings.terminalFontFamily}
              onChange={(event) => update("terminalFontFamily", event.target.value)}
            />
          </label>
          <label className="form-field">
            Accent color
            <input
              type="color"
              value={settings.accentColor}
              onChange={(event) => update("accentColor", event.target.value)}
            />
          </label>
          <label className="toggle-field">
            <input
              checked={settings.reduceMotion}
              type="checkbox"
              onChange={(event) => update("reduceMotion", event.target.checked)}
            />
            <span>Reduce motion</span>
          </label>
        </section>

        <section className="panel settings-section">
          <div className="settings-section-header">
            <h3>SSH and Security</h3>
          </div>
          <label className="form-field">
            Default SSH user
            <input
              value={settings.defaultSshUser}
              onChange={(event) => update("defaultSshUser", event.target.value)}
            />
          </label>
          <label className="form-field">
            Default SSH port
            <input
              min={1}
              max={65535}
              type="number"
              value={settings.defaultSshPort}
              onChange={(event) =>
                update("defaultSshPort", event.target.valueAsNumber)
              }
            />
          </label>
          <label className="form-field">
            Default private key path
            <input
              value={settings.defaultPrivateKeyPath}
              onChange={(event) =>
                update("defaultPrivateKeyPath", event.target.value)
              }
            />
          </label>
          <label className="form-field">
            SSH timeout, seconds
            <input
              min={3}
              max={120}
              type="number"
              value={settings.sshTimeoutSeconds}
              onChange={(event) =>
                update("sshTimeoutSeconds", event.target.valueAsNumber)
              }
            />
          </label>
          <label className="form-field">
            Preferred auth method
            <select
              value={settings.preferredAuthMethod}
              onChange={(event) =>
                update(
                  "preferredAuthMethod",
                  event.target.value as AppSettings["preferredAuthMethod"],
                )
              }
            >
              <option value="key">Key</option>
              <option value="agent">Agent</option>
              <option value="password">Password</option>
            </select>
          </label>
        </section>

        <section className="panel settings-section">
          <div className="settings-section-header">
            <h3>Files and Editor</h3>
          </div>
          <label className="form-field">
            Max text preview, KB
            <input
              min={64}
              max={4096}
              type="number"
              value={settings.maxTextPreviewKb}
              onChange={(event) =>
                update("maxTextPreviewKb", event.target.valueAsNumber)
              }
            />
          </label>
          <label className="toggle-field">
            <input
              checked={settings.showHiddenFiles}
              type="checkbox"
              onChange={(event) => update("showHiddenFiles", event.target.checked)}
            />
            <span>Show hidden files</span>
          </label>
          <label className="toggle-field">
            <input
              checked={settings.confirmSecretFiles}
              type="checkbox"
              onChange={(event) =>
                update("confirmSecretFiles", event.target.checked)
              }
            />
            <span>Confirm before opening secret-looking files</span>
          </label>
          <label className="form-field">
            Secret filename patterns
            <textarea
              value={settings.secretPatterns}
              onChange={(event) => update("secretPatterns", event.target.value)}
            />
          </label>
          <label className="toggle-field">
            <input
              checked={settings.lineWrap}
              type="checkbox"
              onChange={(event) => update("lineWrap", event.target.checked)}
            />
            <span>Default line wrap</span>
          </label>
          <label className="form-field">
            Tab size
            <input
              min={2}
              max={8}
              type="number"
              value={settings.tabSize}
              onChange={(event) => update("tabSize", event.target.valueAsNumber)}
            />
          </label>
        </section>
      </div>
    </section>
  );
}

export function applyStoredSettings() {
  applySettings(loadSettings());
}

function loadSettings(): AppSettings {
  try {
    const raw = localStorage.getItem(settingsKey);

    if (!raw) {
      return defaultSettings;
    }

    return { ...defaultSettings, ...JSON.parse(raw) } as AppSettings;
  } catch {
    return defaultSettings;
  }
}

function applySettings(settings: AppSettings) {
  const root = document.documentElement;
  const prefersLight =
    window.matchMedia?.("(prefers-color-scheme: light)").matches ?? false;
  const resolvedTheme =
    settings.theme === "system" ? (prefersLight ? "light" : "dark") : settings.theme;

  root.dataset.theme = resolvedTheme;
  root.dataset.density = settings.density;
  root.dataset.reduceMotion = settings.reduceMotion ? "true" : "false";
  root.dataset.editorWrap = settings.lineWrap ? "true" : "false";
  root.style.setProperty("--app-font-size", `${settings.uiFontSize}px`);
  root.style.setProperty("--terminal-font-size", `${settings.terminalFontSize}px`);
  root.style.setProperty("--terminal-font-family", settings.terminalFontFamily);
  root.style.setProperty("--editor-tab-size", settings.tabSize.toString());
  root.style.setProperty("--accent", settings.accentColor);
  root.style.setProperty("--accent-soft", `${settings.accentColor}24`);
}
