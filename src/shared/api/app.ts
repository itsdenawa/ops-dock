import { invoke } from "@tauri-apps/api/core";
import { isTauriRuntime } from "./runtime";

export type AppHealth = {
  status: "ok" | "web-preview";
  version: string;
  storage: "not-initialized" | "sqlite-ready";
};

export async function getAppHealth(): Promise<AppHealth> {
  if (!isTauriRuntime()) {
    return {
      status: "web-preview",
      version: "0.1.0",
      storage: "not-initialized",
    };
  }

  return invoke<AppHealth>("app_health");
}
