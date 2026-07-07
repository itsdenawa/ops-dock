import { Save, X } from "lucide-react";

export function ModalActions({
  disabled,
  isSaving,
  onClose,
}: {
  disabled: boolean;
  isSaving: boolean;
  onClose: () => void;
}) {
  return (
    <div className="modal-actions">
      <button className="secondary-button" onClick={onClose} type="button">
        <X size={17} />
        <span>Cancel</span>
      </button>
      <button className="primary-button" disabled={disabled} type="submit">
        <Save size={17} />
        <span>{isSaving ? "Saving" : "Save"}</span>
      </button>
    </div>
  );
}
