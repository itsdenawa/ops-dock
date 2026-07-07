import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { ImportExportPage } from "./ImportExportPage";
import {
  applyConfigImport,
  exportConfigYaml,
  previewConfigImport,
} from "../../../entities/config-io/api/configIoApi";
import type { ConfigImportPreview } from "../../../entities/config-io/model/types";

vi.mock("../../../entities/config-io/api/configIoApi", () => ({
  applyConfigImport: vi.fn(),
  exportConfigYaml: vi.fn(),
  previewConfigImport: vi.fn(),
}));

const preview: ConfigImportPreview = {
  changes: [
    {
      action: "update",
      entity: "server",
      id: "srv-main",
      message: "Server is ready to import",
      name: "Main production VPS",
    },
  ],
  schemaVersion: 1,
  summary: {
    conflicts: 0,
    creates: 0,
    errors: 0,
    updates: 1,
    warnings: 0,
  },
  valid: true,
  yaml: "schema_version: 1",
};

function renderImportExportPage() {
  const queryClient = new QueryClient({
    defaultOptions: {
      mutations: {
        retry: false,
      },
      queries: {
        retry: false,
      },
    },
  });

  return {
    user: userEvent.setup(),
    ...render(
      <QueryClientProvider client={queryClient}>
        <ImportExportPage />
      </QueryClientProvider>,
    ),
  };
}

describe("ImportExportPage", () => {
  beforeEach(() => {
    vi.mocked(exportConfigYaml).mockResolvedValue("schema_version: 1\nservers: []");
    vi.mocked(previewConfigImport).mockResolvedValue(preview);
    vi.mocked(applyConfigImport).mockResolvedValue({
      appliedAt: "2026-06-08T01:00:00Z",
      backupPath: "web-preview/backups/ops-dock.sqlite3",
      summary: preview.summary,
    });
  });

  it("exports YAML and resets to no preview until preview is run", async () => {
    const { user } = renderImportExportPage();

    await user.click(screen.getByRole("button", { name: "Export" }));

    await waitFor(() => {
      expect(screen.getByLabelText("YAML configuration")).toHaveValue(
        "schema_version: 1\nservers: []",
      );
    });
    expect(screen.getByText("No import preview")).toBeInTheDocument();
  });

  it("previews and applies a valid import, including the backup path", async () => {
    const { user } = renderImportExportPage();

    await user.type(screen.getByLabelText("YAML configuration"), "schema_version: 1");
    await user.click(screen.getByRole("button", { name: "Preview" }));

    await waitFor(() => {
      expect(screen.getByText("Ready to apply")).toBeInTheDocument();
    });
    expect(screen.getByText("server: Main production VPS")).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "Apply" }));

    await waitFor(() => {
      expect(screen.getByText("Import applied")).toBeInTheDocument();
    });
    expect(screen.getByText("web-preview/backups/ops-dock.sqlite3")).toBeInTheDocument();
    expect(vi.mocked(applyConfigImport).mock.calls[0]?.[0]).toEqual(preview);
  });
});
