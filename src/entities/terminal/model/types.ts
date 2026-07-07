export type TerminalSessionInfo = {
  sessionId: string;
  projectId: string;
  serverId: string;
  cols: number;
  rows: number;
};

export type TerminalOutputEvent = {
  sessionId: string;
  stream: "stdout" | "stderr" | "system" | string;
  data: string;
};

export type TerminalClosedEvent = {
  sessionId: string;
  exitStatus?: number;
  message?: string;
};
