//! `SecretStore` (ADR-0015 "Geheimnisse", ADR-0011): the user's own credentials per platform.
//! - Small secrets (key, token) live in the Windows Credential Manager, target `ichi/<platform>/<kind>`, via
//!   `keyring`; at most `CREDENTIAL_MAX_BYTES` per entry.
//! - Cookie sets live DPAPI-encrypted (`CryptProtectData`, user scope) in `<secrets_dir>\<platform>.bin`.
//!
//! Secrets never reach the DB, logs, IPC, events or error texts: `Secret` has no `Display`, `Clone` or serde and
//! its `Debug` is redacted, so no DTO can carry one; `SecretError` is a code without content. Plaintext buffers
//! are zeroed on drop (`zeroize`).
use crate::domain::Platform;
use std::path::{Path, PathBuf};
use zeroize::Zeroizing;

/// Upper limit of one Credential Manager entry (`CRED_MAX_CREDENTIAL_BLOB_SIZE`).
pub const CREDENTIAL_MAX_BYTES: usize = 2560;

/// A plaintext secret. Read it only where it is sent to the issuing platform.
pub struct Secret(Zeroizing<Vec<u8>>);

impl Secret {
    pub fn new(bytes: Vec<u8>) -> Self {
        Secret(Zeroizing::new(bytes))
    }

    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    pub fn expose_str(&self) -> Option<&str> {
        std::str::from_utf8(&self.0).ok()
    }
}

impl From<&str> for Secret {
    fn from(s: &str) -> Self {
        Secret::new(s.as_bytes().to_vec())
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(<redacted>)")
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SecretKind {
    ApiKey,
    AccessToken,
    RefreshToken,
    /// Client secret of the user's own OAuth client (`OAuthOwnClient`), never one of a foreign application.
    ClientSecret,
    /// Session cookies of the platform domains (`WebSession`); always in the DPAPI file.
    Cookies,
    /// The user's account ID at the platform (Steam: SteamID64 from OpenID). Not a credential, but personal and
    /// never logged, so it is kept out of the DB as well.
    AccountId,
}

impl SecretKind {
    pub const SMALL: [SecretKind; 5] = [
        SecretKind::ApiKey,
        SecretKind::AccountId,
        SecretKind::AccessToken,
        SecretKind::RefreshToken,
        SecretKind::ClientSecret,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            SecretKind::ApiKey => "api_key",
            SecretKind::AccessToken => "access_token",
            SecretKind::RefreshToken => "refresh_token",
            SecretKind::ClientSecret => "client_secret",
            SecretKind::Cookies => "cookies",
            SecretKind::AccountId => "account_id",
        }
    }
}

/// No content, only the kind of failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SecretError {
    /// Larger than one Credential Manager entry.
    TooLarge,
    /// Credential Manager, DPAPI or the secrets folder failed.
    Unavailable,
}

/// Store for small secrets; the Credential Manager in the app, `MemoryVault` in tests.
pub trait Vault: Send + Sync {
    fn get(&self, target: &str) -> Result<Option<Secret>, SecretError>;
    fn set(&self, target: &str, value: &Secret) -> Result<(), SecretError>;
    /// Deleting a missing entry is no error.
    fn delete(&self, target: &str) -> Result<(), SecretError>;
}

pub struct SecretStore {
    small: Box<dyn Vault>,
    dir: PathBuf,
    file_write: std::sync::Mutex<()>,
}

impl SecretStore {
    const SGDB_KEY_TARGET: &str = "ichi/steamgriddb/key";

    pub fn steamgriddb_key(&self) -> Result<Option<Secret>, SecretError> {
        self.small.get(Self::SGDB_KEY_TARGET)
    }

    pub fn set_steamgriddb_key(&self, value: &Secret) -> Result<(), SecretError> {
        if value.expose().len() > CREDENTIAL_MAX_BYTES {
            return Err(SecretError::TooLarge);
        }
        self.small.set(Self::SGDB_KEY_TARGET, value)
    }

    pub fn clear_steamgriddb_key(&self) -> Result<(), SecretError> {
        self.small.delete(Self::SGDB_KEY_TARGET)
    }
    /// Credential Manager plus DPAPI files in `secrets_dir` (`app_data_dir\secrets`).
    pub fn system(secrets_dir: PathBuf) -> Self {
        Self::with_vault(Box::new(CredentialVault), secrets_dir)
    }

