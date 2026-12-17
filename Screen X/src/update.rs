//! Update checks for SCREEN X. External update checks are disabled; manual checks report that
//! SCREEN X is up to date.

use std::path::Path;
#[cfg(windows)]
use std::path::PathBuf;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Release {
    pub version: String,
    /// The release's installer, if it has one with a SHA-256.
    #[cfg_attr(not(windows), allow(dead_code))]
    pub installer: Option<Installer>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(windows), allow(dead_code))] // the Flatpak has no network access
pub struct Installer {
    pub url: String,
    /// Lowercase hexadecimal.
    pub sha256: String,
}

/// External update checks are disabled; always reports that no newer release is available.
pub fn newer_release() -> Result<Option<Release>, String> {
    Ok(None)
}

/// Download page URL (empty while external update checks are disabled).
pub fn download_page() -> &'static str {
    ""
}

/// Whether this copy runs from where the installer puts it, so an installer can update it.
pub fn installed() -> bool {
    match (std::env::current_exe(), std::env::var_os("LOCALAPPDATA")) {
        (Ok(exe), Some(local)) => is_installed(&exe, Path::new(&local)),
        _ => false,
    }
}

/// Whether `exe` is where the installer puts it: `%LOCALAPPDATA%\Programs\screen-x`.
fn is_installed(exe: &Path, local_app_data: &Path) -> bool {
    let folder = local_app_data.join("Programs").join("screen-x");
    exe.parent().is_some_and(|dir| dir.as_os_str().eq_ignore_ascii_case(folder.as_os_str()))
}

/// Where a downloaded installer waits to be run. Removed at the next start.
#[cfg(windows)]
pub fn installer_path() -> PathBuf {
    std::env::temp_dir().join("screen-x-update.msi")
}

/// Downloads `installer` to [`installer_path`] and checks it against its SHA-256.
#[cfg(windows)]
pub fn download(installer: &Installer) -> Result<PathBuf, String> {
    use crate::platform::sys;
    let bytes = sys::http_get_bytes(&installer.url)?;
    if hex(&sys::sha256(&bytes)?) != installer.sha256 {
        return Err(crate::i18n::tr!("el archivo no coincide con su SHA-256", "the file does not match its SHA-256").to_owned());
    }
    let path = installer_path();
    std::fs::write(&path, bytes).map_err(|e| e.to_string())?;
    Ok(path)
}

/// The installer to run once the window has closed, set by [`install_on_exit`].
#[cfg(windows)]
static PENDING: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

#[cfg(windows)]
pub fn install_on_exit(msi: PathBuf) {
    *PENDING.lock().unwrap() = Some(msi);
}

/// Runs the installer set by [`install_on_exit`], if any, and SCREEN X again after it. Called
/// last thing before exiting, so that nothing of this copy is in use any more.
#[cfg(windows)]
pub fn run_pending_install() {
    if let Some(msi) = PENDING.lock().unwrap().take()
        && let Ok(exe) = std::env::current_exe()
    {
        let _ = crate::platform::sys::install_and_restart(&msi, &exe);
    }
}

#[cfg(windows)]
fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn external_update_checks_are_disabled() {
        assert_eq!(newer_release(), Ok(None));
        assert_eq!(download_page(), "");
    }

    #[test]
    fn installed_copies_are_told_apart_from_portable_ones() {
        // Built with join so the separators are right on every platform the tests run on.
        let local = Path::new("Users").join("Ana").join("AppData").join("Local");
        let under = |parts: &[&str]| parts.iter().fold(local.clone(), |path, part| path.join(part));
        assert!(is_installed(&under(&["Programs", "screen-x", "screen-x.exe"]), &local));
        assert!(is_installed(&under(&["programs", "SCREEN-X", "screen-x.exe"]), &local), "Windows paths ignore case");
        assert!(!is_installed(&under(&["Programs", "screen-x", "sub", "screen-x.exe"]), &local));
        assert!(!is_installed(&Path::new("Users").join("Ana").join("Downloads").join("screen-x.exe"), &local));
    }
}
