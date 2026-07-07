export type AuthMethod = "key" | "agent" | "password";

export type Server = {
  id: string;
  name: string;
  host: string;
  port: number;
  user: string;
  authMethod: AuthMethod;
  keyPath?: string;
  credentialRef?: string;
  fingerprint?: string;
  notes?: string;
  lastSuccessfulCheckAt?: string;
  createdAt: string;
  updatedAt: string;
};

export type ServerInput = {
  id?: string;
  name: string;
  host: string;
  port?: number;
  user: string;
  authMethod?: AuthMethod;
  keyPath?: string;
  credentialRef?: string;
  fingerprint?: string;
  notes?: string;
};

export type CredentialRefInput = {
  credentialRef: string;
  secret: string;
};

export type CredentialRefResult = {
  credentialRef: string;
  saved: boolean;
};

export type AcceptFingerprintInput = {
  serverId: string;
  fingerprint: string;
};

export type ServerConnectionTestResult = {
  serverId?: string;
  host: string;
  port: number;
  reachable: boolean;
  authenticated: boolean;
  status: "ok" | "not_ssh" | "unreachable" | string;
  message: string;
  sshBanner?: string;
  fingerprint?: string;
  fingerprintStatus:
    | "unchanged"
    | "recorded"
    | "changed"
    | "unavailable"
    | "not_recorded"
    | string;
  storedFingerprint?: string;
  authStatus: "authenticated" | "not_attempted" | string;
  checkedAt: string;
};
