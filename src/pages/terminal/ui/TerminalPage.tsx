import "@xterm/xterm/css/xterm.css";

import { FitAddon } from "@xterm/addon-fit";
import { Terminal } from "@xterm/xterm";
import { CircleStop, Play, RotateCcw, TerminalSquare } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import {
  closeTerminal,
  onTerminalClosed,
  onTerminalOutput,
  openTerminal,
  resizeTerminal,
  writeTerminal,
} from "../../../entities/terminal/api/terminalApi";
import type { TerminalSessionInfo } from "../../../entities/terminal/model/types";
import type { Project } from "../../../entities/project/model/types";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { PanelState } from "../../../shared/ui/PanelState";

export function TerminalPage({
  projectItems,
  selectedProjectId,
  onProjectChange,
}: {
  projectItems: Project[];
  selectedProjectId: string;
  onProjectChange: (projectId: string) => void;
}) {
  const selectedProject =
    projectItems.find((project) => project.id === selectedProjectId) ??
    projectItems[0];
  const containerRef = useRef<HTMLDivElement | null>(null);
  const terminalRef = useRef<Terminal | null>(null);
  const fitAddonRef = useRef<FitAddon | null>(null);
  const sessionRef = useRef<TerminalSessionInfo | null>(null);
  const [session, setSession] = useState<TerminalSessionInfo | null>(null);
  const [isOpening, setIsOpening] = useState(false);
  const [error, setError] = useState<unknown>(null);
  const [closedMessage, setClosedMessage] = useState<string | null>(null);

  useEffect(() => {
    if (!containerRef.current || terminalRef.current) {
      return;
    }

    const terminal = new Terminal({
      cursorBlink: true,
      convertEol: true,
      fontFamily: '"Cascadia Mono", "SFMono-Regular", Consolas, monospace',
      fontSize: 13,
      theme: {
        background: "#101820",
        foreground: "#f7fbff",
      },
    });
    const fitAddon = new FitAddon();
    terminal.loadAddon(fitAddon);
    terminal.open(containerRef.current);
    fitAddon.fit();
    terminal.writeln("Select a project and open a terminal.");

    const dataDisposable = terminal.onData((data) => {
      const active = sessionRef.current;

      if (active) {
        void writeTerminal(active.sessionId, data).catch(setError);
      }
    });

    terminalRef.current = terminal;
    fitAddonRef.current = fitAddon;

    const resizeObserver = new ResizeObserver(() => {
      fitAddon.fit();
      const active = sessionRef.current;

      if (active) {
        void resizeTerminal(active.sessionId, terminal.cols, terminal.rows).catch(setError);
      }
    });
    resizeObserver.observe(containerRef.current);

    return () => {
      resizeObserver.disconnect();
      dataDisposable.dispose();
      terminal.dispose();
      terminalRef.current = null;
      fitAddonRef.current = null;
    };
  }, []);

  useEffect(() => {
    let outputUnlisten: (() => void) | undefined;
    let closeUnlisten: (() => void) | undefined;
    let cancelled = false;

    void onTerminalOutput((event) => {
      if (event.sessionId === sessionRef.current?.sessionId) {
        terminalRef.current?.write(event.data);
      }
    }).then((unlisten) => {
      if (cancelled) {
        unlisten();
      } else {
        outputUnlisten = unlisten;
      }
    });
    void onTerminalClosed((event) => {
      if (event.sessionId === sessionRef.current?.sessionId) {
        setSession(null);
        sessionRef.current = null;
        setClosedMessage(event.message ?? "Terminal closed");
        terminalRef.current?.writeln("\r\n[terminal closed]");
      }
    }).then((unlisten) => {
      if (cancelled) {
        unlisten();
      } else {
        closeUnlisten = unlisten;
      }
    });

    return () => {
      cancelled = true;
      outputUnlisten?.();
      closeUnlisten?.();
    };
  }, []);

  async function openSelectedTerminal() {
    if (!selectedProject || !terminalRef.current || !fitAddonRef.current) {
      return;
    }

    setIsOpening(true);
    setError(null);
    setClosedMessage(null);
    terminalRef.current.clear();
    terminalRef.current.writeln(`Opening ${selectedProject.name}...`);
    fitAddonRef.current.fit();

    try {
      const nextSession = await openTerminal({
        projectId: selectedProject.id,
        cols: terminalRef.current.cols,
        rows: terminalRef.current.rows,
      });
      sessionRef.current = nextSession;
      setSession(nextSession);
      terminalRef.current.clear();
    } catch (nextError) {
      setError(nextError);
    } finally {
      setIsOpening(false);
    }
  }

  async function closeActiveTerminal() {
    const active = sessionRef.current;

    if (!active) {
      return;
    }

    await closeTerminal(active.sessionId).catch(setError);
    sessionRef.current = null;
    setSession(null);
  }

  if (projectItems.length === 0) {
    return (
      <section className="panel placeholder-panel">
        <PanelState title="No projects" detail="Create a project before opening a shell." />
      </section>
    );
  }

  return (
    <section className="terminal-layout">
      <div className="panel terminal-toolbar-panel">
        <select
          aria-label="Terminal project"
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
          className="primary-button"
          disabled={isOpening || Boolean(session)}
          onClick={openSelectedTerminal}
          type="button"
        >
          <Play size={17} />
          <span>{isOpening ? "Opening" : "Open"}</span>
        </button>
        <button
          className="secondary-button"
          disabled={!session}
          onClick={closeActiveTerminal}
          type="button"
        >
          <CircleStop size={17} />
          <span>Close</span>
        </button>
        <button
          className="secondary-button"
          onClick={() => {
            terminalRef.current?.reset();
            terminalRef.current?.writeln("Terminal reset.");
          }}
          type="button"
        >
          <RotateCcw size={17} />
          <span>Reset</span>
        </button>
      </div>

      {error ? <ErrorBanner message={readError(error)} /> : null}
      {closedMessage ? (
        <div className="connection-result">
          <strong>{closedMessage}</strong>
        </div>
      ) : null}

      <div className="panel terminal-panel">
        <div className="terminal-status">
          <TerminalSquare size={16} />
          <span>{session ? `Session ${session.sessionId}` : "No active session"}</span>
        </div>
        <div className="terminal-host" ref={containerRef} />
      </div>
    </section>
  );
}
