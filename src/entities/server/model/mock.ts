import type { Server } from "./types";

export const mockServers: Server[] = [
  {
    id: "srv-prod",
    name: "Production VPS",
    host: "203.0.113.10",
    port: 22,
    user: "deploy",
    authMethod: "key",
    keyPath: "",
    credentialRef: "main-production-key",
    fingerprint: "SHA256:pending",
    lastSuccessfulCheckAt: "2026-06-06T18:20:00Z",
    createdAt: "2026-06-06T18:00:00Z",
    updatedAt: "2026-06-06T18:00:00Z",
  },
  {
    id: "srv-stage",
    name: "Staging VPS",
    host: "198.51.100.22",
    port: 22,
    user: "deploy",
    authMethod: "agent",
    createdAt: "2026-06-06T18:00:00Z",
    updatedAt: "2026-06-06T18:00:00Z",
  },
];
