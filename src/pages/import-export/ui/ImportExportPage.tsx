import { useMutation } from "@tanstack/react-query";
import { CheckCircle2, Download, Play, Upload } from "lucide-react";
import { useState } from "react";
import {
  applyConfigImport,
  exportConfigYaml,
  previewConfigImport,
} from "../../../entities/config-io/api/configIoApi";
import type {
  ConfigImportApplyResult,
  ConfigImportChange,
  ConfigImportPreview,
} from "../../../entities/config-io/model/types";
import { formatDate } from "../../../shared/lib/date";
import { readError } from "../../../shared/lib/error";
import { ErrorBanner } from "../../../shared/ui/ErrorBanner";
import { PanelState } from "../../../shared/ui/PanelState";

export function ImportExportPage() {
  const [yaml, setYaml] = useState("");
  const [preview, setPreview] = useState<ConfigImportPreview | null>(null);
  const [applyResult, setApplyResult] = useState<ConfigImportApplyResult | null>(null);

  const exportMutation = useMutation({
    mutationFn: exportConfigYaml,
    onSuccess: (result) => {
      setYaml(result);
      setPreview(null);
      setApplyResult(null);
    },
  });
  const previewMutation = useMutation({
    mutationFn: previewConfigImport,
    onSuccess: (result) => {
      setPreview(result);
      setApplyResult(null);
    },
  });
  const applyMutation = useMutation({
    mutationFn: applyConfigImport,
    onSuccess: setApplyResult,
  });
  const error = exportMutation.error ?? previewMutation.error ?? applyMutation.error;

  return (
    <section className="import-grid">
      <div className="panel import-editor-panel">
        {error ? <ErrorBanner message={readError(error)} /> : null}
        <div className="import-actions">
          <button
            className="secondary-button"
            disabled={exportMutation.isPending}
            onClick={() => exportMutation.mutate()}
            type="button"
          >
            <Download size={17} />
            <span>{exportMutation.isPending ? "Exporting" : "Export"}</span>
          </button>
          <button
            className="primary-button"
            disabled={previewMutation.isPending || yaml.trim().length === 0}
            onClick={() => previewMutation.mutate(yaml)}
            type="button"
          >
            <Play size={17} />
            <span>{previewMutation.isPending ? "Parsing" : "Preview"}</span>
          </button>
          <button
            className="primary-button"
            disabled={!preview?.valid || applyMutation.isPending}
            onClick={() => preview && applyMutation.mutate(preview)}
            type="button"
          >
            <Upload size={17} />
            <span>{applyMutation.isPending ? "Applying" : "Apply"}</span>
          </button>
        </div>
        <textarea
          aria-label="YAML configuration"
          className="yaml-editor"
          onChange={(event) => {
            setYaml(event.target.value);
            setPreview(null);
            setApplyResult(null);
          }}
          spellCheck={false}
          value={yaml}
        />
      </div>

      <div className="panel import-preview-panel">
        {applyResult ? (
          <div className="connection-result ok">
            <strong>Import applied</strong>
            <span>{formatDate(applyResult.appliedAt)}</span>
            {applyResult.backupPath ? <code>{applyResult.backupPath}</code> : null}
          </div>
        ) : null}

        {preview ? (
          <>
            <div className={preview.valid ? "import-summary valid" : "import-summary invalid"}>
              <CheckCircle2 size={18} />
              <div>
                <strong>{preview.valid ? "Ready to apply" : "Review required"}</strong>
                <span>
                  {preview.summary.creates} creates · {preview.summary.updates} updates ·{" "}
                  {preview.summary.warnings} warnings · {preview.summary.errors} errors
                </span>
              </div>
            </div>
            <div className="import-change-list">
              {preview.changes.map((change) => (
                <ImportChangeRow
                  change={change}
                  key={`${change.entity}-${change.id}-${change.action}`}
                />
              ))}
            </div>
          </>
        ) : (
          <PanelState
            title="No import preview"
            detail="Export current config or paste YAML, then run preview."
          />
        )}
      </div>
    </section>
  );
}

function ImportChangeRow({ change }: { change: ConfigImportChange }) {
  return (
    <div className={`import-change-row ${change.action}`}>
      <span>{change.action}</span>
      <strong>
        {change.entity}: {change.name}
      </strong>
      <small>{change.message}</small>
    </div>
  );
}
