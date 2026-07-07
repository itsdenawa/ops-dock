import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  TerminalClosedEvent,
  TerminalOutputEvent,
  TerminalSessionInfo,
} from "../model/types";

const webListeners = new Set<(event: TerminalOutputEvent) => void>();
const webCloseListeners = new Set<(event: TerminalClosedEvent) => void>();

export async function openTerminal(input: {
  projectId: string;
  cols: number;
  rows: number;
}): Promise<TerminalSessionInfo> {
  if (!isTauriRuntime()) {
    const session: TerminalSessionInfo = {
      sessionId: `web-terminal-${Date.now().toString(36)}`,
      projectId: input.projectId,
      serverId: "web-preview",
      cols: input.cols,
      rows: input.rows,
    };

    setTimeout(
      () =>
        emitWebOutput({
          sessionId: session.sessionId,
          stream: "system",
          data: "Web preview terminal connected\r\n$ ",
        }),
      80,
    );

    return session;
  }

  return invoke<TerminalSessionInfo>("terminal_open", input);
}

export async function writeTerminal(sessionId: string, data: string): Promise<void> {
  if (!isTauriRuntime()) {
    emitWebOutput({ sessionId, stream: "stdout", data });

    if (data.includes("\r") || data.includes("\n")) {
      const command = data.trim();
      const output = command
        ? `\r\nweb-preview: ${command}\r\n$ `
        : "\r\n$ ";
      setTimeout(() => emitWebOutput({ sessionId, stream: "stdout", data: output }), 80);
    }

    return;
  }

  return invoke<void>("terminal_write", { sessionId, data });
}

export async function resizeTerminal(
  sessionId: string,
  cols: number,
  rows: number,
): Promise<void> {
  if (!isTauriRuntime()) {
    return;
  }

  return invoke<void>("terminal_resize", { sessionId, cols, rows });
}

export async function closeTerminal(sessionId: string): Promise<void> {
  if (!isTauriRuntime()) {
    emitWebClose({ sessionId });
    return;
  }

  return invoke<void>("terminal_close", { sessionId });
}

export async function onTerminalOutput(
  handler: (event: TerminalOutputEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    webListeners.add(handler);
    return () => webListeners.delete(handler);
  }

  return listen<TerminalOutputEvent>("terminal_output", (event) =>
    handler(event.payload),
  );
}

export async function onTerminalClosed(
  handler: (event: TerminalClosedEvent) => void,
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) {
    webCloseListeners.add(handler);
    return () => webCloseListeners.delete(handler);
  }

  return listen<TerminalClosedEvent>("terminal_closed", (event) =>
    handler(event.payload),
  );
}

function emitWebOutput(event: TerminalOutputEvent) {
  for (const listener of webListeners) {
    listener(event);
  }
}

function emitWebClose(event: TerminalClosedEvent) {
  for (const listener of webCloseListeners) {
    listener(event);
  }
}
