import {
  AlertTriangle,
  Edit2,
  KeyRound,
  Save,
  ShieldCheck,
  Trash2,
  X,
} from "lucide-react";
import { useState } from "react";
import type { Project } from "../../../entities/project/model/types";
import type {
  Server,
  ServerConnectionTestResult,
} from "../../../entities/server/model/types";
import { formatDate } from "../../../shared/lib/date";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { Metric } from "../../../shared/ui/Metric";
import { PanelState } from "../../../shared/ui/PanelState";

export function ServersPage({
  error,
  isLoading,
  onDeleteServer,
  onEditServer,
  onDeleteCredential,
  onSaveCredential,
  onAcceptFingerprint,
  onSelectServer,
  onTestServer,
  projectItems,
  selectedServer,
  credentialDeleteError,
  credentialDeletePending,
  credentialSaveError,
  credentialSavePending,
  fingerprintAcceptError,
  fingerprintAcceptPending,
  serverDeleteConfirm,
  serverDeleteError,
  serverDeletePending,
  serverItems,
  serverTestError,
  serverTestPending,
  serverTestResult,
  toggleDeleteConfirm,
}: {
  error: unknown;
  isLoading: boolean;
  onDeleteServer: (server: Server) => void;
  onEditServer: (server: Server) => void;
  onDeleteCredential: (credentialRef: string) => void;
  onSaveCredential: (credentialRef: string, secret: string) => void;
  onAcceptFingerprint: (server: Server, fingerprint: string) => void;
  onSelectServer: (serverId: string) => void;
  onTestServer: (server: Server) => void;
  projectItems: Project[];
  selectedServer?: Server;
  credentialDeleteError: unknown;
  credentialDeletePending: boolean;
  credentialSaveError: unknown;
  credentialSavePending: boolean;
  fingerprintAcceptError: unknown;
  fingerprintAcceptPending: boolean;
  serverDeleteConfirm: boolean;
  serverDeleteError: unknown;
  serverDeletePending: boolean;
  serverItems: Server[];
  serverTestError: unknown;
  serverTestPending: boolean;
  serverTestResult: ServerConnectionTestResult | null;
  toggleDeleteConfirm: () => void;
}) {
  const [secret, setSecret] = useState("");
  const linkedProjectCount = selectedServer
    ? projectItems.filter((project) => project.serverId === selectedServer.id).length
    : 0;
  const activeCredentialRef = selectedServer?.credentialRef?.trim();
  const canSaveSecret = Boolean(activeCredentialRef && secret.length > 0);
  const canAcceptFingerprint = Boolean(
    selectedServer &&
      serverTestResult?.serverId === selectedServer.id &&
      serverTestResult.fingerprintStatus === "changed" &&
      serverTestResult.fingerprint,
  );

  return (
    <>
      <section className="status-grid" aria-label="Server overview">
        <Metric label="Servers" value={serverItems.length.toString()} />
        <Metric
          label="SSH keys"
          value={serverItems
            .filter((server) => server.authMethod === "key")
            .length.toString()}
        />
        <Metric
          label="Agent auth"
          value={serverItems
            .filter((server) => server.authMethod === "agent")
            .length.toString()}
        />
        <Metric label="Linked projects" value={projectItems.length.toString()} />
      </section>

      <section className="servers-grid records-layout">
        <div className="panel table-panel">
          {error ? (
            <PanelState
              icon={<AlertTriangle size={20} />}
              title="Servers unavailable"
              detail={readError(error)}
            />
          ) : isLoading ? (
            <PanelState title="Loading servers" detail="Reading local data." />
          ) : (
            <div className="project-table servers-table" role="table" aria-label="Servers">
              <div className="server-row table-head" role="row">
                <span>Server</span>
                <span>Host</span>
                <span>Auth</span>
                <span>Projects</span>
                <span>Last check</span>
              </div>
              {serverItems.length === 0 ? (
                <div className="table-empty">No servers have been added.</div>
              ) : (
                serverItems.map((server) => (
                  <button
                    className={
                      server.id === selectedServer?.id
                        ? "server-row selected"
                        : "server-row"
                    }
                    key={server.id}
                    onClick={() => onSelectServer(server.id)}
                    role="row"
                    type="button"
                  >
                    <span className="server-primary-cell">
                      <strong>{server.name}</strong>
                      <small>{server.user}</small>
                    </span>
                    <span className="server-host-cell">
                      {server.host}:{server.port}
                    </span>
                    <span className="server-auth-cell">{server.authMethod}</span>
                    <span className="server-projects-cell">
                      {
                        projectItems.filter(
                          (project) => project.serverId === server.id,
                        ).length
                      }
                    </span>
                    <span className="server-updated-cell">{formatDate(server.updatedAt)}</span>
                  </button>
                ))
              )}
            </div>
          )}
        </div>

        {selectedServer ? (
          <aside className="panel detail-panel inspector-panel">
            <div className="detail-header">
              <div>
                <p className="eyebrow">Selected server</p>
                <h3>{selectedServer.name}</h3>
              </div>
              <span className="status-badge unknown">{selectedServer.authMethod}</span>
            </div>

            <dl className="detail-list">
              <div>
                <dt>Host</dt>
                <dd>
                  {selectedServer.host}:{selectedServer.port}
                </dd>
              </div>
              <div>
                <dt>SSH user</dt>
                <dd>{selectedServer.user}</dd>
              </div>
              <div>
                <dt>Credential ref</dt>
                <dd>{selectedServer.credentialRef ?? "Not set"}</dd>
              </div>
              <div>
                <dt>Key path</dt>
                <dd>{selectedServer.keyPath ?? "Not set"}</dd>
              </div>
              <div>
                <dt>Fingerprint</dt>
                <dd>{selectedServer.fingerprint ?? "Pending"}</dd>
              </div>
              <div>
                <dt>Linked projects</dt>
                <dd>{linkedProjectCount}</dd>
              </div>
              {selectedServer.notes && (
                <div>
                  <dt>Notes</dt>
                  <dd>{selectedServer.notes}</dd>
                </div>
              )}
            </dl>

            {serverDeleteError ? (
              <ErrorBanner message={readError(serverDeleteError)} />
            ) : null}
            {serverTestError ? (
              <ErrorBanner message={readError(serverTestError)} />
            ) : null}
            {credentialSaveError ? (
              <ErrorBanner message={readError(credentialSaveError)} />
            ) : null}
            {credentialDeleteError ? (
              <ErrorBanner message={readError(credentialDeleteError)} />
            ) : null}
            {fingerprintAcceptError ? (
              <ErrorBanner message={readError(fingerprintAcceptError)} />
            ) : null}

            {serverTestResult ? (
              <div
                className={
                  serverTestResult.reachable &&
                  serverTestResult.fingerprintStatus !== "changed"
                    ? "connection-result ok"
                    : "connection-result warning"
                }
              >
                <div>
                  <strong>{serverTestResult.status}</strong>
                  <span>{serverTestResult.message}</span>
                </div>
                {serverTestResult.sshBanner && (
                  <code>{serverTestResult.sshBanner}</code>
                )}
                {serverTestResult.fingerprint && (
                  <small>Current: {serverTestResult.fingerprint}</small>
                )}
                <small>
                  Fingerprint: {serverTestResult.fingerprintStatus}
                  {" | "}
                  Auth: {serverTestResult.authStatus}
                  {serverTestResult.checkedAt
                    ? ` | ${formatDate(serverTestResult.checkedAt)}`
                    : ""}
                </small>
                {canAcceptFingerprint && selectedServer ? (
                  <button
                    className="secondary-button"
                    disabled={fingerprintAcceptPending}
                    onClick={() => {
                      if (serverTestResult.fingerprint) {
                        onAcceptFingerprint(
                          selectedServer,
                          serverTestResult.fingerprint,
                        );
                      }
                    }}
                    type="button"
                  >
                    <ShieldCheck size={17} />
                    <span>
                      {fingerprintAcceptPending
                        ? "Saving fingerprint"
                        : "Trust fingerprint"}
                    </span>
                  </button>
                ) : null}
              </div>
            ) : null}

            <div className="credential-box">
              <div>
                <p className="eyebrow">OS keychain</p>
                <strong>{activeCredentialRef ?? "No credential ref"}</strong>
              </div>
              <input
                disabled={!activeCredentialRef}
                onChange={(event) => setSecret(event.target.value)}
                placeholder="Secret value"
                type="password"
                value={secret}
              />
              <div className="credential-actions">
                <button
                  className="secondary-button"
                  disabled={!canSaveSecret || credentialSavePending}
                  onClick={() => {
                    if (activeCredentialRef) {
                      onSaveCredential(activeCredentialRef, secret);
                      setSecret("");
                    }
                  }}
                  type="button"
                >
                  <Save size={17} />
                  <span>{credentialSavePending ? "Saving" : "Save secret"}</span>
                </button>
                <button
                  className="secondary-button"
                  disabled={!activeCredentialRef || credentialDeletePending}
                  onClick={() => {
                    if (activeCredentialRef) {
                      onDeleteCredential(activeCredentialRef);
                      setSecret("");
                    }
                  }}
                  type="button"
                >
                  <ShieldCheck size={17} />
                  <span>{credentialDeletePending ? "Deleting" : "Clear"}</span>
                </button>
              </div>
            </div>

            <div className="quick-actions">
              <button
                disabled={serverTestPending}
                onClick={() => onTestServer(selectedServer)}
                type="button"
              >
                <KeyRound size={17} />
                <span>{serverTestPending ? "Testing" : "Test SSH"}</span>
              </button>
              <button onClick={() => onEditServer(selectedServer)} type="button">
                <Edit2 size={17} />
                <span>Edit</span>
              </button>
            </div>

            <div className="delete-row">
              {serverDeleteConfirm ? (
                <>
                  <button
                    className="danger-button"
                    disabled={serverDeletePending}
                    onClick={() => onDeleteServer(selectedServer)}
                    type="button"
                  >
                    <Trash2 size={17} />
                    <span>{serverDeletePending ? "Deleting" : "Confirm"}</span>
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
                  <span>Delete server</span>
                </button>
              )}
            </div>
          </aside>
        ) : (
          <aside className="panel detail-panel inspector-panel empty-panel">
            <p className="eyebrow">Selected server</p>
            <h3>No server selected</h3>
          </aside>
        )}
      </section>
    </>
  );
}