    pub fn with_vault(small: Box<dyn Vault>, secrets_dir: PathBuf) -> Self {
        SecretStore {
            small,
            dir: secrets_dir,
            file_write: std::sync::Mutex::new(()),
        }
    }

    pub fn target(platform: Platform, kind: SecretKind) -> String {
        format!("ichi/{}/{}", platform.as_str(), kind.as_str())
    }

    fn blob_path(&self, platform: Platform) -> PathBuf {
        self.dir.join(format!("{}.bin", platform.as_str()))
    }

    pub fn get(&self, platform: Platform, kind: SecretKind) -> Result<Option<Secret>, SecretError> {
        if kind == SecretKind::Cookies {
            return read_blob(&self.blob_path(platform), platform);
        }
        self.small.get(&Self::target(platform, kind))
    }

    pub fn set(
        &self,
        platform: Platform,
        kind: SecretKind,
        value: &Secret,
    ) -> Result<(), SecretError> {
        if kind == SecretKind::Cookies {
            let _guard = self
                .file_write
                .lock()
                .map_err(|_| SecretError::Unavailable)?;
            return write_blob(&self.dir, &self.blob_path(platform), platform, value);
        }
        if value.expose().len() > CREDENTIAL_MAX_BYTES {
            return Err(SecretError::TooLarge);
        }
        self.small.set(&Self::target(platform, kind), value)
    }

    pub(crate) fn restore(
        &self,
        platform: Platform,
        kind: SecretKind,
        secret: Option<&Secret>,
    ) -> Result<(), SecretError> {
        if let Some(secret) = secret {
            return self.set(platform, kind, secret);
        }
        if kind != SecretKind::Cookies {
            return self.small.delete(&Self::target(platform, kind));
        }
        let _guard = self
            .file_write
            .lock()
            .map_err(|_| SecretError::Unavailable)?;
        remove_if_exists(&self.blob_path(platform))
    }

    /// "Konto trennen" (ADR-0015): every kind of this platform, including the DPAPI file. Tries everything
    /// before reporting the first failure, so one broken entry never keeps the others.
    pub fn delete_all(&self, platform: Platform) -> Result<(), SecretError> {
        let mut result = Ok(());
        for kind in SecretKind::SMALL {
            if let Err(e) = self.small.delete(&Self::target(platform, kind)) {
                result = result.and(Err(e));
            }
        }
        let _guard = self
            .file_write
            .lock()
            .map_err(|_| SecretError::Unavailable)?;
        let blob = self.blob_path(platform);
        for path in [&blob, &blob.with_extension("bin.tmp")] {
            if let Err(e) = remove_if_exists(path) {
                result = Err(e);
            }
        }
        result
    }
}

fn remove_if_exists(path: &Path) -> Result<(), SecretError> {
    match std::fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(SecretError::Unavailable),
    }
}

/// Entropy binds a blob to its platform: a file copied to another platform's name does not decrypt.
fn entropy(platform: Platform) -> Vec<u8> {
    format!("ichi/secrets/{}", platform.as_str()).into_bytes()
}

fn read_blob(path: &Path, platform: Platform) -> Result<Option<Secret>, SecretError> {
    let sealed = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(SecretError::Unavailable),
    };
    dpapi::unprotect(&sealed, &entropy(platform)).map(Some)
}

/// Write to a temporary name, then rename, so a crash never leaves half a blob.
fn write_blob(
    dir: &Path,
    path: &Path,
    platform: Platform,
    value: &Secret,
) -> Result<(), SecretError> {
    let sealed = dpapi::protect(value.expose(), &entropy(platform))?;
    std::fs::create_dir_all(dir).map_err(|_| SecretError::Unavailable)?;
    let tmp = path.with_extension("bin.tmp");
    std::fs::write(&tmp, sealed)
        .and_then(|()| std::fs::rename(&tmp, path))
        .map_err(|_| {
            let _ = std::fs::remove_file(&tmp);
            SecretError::Unavailable
        })
}

