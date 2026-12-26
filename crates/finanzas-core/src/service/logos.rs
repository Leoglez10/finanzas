//! The user's own image for a merchant or subscription, for the ones the app has no icon for.
//! Kept by name, so the same image shows in movements, payments and subscriptions.

use super::{account_style::{base64, checked_image, MAX_IMAGE}, Result, ServiceError};
use crate::store::Store;
use std::{collections::HashMap, io::Read, process::{Command, Stdio}};

/// `data:` URLs by name, lowercase and without accents.
pub fn logos(store: &Store) -> Result<HashMap<String, String>> {
    Ok(store.logo_rows()?.into_iter().map(|(name, mime, bytes)| (name, format!("data:{mime};base64,{}", base64(&bytes)))).collect())
}

/// Sets the image shown wherever `name` appears (PNG, JPEG, WebP or SVG, up to 512 KB), or removes it with `None`.
pub fn set_logo(store: &Store, name: &str, image: Option<&[u8]>) -> Result<()> {
    if name.trim().is_empty() { return Err(ServiceError::Invalid("Escribe un nombre")); }
    Ok(store.put_logo(name, image.map(checked_image).transpose()?)?)
}

/// Downloads an image the user or their agent asked for. HTTPS only, also after redirects.
// ponytail: the system's curl (macOS, Windows 10+ and nearly every Linux) instead of an HTTP and TLS dependency.
pub fn download_image(url: &str) -> Result<Vec<u8>> {
    let failed = ServiceError::Invalid("No se pudo descargar la imagen");
    if !url.starts_with("https://") || url.chars().any(|c| c.is_whitespace() || c.is_control()) { return Err(ServiceError::Invalid("Usa un enlace que empiece con https://")); }
    let mut curl = Command::new("curl");
    // -q first: the user's .curlrc does not apply.
    curl.args(["-q", "--silent", "--fail", "--location", "--globoff", "--proto", "=https", "--proto-redir", "=https", "--max-redirs", "5", "--max-time", "20", "--url", url])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(windows)]
    { use std::os::windows::process::CommandExt; curl.creation_flags(0x0800_0000); } // no console window
    let Ok(mut child) = curl.spawn() else { return Err(failed) };
    let mut bytes = Vec::new();
    // One byte over the limit is enough to know it is too big.
    let read = child.stdout.take().expect("piped above").take(MAX_IMAGE as u64 + 1).read_to_end(&mut bytes);
    if bytes.len() > MAX_IMAGE { let _ = child.kill(); let _ = child.wait(); return Err(ServiceError::Invalid("La imagen pesa más de 512 KB")); }
    if read.is_err() || !child.wait().is_ok_and(|s| s.success()) { return Err(failed); }
    checked_image(&bytes)?;
    Ok(bytes)
}
