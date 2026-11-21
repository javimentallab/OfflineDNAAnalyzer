//! The saved analysis, encrypted with a password chosen by the person: they are health data.
//!
//! The key comes from the password with Argon2id (random salt, kept in the file) and the
//! results are sealed with XChaCha20-Poly1305, which also detects any change to the file.
//! The password is never written anywhere; the key lives only in memory while the program is
//! open, and is wiped when it closes or the saved analysis is turned off. Without the password
//! nothing can be recovered: the file has to be analysed again.
//!
//! On disk, next to the settings:
//! - `saved-analysis.enc`: encrypted (this module's format, below).
//! - `saved-analysis.json`: in plain text, only when the person chose to keep it without a
//!   password, or saved before this existed (they are offered to encrypt it).
//!
//! Format of the encrypted file: `MAGIC` (8 bytes) · Argon2id memory in KiB, passes and lanes
//! (3 × u32, little endian) · salt (16) · nonce (24) · ciphertext with its 16-byte tag. The
//! whole header is authenticated along with the results.

use crate::{AppState, UiError, R};
use argon2::{Algorithm, Argon2, Params, Version};
use chacha20poly1305::aead::{Aead, KeyInit, Payload};
use chacha20poly1305::{XChaCha20Poly1305, XNonce};
use serde::Serialize;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use subtle::ConstantTimeEq;
use tauri::State;
use zeroize::Zeroizing;

const MAGIC: &[u8; 8] = b"ODNAVLT1";
const SALT_LEN: usize = 16;
const NONCE_LEN: usize = 24;
const HEADER_LEN: usize = MAGIC.len() + 12 + SALT_LEN + NONCE_LEN;
const TAG_LEN: usize = 16;
/// Shorter passwords are refused.
pub const MIN_PASSWORD_CHARS: usize = 8;

/// Cost of turning a password into the key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KdfParams {
    /// Memory, in KiB.
    pub m_cost: u32,
    /// Passes over that memory.
    pub t_cost: u32,
    /// Lanes.
    pub p_cost: u32,
}

impl KdfParams {
    /// RFC 9106, second recommended option (64 MiB, 3 passes, 4 lanes): well under a second
    /// on a desktop computer, and costly for whoever tries passwords one after another.
    pub const DEFAULT: KdfParams = KdfParams { m_cost: 64 * 1024, t_cost: 3, p_cost: 4 };

