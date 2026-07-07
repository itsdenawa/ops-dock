import {
  Activity,
  AlertTriangle,
  CreditCard,
  Edit2,
  FileCode2,
  Globe2,
  Plus,
  Search,
  TerminalSquare,
  Trash2,
  X,
} from "lucide-react";
import { useState } from "react";
import { statusOptions } from "../../../entities/project/model/status";
import type {
  HealthProbeResult,
  Project,
  ProjectHealthResult,
} from "../../../entities/project/model/types";
import { StatusBadge } from "../../../entities/project/ui/StatusBadge";
import type {
  DomainItem,
  DomainItemInput,
  PaymentItem,
  PaymentItemInput,
} from "../../../entities/billing/model/types";
import type { Server } from "../../../entities/server/model/types";
import { formatDate } from "../../../shared/lib/date";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { Metric } from "../../../shared/ui/Metric";
import { PanelState } from "../../../shared/ui/PanelState";

export function ProjectsPage({
  allProjectItems,
  allTags,
  domainError,
  domainItems,
  domainPending,
  error,
  isLoading,
  onDeleteProject,
  onEditProject,
  onCheckProject,
  onCheckAllProjects,
  onDeleteDomain,
  onDeletePayment,
  onOpenFiles,
  onOpenShell,
  onSaveDomain,
  onSavePayment,
  onSelectProject,
  onSearchChange,
  onServerFilterChange,
  onStatusFilterChange,
  onTagFilterChange,
  projectDeleteConfirm,
  projectDeleteError,
  projectDeletePending,
  projectHealthError,
  projectHealthPending,
  projectHealthAllError,
  projectHealthAllPending,
  projectHealthResult,
  paymentError,
  paymentItems,
  paymentPending,
  projectItems,
  search,
  selectedProject,
  selectedServer,
  serverFilter,
  serverItems,
  statusFilter,
  tagFilter,
  toggleDeleteConfirm,
}: {
  allProjectItems: Project[];
  allTags: string[];
  domainError: unknown;
  domainItems: DomainItem[];
  domainPending: boolean;
  error: unknown;
  isLoading: boolean;
  onDeleteProject: (project: Project) => void;
  onEditProject: (project: Project) => void;
  onCheckProject: (project: Project) => void;
  onCheckAllProjects: () => void;
  onDeleteDomain: (domain: DomainItem) => void;
  onDeletePayment: (payment: PaymentItem) => void;
  onOpenFiles: (project: Project) => void;
  onOpenShell: (project: Project) => void;
  onSaveDomain: (input: DomainItemInput) => void;
  onSavePayment: (input: PaymentItemInput) => void;
  onSelectProject: (projectId: string) => void;
  onSearchChange: (search: string) => void;
  onServerFilterChange: (serverId: string) => void;
  onStatusFilterChange: (status: string) => void;
  onTagFilterChange: (tag: string) => void;
  projectDeleteConfirm: boolean;
  projectDeleteError: unknown;
  projectDeletePending: boolean;
  projectHealthError: unknown;
  projectHealthPending: boolean;
  projectHealthAllError: unknown;
  projectHealthAllPending: boolean;
  projectHealthResult: ProjectHealthResult | null;
  paymentError: unknown;
  paymentItems: PaymentItem[];
  paymentPending: boolean;
  projectItems: Project[];
  search: string;
  selectedProject?: Project;
  selectedServer?: Server;
  serverFilter: string;
  serverItems: Server[];
  statusFilter: string;
  tagFilter: string;
  toggleDeleteConfirm: () => void;
}) {
  const [domainForm, setDomainForm] = useState({
    hostname: "",
    registrar: "",
    sslExpiresAt: "",
    paymentItemId: "",
  });
  const [paymentForm, setPaymentForm] = useState({
    name: "",
    itemType: "hosting",
    dueDate: "",
    amount: "",
    currency: "USD",
    provider: "",
  });
  const selectedProjectPayments = paymentItems.filter(
    (payment) =>
      !selectedProject ||
      payment.projectId === selectedProject.id ||
      payment.serverId === selectedProject.serverId,
  );
  const selectedProjectDomains = domainItems.filter(
    (domain) => !selectedProject || domain.projectId === selectedProject.id,
  );

  return (
    <>
      <section className="status-grid" aria-label="Project overview">
        <Metric label="Projects" value={allProjectItems.length.toString()} />
        <Metric label="Servers" value={serverItems.length.toString()} />
        <Metric
          label="Warnings"
          value={allProjectItems
            .filter((project) => project.status !== "ok")
            .length.toString()}
        />
        <Metric label="Filtered" value={projectItems.length.toString()} />
      </section>

      <section className="content-grid records-layout">
        <div className="panel table-panel">
          <div className="panel-toolbar stacked-toolbar projects-toolbar">
            <div className="search-field">
              <Search size={17} />
              <input
                onChange={(event) => onSearchChange(event.target.value)}
                placeholder="Search projects, domains, repos"
                value={search}
              />
            </div>
            <select
              aria-label="Status filter"
              onChange={(event) => onStatusFilterChange(event.target.value)}
              value={statusFilter}
            >
              <option value="all">All statuses</option>
              {statusOptions.map((status) => (
                <option key={status.value} value={status.value}>
                  {status.label}
                </option>
              ))}
            </select>
            <select
              aria-label="Server filter"
              onChange={(event) => onServerFilterChange(event.target.value)}
              value={serverFilter}
            >
              <option value="all">All servers</option>
              {serverItems.map((server) => (
                <option key={server.id} value={server.id}>
                  {server.name}
                </option>
              ))}
            </select>
            <select
              aria-label="Tag filter"
              onChange={(event) => onTagFilterChange(event.target.value)}
              value={tagFilter}
            >
              <option value="all">All tags</option>
              {allTags.map((tag) => (
                <option key={tag} value={tag}>
                  {tag}
                </option>
              ))}
            </select>
            <button
              className="secondary-button"
              disabled={projectHealthAllPending || allProjectItems.length === 0}
              onClick={onCheckAllProjects}
              type="button"
            >
              <Activity size={17} />
              <span>{projectHealthAllPending ? "Running checks" : "Check all"}</span>
            </button>
          </div>

          {error ? (
            <PanelState
              icon={<AlertTriangle size={20} />}
              title="Projects unavailable"
              detail={readError(error)}
            />
          ) : isLoading ? (
            <PanelState title="Loading projects" detail="Reading local data." />
          ) : (
            <div className="project-table" role="table" aria-label="Projects">
              <div className="project-row table-head" role="row">
                <span>Project</span>
                <span>Environment</span>
                <span>Server</span>
                <span>Status</span>
                <span>Updated</span>
              </div>
              {projectItems.length === 0 ? (
                <div className="table-empty">No projects match the current filters.</div>
              ) : (
                projectItems.map((project) => {
                  const server = serverItems.find(
                    (item) => item.id === project.serverId,
                  );

                  return (
                    <button
                      className={
                        project.id === selectedProject?.id
                          ? "project-row selected"
                          : "project-row"
                      }
                      key={project.id}
                      onClick={() => onSelectProject(project.id)}
                      role="row"
                      type="button"
                    >
                      <span className="project-primary-cell">
                        <strong>{project.name}</strong>
                        <small>{project.repoUrl ?? project.remotePath}</small>
                      </span>
                      <span className="project-environment-cell">
                        {project.environment}
                      </span>
                      <span className="project-server-cell">
                        {server?.host ?? "Not linked"}
                      </span>
                      <span className="project-status-cell">
                        <StatusBadge status={project.status} />
                      </span>
                      <span className="project-updated-cell">
                        {formatDate(project.updatedAt)}
                      </span>
                    </button>
                  );
                })
              )}
            </div>
          )}
        </div>

        {selectedProject ? (
          <aside className="panel detail-panel inspector-panel">
            <div className="detail-header">
              <div>
                <p className="eyebrow">Selected project</p>
                <h3>{selectedProject.name}</h3>
              </div>
              <StatusBadge status={selectedProject.status} />
            </div>

            <dl className="detail-list">
              <div>
                <dt>Remote path</dt>
                <dd>{selectedProject.remotePath}</dd>
              </div>
              <div>
                <dt>Health URL</dt>
                <dd>{selectedProject.healthUrl ?? "Not set"}</dd>
              </div>
              <div>
                <dt>Server</dt>
                <dd>
                  {selectedServer
                    ? `${selectedServer.user}@${selectedServer.host}:${selectedServer.port}`
                    : "Not linked"}
                </dd>
              </div>
              <div>
                <dt>Auth</dt>
                <dd>{selectedServer?.authMethod ?? "Unknown"}</dd>
              </div>
              {selectedProject.notes && (
                <div>
                  <dt>Notes</dt>
                  <dd>{selectedProject.notes}</dd>
                </div>
              )}
            </dl>

            <div className="tag-list">
              {selectedProject.tags.map((tag) => (
                <span key={tag}>{tag}</span>
              ))}
            </div>

            {projectDeleteError ? (
              <ErrorBanner message={readError(projectDeleteError)} />
            ) : null}

            {projectHealthError ? (
              <ErrorBanner message={readError(projectHealthError)} />
            ) : null}

            {projectHealthAllError ? (
              <ErrorBanner message={readError(projectHealthAllError)} />
            ) : null}

            {projectHealthAllPending ? (
              <div className="connection-result">
                <strong>Running checks</strong>
                <span>
                  Checking {allProjectItems.length} projects. Statuses will refresh
                  when the run completes.
                </span>
              </div>
            ) : null}

            {projectHealthResult ? (
              <div className={`connection-result ${projectHealthResult.status}`}>
                <strong>{projectHealthResult.summary}</strong>
                <span>{formatDate(projectHealthResult.checkedAt)}</span>
                <div className="probe-list">
                  <ProbeLine probe={projectHealthResult.http} />
                  <ProbeLine probe={projectHealthResult.ssh} />
                  <ProbeLine probe={projectHealthResult.ssl} />
                  <ProbeLine probe={projectHealthResult.payment} />
                </div>
              </div>
            ) : null}

            <section className="project-related-section">
              <div className="project-related-header">
                <div>
                  <p className="eyebrow">Domains</p>
                  <strong>{selectedProjectDomains.length} records</strong>
                </div>
                <Globe2 size={17} />
              </div>

              {domainError ? <ErrorBanner message={readError(domainError)} /> : null}

              <div className="related-list">
                {selectedProjectDomains.length === 0 ? (
                  <span>No domains linked.</span>
                ) : (
                  selectedProjectDomains.map((domain) => {
                    const linkedPayment = selectedProjectPayments.find(
                      (payment) => payment.id === domain.paymentItemId,
                    );

                    return (
                      <div className="related-item" key={domain.id}>
                        <div>
                          <strong>{domain.hostname}</strong>
                          <span>
                            SSL {domain.sslExpiresAt ?? "unknown"}
                            {domain.registrar ? ` - ${domain.registrar}` : ""}
                            {linkedPayment ? ` - ${linkedPayment.name}` : ""}
                          </span>
                        </div>
                        <button
                          className="icon-button"
                          disabled={domainPending}
                          onClick={() => onDeleteDomain(domain)}
                          title="Delete domain"
                          type="button"
                        >
                          <Trash2 size={16} />
                        </button>
                      </div>
                    );
                  })
                )}
              </div>

              <div className="related-form">
                <input
                  aria-label="Domain hostname"
                  placeholder="hostname"
                  value={domainForm.hostname}
                  onChange={(event) =>
                    setDomainForm((form) => ({
                      ...form,
                      hostname: event.target.value,
                    }))
                  }
                />
                <input
                  aria-label="SSL expires"
                  type="date"
                  value={domainForm.sslExpiresAt}
                  onChange={(event) =>
                    setDomainForm((form) => ({
                      ...form,
                      sslExpiresAt: event.target.value,
                    }))
                  }
                />
                <input
                  aria-label="Registrar"
                  placeholder="registrar"
                  value={domainForm.registrar}
                  onChange={(event) =>
                    setDomainForm((form) => ({
                      ...form,
                      registrar: event.target.value,
                    }))
                  }
                />
                <select
                  aria-label="Linked payment"
                  value={domainForm.paymentItemId}
                  onChange={(event) =>
                    setDomainForm((form) => ({
                      ...form,
                      paymentItemId: event.target.value,
                    }))
                  }
                >
                  <option value="">No payment</option>
                  {selectedProjectPayments.map((payment) => (
                    <option key={payment.id} value={payment.id}>
                      {payment.name}
                    </option>
                  ))}
                </select>
                <button
                  className="secondary-button"
                  disabled={!domainForm.hostname.trim() || domainPending}
                  onClick={() => {
                    onSaveDomain({
                      projectId: selectedProject.id,
                      hostname: domainForm.hostname,
                      sslExpiresAt: domainForm.sslExpiresAt || undefined,
                      registrar: domainForm.registrar || undefined,
                      paymentItemId: domainForm.paymentItemId || undefined,
                    });
                    setDomainForm({
                      hostname: "",
                      registrar: "",
                      sslExpiresAt: "",
                      paymentItemId: "",
                    });
                  }}
                  type="button"
                >
                  <Plus size={16} />
                  <span>Add domain</span>
                </button>
              </div>
            </section>

            <section className="project-related-section">
              <div className="project-related-header">
                <div>
                  <p className="eyebrow">Payments</p>
                  <strong>{selectedProjectPayments.length} records</strong>
                </div>
                <CreditCard size={17} />
              </div>

              {paymentError ? <ErrorBanner message={readError(paymentError)} /> : null}

              <div className="related-list">
                {selectedProjectPayments.length === 0 ? (
                  <span>No payment records linked.</span>
                ) : (
                  selectedProjectPayments.map((payment) => (
                    <div className="related-item" key={payment.id}>
                      <div>
                        <strong>{payment.name}</strong>
                        <span>
                          {payment.itemType} - due {payment.dueDate}
                          {payment.amount
                            ? ` - ${payment.amount} ${payment.currency ?? ""}`
                            : ""}
                          {payment.provider ? ` - ${payment.provider}` : ""}
                        </span>
                      </div>
                      <button
                        className="icon-button"
                        disabled={paymentPending}
                        onClick={() => onDeletePayment(payment)}
                        title="Delete payment"
                        type="button"
                      >
                        <Trash2 size={16} />
                      </button>
                    </div>
                  ))
                )}
              </div>

              <div className="related-form payment-form">
                <input
                  aria-label="Payment name"
                  placeholder="name"
                  value={paymentForm.name}
                  onChange={(event) =>
                    setPaymentForm((form) => ({
                      ...form,
                      name: event.target.value,
                    }))
                  }
                />
                <select
                  aria-label="Payment type"
                  value={paymentForm.itemType}
                  onChange={(event) =>
                    setPaymentForm((form) => ({
                      ...form,
                      itemType: event.target.value,
                    }))
                  }
                >
                  <option value="hosting">Hosting</option>
                  <option value="domain">Domain</option>
                  <option value="subscription">Subscription</option>
                  <option value="license">License</option>
                  <option value="other">Other</option>
                </select>
                <input
                  aria-label="Payment due date"
                  type="date"
                  value={paymentForm.dueDate}
                  onChange={(event) =>
                    setPaymentForm((form) => ({
                      ...form,
                      dueDate: event.target.value,
                    }))
                  }
                />
                <input
                  aria-label="Payment amount"
                  min={0}
                  placeholder="amount"
                  type="number"
                  value={paymentForm.amount}
                  onChange={(event) =>
                    setPaymentForm((form) => ({
                      ...form,
                      amount: event.target.value,
                    }))
                  }
                />
                <input
                  aria-label="Payment provider"
                  placeholder="provider"
                  value={paymentForm.provider}
                  onChange={(event) =>
                    setPaymentForm((form) => ({
                      ...form,
                      provider: event.target.value,
                    }))
                  }
                />
                <button
                  className="secondary-button"
                  disabled={
                    !paymentForm.name.trim() ||
                    !paymentForm.dueDate ||
                    paymentPending
                  }
                  onClick={() => {
                    onSavePayment({
                      projectId: selectedProject.id,
                      serverId: selectedProject.serverId,
                      name: paymentForm.name,
                      itemType: paymentForm.itemType,
                      dueDate: paymentForm.dueDate,
                      amount: paymentForm.amount
                        ? Number(paymentForm.amount)
                        : undefined,
                      currency: paymentForm.currency || undefined,
                      provider: paymentForm.provider || undefined,
                    });
                    setPaymentForm({
                      name: "",
                      itemType: "hosting",
                      dueDate: "",
                      amount: "",
                      currency: "USD",
                      provider: "",
                    });
                  }}
                  type="button"
                >
                  <Plus size={16} />
                  <span>Add payment</span>
                </button>
              </div>
            </section>

            <div className="quick-actions">
              <button
                disabled={projectHealthPending}
                onClick={() => onCheckProject(selectedProject)}
                type="button"
              >
                <Activity size={17} />
                <span>{projectHealthPending ? "Checking" : "Check"}</span>
              </button>
              <button onClick={() => onOpenFiles(selectedProject)} type="button">
                <FileCode2 size={17} />
                <span>Files</span>
              </button>
              <button onClick={() => onOpenShell(selectedProject)} type="button">
                <TerminalSquare size={17} />
                <span>Shell</span>
              </button>
              <button onClick={() => onEditProject(selectedProject)} type="button">
                <Edit2 size={17} />
                <span>Edit</span>
              </button>
            </div>

            <div className="delete-row">
              {projectDeleteConfirm ? (
                <>
                  <button
                    className="danger-button"
                    disabled={projectDeletePending}
                    onClick={() => onDeleteProject(selectedProject)}
                    type="button"
                  >
                    <Trash2 size={17} />
                    <span>{projectDeletePending ? "Deleting" : "Confirm"}</span>
                  </button>
                  <button
                    className="secondary-button"
                    onClick={toggleDeleteConfirm}
                    type="button"
                  >
                    <X size={17} />
                    <span>Cancel</span>
                  </button>
                </>
              ) : (
                <button
                  className="secondary-danger-button"
                  onClick={toggleDeleteConfirm}
                  type="button"
                >
                  <Trash2 size={17} />
                  <span>Delete project</span>
                </button>
              )}
            </div>
          </aside>
        ) : (
          <aside className="panel detail-panel inspector-panel empty-panel">
            <p className="eyebrow">Selected project</p>
            <h3>No project selected</h3>
          </aside>
        )}
      </section>
    </>
  );
}

function ProbeLine({ probe }: { probe: HealthProbeResult }) {
  return (
    <small>
      {probe.name.toUpperCase()}: {probe.status}
      {probe.statusCode ? ` ${probe.statusCode}` : ""} - {probe.message}
    </small>
  );
}
