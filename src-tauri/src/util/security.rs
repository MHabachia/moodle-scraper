//! Ausführbare Endungen und Maskierung von Geheimnissen.

use regex::Regex;
use std::sync::LazyLock;
use tauri::Url;

/// Endungen, die ausführbaren Code oder Makros enthalten können.
const EXECUTABLE_EXTS: &[&str] = &[
    "exe", "msi", "bat", "cmd", "com", "scr", "ps1", "vbs", "vbe", "wsf", "lnk", "reg", "dll", "sh", "command", "app",
    "dmg", "pkg", "jar", "apk", "deb", "rpm", "run", "bin", "appimage", "docm", "xlsm", "pptm", "dotm", "xlam", "ppam",
];

pub fn is_executable_ext(ext: &str) -> bool {
    EXECUTABLE_EXTS.contains(&ext.trim_start_matches('.').to_lowercase().as_str())
}

// `access_token` steht eigens in der Liste: Vor `_token` greift `\b` nicht.
static RE_SECRET_QUERY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)\b(access_token|token|wstoken|sesskey|key|auth|password)=[^&\s)\x22']+").unwrap()
});

// Dieselben Namen URL-kodiert (`sesskey%3D…`), etwa in einem `next=`-Parameter. Davor steht dann
// meist `%3F` oder `%26`, und weil `F`/`6` Wortzeichen sind, greift `\b` dort nicht. Der Wert endet
// am nächsten `%`, weil das folgende `&` als `%26` kodiert ist.
static RE_SECRET_QUERY_ENCODED: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)((?:\b|%3F|%26)(?:access_token|token|wstoken|sesskey|key|auth|password))%3D[^%&\s)\x22']+")
        .unwrap()
});

// Moodles Session-Cookies: `MoodleSession` mit optionalem Suffix (Einstellung `sessioncookie`)
// und das Login-Cookie `MOODLEID…_`.
static RE_SESSION_COOKIE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)\b(MoodleSession\w*|MOODLEID\w*)=[^;\s\x22']+").unwrap());

static RE_SECRET_JSON: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)("(?:sesskey|token|wstoken)"\s*:\s*")[^"]*"#).unwrap());

static RE_TOKEN_PATH: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"(?i)(tokenpluginfile\.php/)[^/\s?]+").unwrap());

/// Maskiert Tokens, Sesskeys und Session-Cookies in beliebigem Text (Fehlermeldungen, Logs).
pub fn redact(text: &str) -> String {
    let t = RE_TOKEN_PATH.replace_all(text, "${1}***");
    let t = RE_SESSION_COOKIE.replace_all(&t, "${1}=***");
    let t = RE_SECRET_JSON.replace_all(&t, "${1}***");
    let t = RE_SECRET_QUERY_ENCODED.replace_all(&t, "${1}%3D***");
    RE_SECRET_QUERY.replace_all(&t, "${1}=***").to_string()
}

/// URL für die Speicherung im Index: ohne Query/Fragment, Tokens maskiert.
pub fn redact_url(url: &str) -> String {
    match Url::parse(url) {
        Ok(mut u) => {
            u.set_query(None);
            u.set_fragment(None);
            redact(u.as_str())
        }
        Err(_) => redact(url),
    }
}
