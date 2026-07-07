export type ConfigImportChange = {
  entity: string;
  id: string;
  name: string;
  action: "create" | "update" | "conflict" | "warning" | "error" | string;
  message: string;
};

export type ConfigImportSummary = {
  creates: number;
  updates: number;
  conflicts: number;
  warnings: number;
  errors: number;
};

export type ConfigImportPreview = {
  valid: boolean;
  schemaVersion: number;
  summary: ConfigImportSummary;
  changes: ConfigImportChange[];
  yaml: string;
};

export type ConfigImportApplyResult = {
  appliedAt: string;
  summary: ConfigImportSummary;
  backupPath?: string;
};
