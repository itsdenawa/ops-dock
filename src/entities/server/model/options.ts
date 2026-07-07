import type { AuthMethod } from "./types";

export const authMethodOptions: Array<{ value: AuthMethod; label: string }> = [
  { value: "key", label: "SSH key" },
  { value: "agent", label: "Agent" },
  { value: "password", label: "Password" },
];
