use crate::error::{AppError, AppResult};
use crate::models::{CredentialRefInput, CredentialRefResult};
use keyring::use_native_store;
use keyring_core::{Entry, Error as KeyringError};
use std::sync::Once;

const SERVICE_NAME: &str = "ops-dock";
static KEYRING_INIT: Once = Once::new();

pub fn save_ref(input: CredentialRefInput) -> AppResult<CredentialRefResult> {
    let credential_ref = normalize_credential_ref(input.credential_ref)?;

    if input.secret.is_empty() {
        return Err(AppError::validation("Secret is required"));
    }

    entry(&credential_ref)?.set_password(&input.secret)?;

    Ok(CredentialRefResult {
        credential_ref,
        saved: true,
    })
}

pub fn delete_ref(credential_ref: String) -> AppResult<CredentialRefResult> {
    let credential_ref = normalize_credential_ref(credential_ref)?;

    match entry(&credential_ref)?.delete_credential() {
        Ok(()) | Err(KeyringError::NoEntry) => Ok(CredentialRefResult {
            credential_ref,
            saved: false,
        }),
        Err(error) => Err(error.into()),
    }
}

pub fn has_ref(credential_ref: &str) -> AppResult<bool> {
    let credential_ref = normalize_credential_ref(credential_ref.to_string())?;

    match entry(&credential_ref)?.get_password() {
        Ok(_) => Ok(true),
        Err(KeyringError::NoEntry) => Ok(false),
        Err(error) => Err(error.into()),
    }
}

pub fn get_ref_secret(credential_ref: &str) -> AppResult<Option<String>> {
    let credential_ref = normalize_credential_ref(credential_ref.to_string())?;

    match entry(&credential_ref)?.get_password() {
        Ok(secret) => Ok(Some(secret)),
        Err(KeyringError::NoEntry) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

fn entry(credential_ref: &str) -> AppResult<Entry> {
    init_keyring();
    Entry::new(SERVICE_NAME, credential_ref).map_err(Into::into)
}

fn init_keyring() {
    KEYRING_INIT.call_once(|| {
        let _ = use_native_store(false);
    });
}

fn normalize_credential_ref(credential_ref: String) -> AppResult<String> {
    let credential_ref = credential_ref.trim().to_string();

    if credential_ref.is_empty() {
        return Err(AppError::validation("Credential ref is required"));
    }

    Ok(credential_ref)
}
