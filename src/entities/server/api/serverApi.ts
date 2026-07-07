import { invoke } from "@tauri-apps/api/core";
import { listServers, saveServer } from "../../project/api/projectApi";
import { isTauriRuntime } from "../../../shared/api/runtime";
import type {
  AcceptFingerprintInput,
  CredentialRefInput,
  CredentialRefResult,
  Server,
  ServerConnectionTestResult,
} from "../model/types";

const webCredentialRefs = new Set<string>();

export async function saveCredentialRef(
  input: CredentialRefInput,
): Promise<CredentialRefResult> {
  const credentialRef = input.credentialRef.trim();

  if (!isTauriRuntime()) {
    webCredentialRefs.add(credentialRef);
    return { credentialRef, saved: true };
  }

  return invoke<CredentialRefResult>("credentials_save_ref", {
    input: {
      credentialRef,
      secret: input.secret,
    },
  });
}

export async function deleteCredentialRef(
  credentialRef: string,
): Promise<CredentialRefResult> {
  if (!isTauriRuntime()) {
    webCredentialRefs.delete(credentialRef);
    return { credentialRef, saved: false };
  }

  return invoke<CredentialRefResult>("credentials_delete_ref", { id: credentialRef });
}

export async function hasCredentialRef(credentialRef: string): Promise<boolean> {
  if (!isTauriRuntime()) {
    return webCredentialRefs.has(credentialRef);
  }

  return invoke<boolean>("credentials_has_ref", { id: credentialRef });
}

export async function acceptServerFingerprint(
  input: AcceptFingerprintInput,
): Promise<Server> {
  const fingerprint = input.fingerprint.trim();

  if (!isTauriRuntime()) {
    const server = (await listServers()).find((item) => item.id === input.serverId);

    if (!server) {
      throw {
        code: "not_found",
        message: `Server '${input.serverId}' was not found`,
      };
    }

    return saveServer({
      ...server,
      fingerprint,
    });
  }

  return invoke<Server>("server_accept_fingerprint", {
    id: input.serverId,
    fingerprint,
  });
}

export async function testServerConnection(
  serverId: string,
): Promise<ServerConnectionTestResult> {
  if (!isTauriRuntime()) {
    const server = (await listServers()).find((item) => item.id === serverId);
    const currentFingerprint = "SHA256:web-preview";
    const fingerprintStatus = server?.fingerprint
      ? server.fingerprint === currentFingerprint
        ? "unchanged"
        : "changed"
      : "recorded";

    return {
      serverId,
      host: "web-preview",
      port: 22,
      reachable: true,
      authenticated: true,
      status: fingerprintStatus === "changed" ? "fingerprint_changed" : "ok",
      message:
        fingerprintStatus === "changed"
          ? "Web preview simulated a changed SSH fingerprint"
          : "Web preview simulated an authenticated SSH check",
      sshBanner: "SSH-2.0-web-preview",
      fingerprint: currentFingerprint,
      fingerprintStatus,
      storedFingerprint: server?.fingerprint,
      authStatus: "authenticated",
      checkedAt: new Date().toISOString(),
    };
  }

  return invoke<ServerConnectionTestResult>("server_test_connection", {
    id: serverId,
    input: null,
  });
}