    /// Limits for what a file may ask for, so a damaged or altered header cannot make the
    /// program reserve gigabytes or spin for minutes.
    fn sane(&self) -> bool {
        (1..=16).contains(&self.p_cost) && (1..=16).contains(&self.t_cost) && (8 * self.p_cost..=1024 * 1024).contains(&self.m_cost)
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum VaultError {
    /// Wrong password, or the file was changed or damaged: the two cannot be told apart.
    WrongPassword,
    /// Not a file of ours, or a header that makes no sense.
    Damaged,
    /// The password is too short.
    ShortPassword,
    /// The key could not be computed (e.g. out of memory).
    Kdf,
}

impl VaultError {
    fn ui(&self) -> UiError {
        match self {
            VaultError::WrongPassword => UiError::new("wrong_password", ""),
            VaultError::Damaged => UiError::new("vault_damaged", ""),
            VaultError::ShortPassword => UiError::new("password_short", ""),
            VaultError::Kdf => UiError::new("vault_kdf", ""),
        }
    }
}

/// The key, its salt and the cost it was made with. The key is wiped when this is dropped.
pub struct VaultKey {
    key: Zeroizing<[u8; 32]>,
    salt: [u8; SALT_LEN],
    params: KdfParams,
}

impl VaultKey {
    fn derive(password: &str, salt: [u8; SALT_LEN], params: KdfParams) -> Result<VaultKey, VaultError> {
        if !params.sane() {
            return Err(VaultError::Damaged);
        }
        let p = Params::new(params.m_cost, params.t_cost, params.p_cost, Some(32)).map_err(|_| VaultError::Damaged)?;
        let mut key = Zeroizing::new([0u8; 32]);
        Argon2::new(Algorithm::Argon2id, Version::V0x13, p)
            .hash_password_into(password.as_bytes(), &salt, &mut key[..])
            .map_err(|_| VaultError::Kdf)?;
        Ok(VaultKey { key, salt, params })
    }

    /// A new key for a new password, with a new random salt.
    pub fn create(password: &str, params: KdfParams) -> Result<VaultKey, VaultError> {
        if password.chars().count() < MIN_PASSWORD_CHARS {
            return Err(VaultError::ShortPassword);
        }
        let mut salt = [0u8; SALT_LEN];
        getrandom::fill(&mut salt).map_err(|_| VaultError::Kdf)?;
        VaultKey::derive(password, salt, params)
    }

    /// Whether this password is the one the key was made from.
    pub fn matches(&self, password: &str) -> bool {
        VaultKey::derive(password, self.salt, self.params).is_ok_and(|k| bool::from(k.key.as_slice().ct_eq(self.key.as_slice())))
    }

    fn header(&self, nonce: &[u8; NONCE_LEN]) -> Vec<u8> {
        let mut h = Vec::with_capacity(HEADER_LEN);
        h.extend_from_slice(MAGIC);
        for v in [self.params.m_cost, self.params.t_cost, self.params.p_cost] {
            h.extend_from_slice(&v.to_le_bytes());
        }
        h.extend_from_slice(&self.salt);
        h.extend_from_slice(nonce);
        h
    }

    /// The whole encrypted file for these bytes, with a new random nonce each time.
    pub fn seal(&self, plain: &[u8]) -> Result<Vec<u8>, VaultError> {
        let mut nonce = [0u8; NONCE_LEN];
        getrandom::fill(&mut nonce).map_err(|_| VaultError::Kdf)?;
        let mut out = self.header(&nonce);
        let cipher = XChaCha20Poly1305::new_from_slice(&self.key[..]).map_err(|_| VaultError::Kdf)?;
        let sealed = cipher
            .encrypt(&XNonce::from(nonce), Payload { msg: plain, aad: &out })
            .map_err(|_| VaultError::Kdf)?;
        out.extend_from_slice(&sealed);
        Ok(out)
    }

    /// The bytes inside a file sealed with this same key.
    pub fn open(&self, file: &[u8]) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        let h = Header::parse(file)?;
        if h.salt != self.salt || h.params != self.params {
            return Err(VaultError::WrongPassword);
        }
        self.decrypt(file, &h)
    }

    fn decrypt(&self, file: &[u8], h: &Header) -> Result<Zeroizing<Vec<u8>>, VaultError> {
        let cipher = XChaCha20Poly1305::new_from_slice(&self.key[..]).map_err(|_| VaultError::Kdf)?;
        cipher
            .decrypt(&XNonce::from(h.nonce), Payload { msg: &file[HEADER_LEN..], aad: &file[..HEADER_LEN] })
            .map(Zeroizing::new)
            .map_err(|_| VaultError::WrongPassword)
    }
}

struct Header {
    params: KdfParams,
    salt: [u8; SALT_LEN],
    nonce: [u8; NONCE_LEN],
}

impl Header {
    fn parse(file: &[u8]) -> Result<Header, VaultError> {
        if file.len() < HEADER_LEN + TAG_LEN || &file[..MAGIC.len()] != MAGIC {
            return Err(VaultError::Damaged);
        }
        let u = |i: usize| u32::from_le_bytes(file[MAGIC.len() + 4 * i..MAGIC.len() + 4 * i + 4].try_into().unwrap());
        let params = KdfParams { m_cost: u(0), t_cost: u(1), p_cost: u(2) };
        if !params.sane() {
            return Err(VaultError::Damaged);
        }
        let s = MAGIC.len() + 12;
        Ok(Header {
            params,
            salt: file[s..s + SALT_LEN].try_into().unwrap(),
            nonce: file[s + SALT_LEN..HEADER_LEN].try_into().unwrap(),
        })
    }
}

/// Open an encrypted file with its password: the key (to keep saving) and what was inside.
pub fn unlock(password: &str, file: &[u8]) -> Result<(VaultKey, Zeroizing<Vec<u8>>), VaultError> {
    let h = Header::parse(file)?;
    let key = VaultKey::derive(password, h.salt, h.params)?;
    let plain = key.decrypt(file, &h)?;
    Ok((key, plain))
}

/// Write the whole file or nothing: a temporary file next to it, flushed to disk, then renamed
/// over the old one. A crash or a full disk leaves the previous version intact.
pub fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut name = path.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp");
    let tmp = path.with_file_name(name);
    let result = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
        drop(f);
        std::fs::rename(&tmp, path)
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Encrypt a saved analysis kept in plain text: the encrypted file is written first, and the
/// plain one is deleted only once it is there.
pub fn encrypt_plain_file(plain: &Path, enc: &Path, key: &VaultKey) -> Result<(), UiError> {
    let bytes = Zeroizing::new(std::fs::read(plain).map_err(|e| UiError::new("disk", e))?);
    let sealed = key.seal(&bytes).map_err(|e| e.ui())?;
    write_atomic(enc, &sealed).map_err(|e| UiError::new("disk", e))?;
    std::fs::remove_file(plain).map_err(|e| UiError::new("disk", e))
}

/// Seal again what an encrypted file holds, with another key (a new password).
pub fn reseal_file(enc: &Path, old: &VaultKey, new: &VaultKey) -> Result<(), UiError> {
    let file = std::fs::read(enc).map_err(|e| UiError::new("disk", e))?;
    let plain = old.open(&file).map_err(|e| e.ui())?;
    let sealed = new.seal(&plain).map_err(|e| e.ui())?;
    write_atomic(enc, &sealed).map_err(|e| UiError::new("disk", e))
}

/// The key of the open session, if the person gave the password.
#[derive(Default)]
pub struct Vault {
    key: Mutex<Option<VaultKey>>,
}

impl Vault {
    /// Forget the key (it is wiped as it is dropped).
    pub fn lock(&self) {
        self.key.lock().unwrap().take();
    }
}

impl AppState {
    pub(crate) fn encrypted_path(&self) -> PathBuf {
        self.settings_path.with_file_name("saved-analysis.enc")
    }
}

/// Save the open file and its results, only when the person chose to keep them: encrypted
/// when there is a key; in plain text only if they chose so. An analysis kept in plain text
/// before encryption existed is left as it was, not updated, until they decide (encrypt it
/// or keep it unencrypted): nothing new is written in plain text without their say.
pub(crate) fn save(st: &AppState, vault: &Vault, data: &serde_json::Value) -> R<()> {
    let (keep, plain_chosen) = {
        let s = st.settings.lock().unwrap();
        (s.keep_analysis, s.keep_unencrypted)
    };
    if !keep {
        return Ok(());
    }
    let json = Zeroizing::new(serde_json::to_vec(data).map_err(|e| UiError::new("disk", e))?);
    if let Some(key) = vault.key.lock().unwrap().as_ref() {
        let sealed = key.seal(&json).map_err(|e| e.ui())?;
        write_atomic(&st.encrypted_path(), &sealed).map_err(|e| UiError::new("disk", e))?;
        let _ = std::fs::remove_file(st.saved_path());
        return Ok(());
    }
    if !st.encrypted_path().exists() && plain_chosen {
        return write_atomic(&st.saved_path(), &json).map_err(|e| UiError::new("disk", e));
    }
    if !st.encrypted_path().exists() && st.saved_path().exists() {
        // «Not now» to encrypting an older plain-text save: keep it untouched, write nothing.
        return Ok(());
    }
    Err(UiError::new("vault_locked", ""))
}

pub(crate) fn load(st: &AppState, vault: &Vault) -> Option<serde_json::Value> {
    if !st.settings.lock().unwrap().keep_analysis {
        return None;
    }
    if let Ok(file) = std::fs::read(st.encrypted_path()) {
        let plain = vault.key.lock().unwrap().as_ref()?.open(&file).ok()?;
        return serde_json::from_slice(&plain).ok();
    }
    let bytes = std::fs::read(st.saved_path()).ok()?;
    serde_json::from_slice(&bytes).ok()
}

#[derive(Serialize)]
pub struct VaultStatus {
    /// The analysis is kept on this computer.
    keep: bool,
    /// What there is on disk: "none", "plain" or "encrypted".
    file: &'static str,
    /// The password was given in this session (the key is in memory).
    unlocked: bool,
    /// The person chose to keep it without a password.
    plain_chosen: bool,
    min_password: usize,
}

#[tauri::command]
pub fn vault_status(st: State<AppState>, vault: State<Vault>) -> VaultStatus {
    let s = st.settings.lock().unwrap().clone();
    let file = if st.encrypted_path().exists() {
        "encrypted"
    } else if st.saved_path().exists() {
        "plain"
    } else {
        "none"
    };
    VaultStatus {
        keep: s.keep_analysis,
        file,
        unlocked: vault.key.lock().unwrap().is_some(),
        plain_chosen: s.keep_unencrypted,
        min_password: MIN_PASSWORD_CHARS,
    }
}

/// Give the password of the saved analysis.
#[tauri::command]
pub async fn vault_unlock(st: State<'_, AppState>, vault: State<'_, Vault>, password: String) -> R<()> {
    let password = Zeroizing::new(password);
    let file = std::fs::read(st.encrypted_path()).map_err(|e| UiError::new("disk", e))?;
    let (key, _) = tauri::async_runtime::spawn_blocking(move || unlock(&password, &file))
        .await
        .map_err(|e| UiError::new("vault_kdf", e))?
        .map_err(|e| e.ui())?;
    *vault.key.lock().unwrap() = Some(key);
    Ok(())
}

/// Start keeping the analysis: with a password (encrypting what was already kept in plain
/// text) or, if the person chose it explicitly, without one.
#[tauri::command]
pub async fn vault_enable(st: State<'_, AppState>, vault: State<'_, Vault>, password: Option<String>) -> R<()> {
    // Already kept with a password: that is changed with `vault_change_password`.
    if vault.key.lock().unwrap().is_some() {
        return Err(UiError::new("vault_unlocked", ""));
    }
    // Encrypted and not opened: it must be unlocked or forgotten first.
    if st.encrypted_path().exists() {
        return Err(UiError::new("vault_locked", ""));
    }
    match password {
        Some(p) => {
            let p = Zeroizing::new(p);
            let key = tauri::async_runtime::spawn_blocking(move || VaultKey::create(&p, KdfParams::DEFAULT))
                .await
                .map_err(|e| UiError::new("vault_kdf", e))?
                .map_err(|e| e.ui())?;
            if st.saved_path().exists() {
                encrypt_plain_file(&st.saved_path(), &st.encrypted_path(), &key)?;
            }
            *vault.key.lock().unwrap() = Some(key);
            let mut s = st.settings.lock().unwrap();
            s.keep_analysis = true;
            s.keep_unencrypted = false;
        }
        None => {
            let mut s = st.settings.lock().unwrap();
            s.keep_analysis = true;
            s.keep_unencrypted = true;
        }
    }
    st.save_settings()
}

/// Change the password: the current one is asked again, and what is saved is sealed again
/// with the new one.
#[tauri::command]
pub async fn vault_change_password(st: State<'_, AppState>, vault: State<'_, Vault>, current: String, new: String) -> R<()> {
    let current = Zeroizing::new(current);
    let new = Zeroizing::new(new);
    let old = vault.key.lock().unwrap().take().ok_or_else(|| UiError::new("vault_locked", ""))?;
    let checked = tauri::async_runtime::spawn_blocking(move || {
        if !old.matches(&current) {
            return (old, Err(VaultError::WrongPassword));
        }
        let key = VaultKey::create(&new, KdfParams::DEFAULT);
        (old, key)
    })
    .await
    .map_err(|e| UiError::new("vault_kdf", e))?;
    let (old, key) = checked;
    let key = match key {
        Ok(k) => k,
        Err(e) => {
            *vault.key.lock().unwrap() = Some(old);
            return Err(e.ui());
        }
    };
    let enc = st.encrypted_path();
    if enc.exists()
        && let Err(e) = reseal_file(&enc, &old, &key)
    {
        *vault.key.lock().unwrap() = Some(old);
        return Err(e);
    }
    *vault.key.lock().unwrap() = Some(key);
    Ok(())
}

/// Delete the saved analysis (encrypted or not) and stop keeping it; the key is wiped.
#[tauri::command]
pub fn vault_forget(st: State<AppState>, vault: State<Vault>) -> R<()> {
    vault.lock();
    st.forget_saved();
    {
        let mut s = st.settings.lock().unwrap();
        s.keep_analysis = false;
        s.keep_unencrypted = false;
    }
    st.save_settings()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Cheap enough for tests; the real cost is checked once in `default_cost_round_trip`.
    const FAST: KdfParams = KdfParams { m_cost: 64, t_cost: 1, p_cost: 1 };
    const DATA: &[u8] = br#"{"version":1,"health":{"genes":["MUTYH","HFE"]}}"#;

    #[test]
    fn round_trip() {
        let key = VaultKey::create("correct horse battery", FAST).unwrap();
        let file = key.seal(DATA).unwrap();
        assert!(!file.windows(5).any(|w| w == b"MUTYH"), "the results are not in clear");
        assert_eq!(key.open(&file).unwrap().as_slice(), DATA);
        let (again, plain) = unlock("correct horse battery", &file).unwrap();
        assert_eq!(plain.as_slice(), DATA);
        // The key found again keeps saving files the first one opens.
        assert_eq!(key.open(&again.seal(b"later").unwrap()).unwrap().as_slice(), b"later");
    }

    #[test]
    fn default_cost_round_trip() {
        let key = VaultKey::create("correct horse battery", KdfParams::DEFAULT).unwrap();
        let file = key.seal(DATA).unwrap();
        assert_eq!(unlock("correct horse battery", &file).unwrap().1.as_slice(), DATA);
    }

    #[test]
    fn each_save_has_its_own_nonce() {
        let key = VaultKey::create("correct horse battery", FAST).unwrap();
        assert_ne!(key.seal(DATA).unwrap(), key.seal(DATA).unwrap());
    }

    #[test]
    fn wrong_password() {
        let key = VaultKey::create("correct horse battery", FAST).unwrap();
        let file = key.seal(DATA).unwrap();
        assert_eq!(unlock("correct horse batterY", &file).err(), Some(VaultError::WrongPassword));
        assert!(key.matches("correct horse battery"));
        assert!(!key.matches("another password"));
    }

    #[test]
    fn short_password_refused() {
        assert_eq!(VaultKey::create("1234567", FAST).err(), Some(VaultError::ShortPassword));
        // Characters, not bytes.
        assert_eq!(VaultKey::create("ñññññññ", FAST).err(), Some(VaultError::ShortPassword));
    }

    #[test]
    fn tampered_file() {
        let key = VaultKey::create("correct horse battery", FAST).unwrap();
        let file = key.seal(DATA).unwrap();
        // Any byte changed after the magic: header (cost, salt, nonce), ciphertext or tag.
        for i in MAGIC.len()..file.len() {
            let mut bad = file.clone();
            bad[i] ^= 0x01;
            let r = unlock("correct horse battery", &bad);
            assert!(matches!(r, Err(VaultError::WrongPassword | VaultError::Damaged)), "byte {i}");
            assert!(key.open(&bad).is_err(), "byte {i}");
        }
        // Cut short, or not ours.
        assert_eq!(unlock("correct horse battery", &file[..HEADER_LEN + 3]).err(), Some(VaultError::Damaged));
        assert_eq!(unlock("correct horse battery", b"{\"version\":1}").err(), Some(VaultError::Damaged));
        // A header asking for absurd memory is refused before trying.
        let mut huge = file.clone();
        huge[MAGIC.len()..MAGIC.len() + 4].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(unlock("correct horse battery", &huge).err(), Some(VaultError::Damaged));
    }

    #[test]
    fn migration_from_plain() {
        let dir = tempfile::tempdir().unwrap();
        let plain = dir.path().join("saved-analysis.json");
        let enc = dir.path().join("saved-analysis.enc");
        std::fs::write(&plain, DATA).unwrap();
        let key = VaultKey::create("correct horse battery", FAST).unwrap();
        encrypt_plain_file(&plain, &enc, &key).unwrap();
        assert!(!plain.exists());
        let file = std::fs::read(&enc).unwrap();
        assert_eq!(unlock("correct horse battery", &file).unwrap().1.as_slice(), DATA);
        // Nothing is lost when the plain file cannot be read: no encrypted file either.
        let enc2 = dir.path().join("other.enc");
        assert!(encrypt_plain_file(&plain, &enc2, &key).is_err());
        assert!(!enc2.exists());
    }

    #[test]
    fn change_password() {
        let dir = tempfile::tempdir().unwrap();
        let enc = dir.path().join("saved-analysis.enc");
        let old = VaultKey::create("correct horse battery", FAST).unwrap();
        write_atomic(&enc, &old.seal(DATA).unwrap()).unwrap();
        let new = VaultKey::create("staple tortoise", FAST).unwrap();
        reseal_file(&enc, &old, &new).unwrap();
        let file = std::fs::read(&enc).unwrap();
        assert_eq!(unlock("correct horse battery", &file).err(), Some(VaultError::WrongPassword));
        assert_eq!(unlock("staple tortoise", &file).unwrap().1.as_slice(), DATA);
        // A key that does not open the file leaves it as it was.
        let other = VaultKey::create("yet another one", FAST).unwrap();
        assert!(reseal_file(&enc, &other, &old).is_err());
        assert_eq!(std::fs::read(&enc).unwrap(), file);
    }

    #[test]
    fn atomic_write_replaces_and_cleans() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("saved-analysis.enc");
        write_atomic(&path, b"first").unwrap();
        write_atomic(&path, b"second").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        let names: Vec<_> = std::fs::read_dir(path.parent().unwrap()).unwrap().map(|e| e.unwrap().file_name()).collect();
        assert_eq!(names, vec![std::ffi::OsString::from("saved-analysis.enc")]);
        // Writing where it cannot (a folder in the way) leaves no temporary file behind.
        let blocked = dir.path().join("blocked");
        std::fs::create_dir_all(blocked.join("x")).unwrap();
        assert!(write_atomic(&blocked, b"data").is_err());
        assert!(!dir.path().join("blocked.tmp").exists());
    }
}
