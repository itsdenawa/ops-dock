import { useState, type FormEvent } from "react";
import { authMethodOptions } from "../../../entities/server/model/options";
import type {
  AuthMethod,
  Server,
  ServerInput,
} from "../../../entities/server/model/types";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { Modal } from "../../../shared/ui/Modal";
import { ModalActions } from "../../../shared/ui/ModalActions";

export function ServerFormModal({
  error,
  isSaving,
  mode,
  onClose,
  onSubmit,
  server,
}: {
  error: unknown;
  isSaving: boolean;
  mode: "create" | "edit";
  onClose: () => void;
  onSubmit: (input: ServerInput) => void;
  server?: Server;
}) {
  const [name, setName] = useState(server?.name ?? "");
  const [host, setHost] = useState(server?.host ?? "");
  const [port, setPort] = useState((server?.port ?? 22).toString());
  const [user, setUser] = useState(server?.user ?? "deploy");
  const [authMethod, setAuthMethod] = useState<AuthMethod>(
    server?.authMethod ?? "key",
  );
  const [keyPath, setKeyPath] = useState(server?.keyPath ?? "");
  const [credentialRef, setCredentialRef] = useState(server?.credentialRef ?? "");
  const [fingerprint, setFingerprint] = useState(server?.fingerprint ?? "");
  const [notes, setNotes] = useState(server?.notes ?? "");

  function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    onSubmit({
      id: server?.id,
      name,
      host,
      port: Number(port),
      user,
      authMethod,
      keyPath,
      credentialRef,
      fingerprint,
      notes,
    });
  }

  return (
    <Modal
      onClose={onClose}
      title={mode === "create" ? "New server" : "Edit server"}
    >
      <form className="modal-form" onSubmit={submit}>
        {error ? <ErrorBanner message={readError(error)} /> : null}

        <div className="form-grid">
          <label className="form-field">
            <span>Name</span>
            <input
              onChange={(event) => setName(event.target.value)}
              required
              value={name}
            />
          </label>
          <label className="form-field">
            <span>Host/IP</span>
            <input
              onChange={(event) => setHost(event.target.value)}
              required
              value={host}
            />
          </label>
          <label className="form-field">
            <span>SSH port</span>
            <input
              max={65535}
              min={1}
              onChange={(event) => setPort(event.target.value)}
              required
              type="number"
              value={port}
            />
          </label>
          <label className="form-field">
            <span>SSH user</span>
            <input
              onChange={(event) => setUser(event.target.value)}
              required
              value={user}
            />
          </label>
          <label className="form-field">
            <span>Auth method</span>
            <select
              onChange={(event) => setAuthMethod(event.target.value as AuthMethod)}
              value={authMethod}
            >
              {authMethodOptions.map((option) => (
                <option key={option.value} value={option.value}>
                  {option.label}
                </option>
              ))}
            </select>
          </label>
          <label className="form-field">
            <span>Credential ref</span>
            <input
              onChange={(event) => setCredentialRef(event.target.value)}
              value={credentialRef}
            />
          </label>
          <label className="form-field full-span">
            <span>Private key path</span>
            <input
              disabled={authMethod !== "key"}
              onChange={(event) => setKeyPath(event.target.value)}
              placeholder="C:\\Users\\you\\.ssh\\id_ed25519"
              value={keyPath}
            />
          </label>
          <label className="form-field full-span">
            <span>Fingerprint</span>
            <input
              onChange={(event) => setFingerprint(event.target.value)}
              value={fingerprint}
            />
          </label>
          <label className="form-field full-span">
            <span>Notes</span>
            <textarea
              onChange={(event) => setNotes(event.target.value)}
              rows={3}
              value={notes}
            />
          </label>
        </div>

        <ModalActions disabled={isSaving} isSaving={isSaving} onClose={onClose} />
      </form>
    </Modal>
  );
}