/// Windows Credential Manager via `keyring` (generic credential, target `ichi/<platform>/<kind>`).
struct CredentialVault;

#[cfg(windows)]
impl CredentialVault {
    fn entry(target: &str) -> Result<keyring::Entry, SecretError> {
        keyring::Entry::new_with_target(target, "ichi", target)
            .map_err(|_| SecretError::Unavailable)
    }
}

#[cfg(windows)]
impl Vault for CredentialVault {
    fn get(&self, target: &str) -> Result<Option<Secret>, SecretError> {
        match Self::entry(target)?.get_secret() {
            Ok(bytes) => Ok(Some(Secret::new(bytes))),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(SecretError::Unavailable),
        }
    }

    fn set(&self, target: &str, value: &Secret) -> Result<(), SecretError> {
        Self::entry(target)?
            .set_secret(value.expose())
            .map_err(|e| match e {
                keyring::Error::TooLong(..) => SecretError::TooLarge,
                _ => SecretError::Unavailable,
            })
    }

    fn delete(&self, target: &str) -> Result<(), SecretError> {
        match Self::entry(target)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(SecretError::Unavailable),
        }
    }
}

#[cfg(not(windows))]
impl Vault for CredentialVault {
    fn get(&self, _: &str) -> Result<Option<Secret>, SecretError> {
        Err(SecretError::Unavailable)
    }
    fn set(&self, _: &str, _: &Secret) -> Result<(), SecretError> {
        Err(SecretError::Unavailable)
    }
    fn delete(&self, _: &str) -> Result<(), SecretError> {
        Err(SecretError::Unavailable)
    }
}

#[cfg(windows)]
mod dpapi {
    use super::{Secret, SecretError};
    use windows_sys::Win32::Foundation::LocalFree;
    use windows_sys::Win32::Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    };
    use zeroize::Zeroize;

    fn blob(data: &[u8]) -> Result<CRYPT_INTEGER_BLOB, SecretError> {
        Ok(CRYPT_INTEGER_BLOB {
            cbData: data.len().try_into().map_err(|_| SecretError::TooLarge)?,
            pbData: data.as_ptr() as *mut u8,
        })
    }

    /// Copies the DPAPI output and frees it; `zero` wipes it first (plaintext).
    unsafe fn take(out: CRYPT_INTEGER_BLOB, zero: bool) -> Vec<u8> {
        if out.pbData.is_null() {
            return Vec::new();
        }
        let v = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        if zero {
            std::slice::from_raw_parts_mut(out.pbData, out.cbData as usize).zeroize();
        }
        LocalFree(out.pbData.cast());
        v
    }

    pub fn protect(plain: &[u8], entropy: &[u8]) -> Result<Vec<u8>, SecretError> {
        let (input, extra) = (blob(plain)?, blob(entropy)?);
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: the input blobs point to live slices for the duration of the call; `out` is freed in `take`.
        let ok = unsafe {
            CryptProtectData(
                &input,
                std::ptr::null(),
                &extra,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(SecretError::Unavailable);
        }
        Ok(unsafe { take(out, false) })
    }

    pub fn unprotect(sealed: &[u8], entropy: &[u8]) -> Result<Secret, SecretError> {
        let (input, extra) = (blob(sealed)?, blob(entropy)?);
        let mut out = CRYPT_INTEGER_BLOB {
            cbData: 0,
            pbData: std::ptr::null_mut(),
        };
        // SAFETY: as in `protect`; the plaintext output is wiped before it is freed.
        let ok = unsafe {
            CryptUnprotectData(
                &input,
                std::ptr::null_mut(),
                &extra,
                std::ptr::null(),
                std::ptr::null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if ok == 0 {
            return Err(SecretError::Unavailable);
        }
        Ok(Secret::new(unsafe { take(out, true) }))
    }
}

#[cfg(not(windows))]
mod dpapi {
    use super::{Secret, SecretError};
    pub fn protect(_: &[u8], _: &[u8]) -> Result<Vec<u8>, SecretError> {
        Err(SecretError::Unavailable)
    }
    pub fn unprotect(_: &[u8], _: &[u8]) -> Result<Secret, SecretError> {
        Err(SecretError::Unavailable)
    }
}
