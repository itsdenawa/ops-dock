import { fireEvent, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { ProjectsPage } from "./ProjectsPage";
import type { DomainItem, PaymentItem } from "../../../entities/billing/model/types";
import type { Project, ProjectHealthResult } from "../../../entities/project/model/types";
import type { Server } from "../../../entities/server/model/types";

const server: Server = {
  authMethod: "key",
  createdAt: "2026-06-06T18:00:00Z",
  host: "203.0.113.10",
  id: "server-main",
  name: "Production VPS",
  port: 22,
  updatedAt: "2026-06-06T18:00:00Z",
  user: "deploy",
};

const apiProject: Project = {
  createdAt: "2026-06-06T18:00:00Z",
  environment: "production",
  healthUrl: "https://api.example.com/health",
  id: "project-api",
  name: "API",
  remotePath: "/srv/api",
  repoUrl: "https://github.com/example/api",
  serverId: server.id,
  status: "ok",
  tags: ["api", "production"],
  updatedAt: "2026-06-06T18:20:00Z",
};

const billingProject: Project = {
  ...apiProject,
  healthUrl: undefined,
  id: "project-billing",
  name: "Billing Worker",
  remotePath: "/srv/billing",
  repoUrl: "https://github.com/example/billing",
  status: "payment_due",
  tags: ["billing"],
};

const healthResult: ProjectHealthResult = {
  checkedAt: "2026-06-08T01:00:00Z",
  http: { checked: true, message: "HTTP health endpoint returned 200", name: "http", status: "ok", statusCode: 200 },
  payment: { checked: false, message: "No payment records are configured", name: "payment", status: "skipped" },
  projectId: apiProject.id,
  ssh: { checked: true, message: "SSH reachable", name: "ssh", status: "ok" },
  ssl: { checked: false, message: "No SSL expiry signal is configured", name: "ssl", status: "skipped" },
  status: "ok",
  summary: "HTTP and SSH checks passed",
};

const paymentItem: PaymentItem = {
  amount: 24,
  currency: "USD",
  dueDate: "2026-07-01",
  id: "payment-api-hosting",
  itemType: "hosting",
  name: "API VPS",
  projectId: apiProject.id,
  provider: "Hetzner",
  serverId: server.id,
};

const domainItem: DomainItem = {
  hostname: "api.example.com",
  id: "domain-api",
  paymentItemId: paymentItem.id,
  projectId: apiProject.id,
  registrar: "Cloudflare",
  sslExpiresAt: "2026-07-18",
};

function renderProjectsPage(overrides: Partial<Parameters<typeof ProjectsPage>[0]> = {}) {
  const props: Parameters<typeof ProjectsPage>[0] = {
    allProjectItems: [apiProject, billingProject],
    allTags: ["api", "billing", "production"],
    domainError: null,
    domainItems: [domainItem],
    domainPending: false,
    error: null,
    isLoading: false,
    onCheckAllProjects: vi.fn(),
    onCheckProject: vi.fn(),
    onDeleteDomain: vi.fn(),
    onDeleteProject: vi.fn(),
    onDeletePayment: vi.fn(),
    onEditProject: vi.fn(),
    onOpenFiles: vi.fn(),
    onOpenShell: vi.fn(),
    onSaveDomain: vi.fn(),
    onSavePayment: vi.fn(),
    onSearchChange: vi.fn(),
    onSelectProject: vi.fn(),
    onServerFilterChange: vi.fn(),
    onStatusFilterChange: vi.fn(),
    onTagFilterChange: vi.fn(),
    projectDeleteConfirm: false,
    projectDeleteError: null,
    projectDeletePending: false,
    projectHealthAllError: null,
    projectHealthAllPending: false,
    projectHealthError: null,
    projectHealthPending: false,
    projectHealthResult: healthResult,
    paymentError: null,
    paymentItems: [paymentItem],
    paymentPending: false,
    projectItems: [apiProject, billingProject],
    search: "",
    selectedProject: apiProject,
    selectedServer: server,
    serverFilter: "all",
    serverItems: [server],
    statusFilter: "all",
    tagFilter: "all",
    toggleDeleteConfirm: vi.fn(),
    ...overrides,
  };

  return {
    props,
    user: userEvent.setup(),
    ...render(<ProjectsPage {...props} />),
  };
}

describe("ProjectsPage", () => {
  it("renders project rows and selected health probes", () => {
    renderProjectsPage();

    expect(screen.getAllByText("API").length).toBeGreaterThanOrEqual(2);
    expect(screen.getByText("Billing Worker")).toBeInTheDocument();
    expect(screen.getByText("HTTP and SSH checks passed")).toBeInTheDocument();
    expect(
      screen.getByText((content, element) => {
        return (
          element?.tagName.toLowerCase() === "small" &&
          content.includes("HTTP: ok 200") &&
          content.includes("HTTP health endpoint returned 200")
        );
      }),
    ).toBeInTheDocument();
  });

  it("emits controlled filter changes", async () => {
    const { props, user } = renderProjectsPage();

    fireEvent.change(screen.getByPlaceholderText("Search projects, domains, repos"), {
      target: { value: "billing" },
    });
    await user.selectOptions(screen.getByLabelText("Status filter"), "payment_due");
    await user.selectOptions(screen.getByLabelText("Server filter"), server.id);
    await user.selectOptions(screen.getByLabelText("Tag filter"), "billing");

    expect(props.onSearchChange).toHaveBeenCalledWith("billing");
    expect(props.onStatusFilterChange).toHaveBeenCalledWith("payment_due");
    expect(props.onServerFilterChange).toHaveBeenCalledWith(server.id);
    expect(props.onTagFilterChange).toHaveBeenCalledWith("billing");
  });

  it("shows an empty state when filters remove all rows", () => {
    renderProjectsPage({ projectItems: [] });

    expect(screen.getByText("No projects match the current filters.")).toBeInTheDocument();
  });
});
