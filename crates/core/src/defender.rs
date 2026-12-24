//! Defender / Dev Drive report: is real-time scanning eating your
//! builds, and is there a Dev Drive? Read-only; exclusions are never
//! changed here — that is a security decision for the user.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct DefenderReport {
    pub available: bool,
    pub real_time_protection: Option<bool>,
    pub exclusion_paths: Vec<String>,
    /// Windows hides exclusions from non-administrators.
    pub exclusions_need_admin: bool,
    pub dev_drives: Vec<String>,
    pub note: String,
}

/// Parse `Get-MpPreference | Select-Object -ExpandProperty ExclusionPath`.
pub fn parse_exclusions(output: &str) -> Vec<String> {
    output
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(str::to_string)
        .collect()
}

/// Without admin rights Windows returns one "N/A: Must be an
/// administrator..." line in place of the paths. Paths never start so.
#[cfg_attr(not(windows), allow(dead_code))]
fn needs_admin(exclusions: &[String]) -> bool {
    exclusions.iter().any(|e| e.starts_with("N/A:"))
}

#[cfg(windows)]
pub fn scan() -> DefenderReport {
    let ps = |script: &str| -> String {
        crate::hidden_command("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).to_string())
            .unwrap_or_default()
    };
    let status = ps("(Get-MpComputerStatus).RealTimeProtectionEnabled");
    let real_time = match status.trim() {
        "True" => Some(true),
        "False" => Some(false),
        _ => None,
    };
    let mut exclusions = parse_exclusions(&ps(
        "Get-MpPreference | Select-Object -ExpandProperty ExclusionPath",
    ));
    let need_admin = needs_admin(&exclusions);
    if need_admin {
        exclusions.clear();
    }
    let dev_drives = parse_exclusions(&ps(
        "Get-Volume | Where-Object { $_.FileSystem -eq 'ReFS' } | ForEach-Object { $_.DriveLetter }",
    ));
    DefenderReport {
        available: real_time.is_some(),
        real_time_protection: real_time,
        exclusion_paths: exclusions,
        exclusions_need_admin: need_admin,
        dev_drives,
        note: "Excluding project and cache folders can speed up builds, \
               but it is a security trade-off. Unchoke reports; you decide."
            .to_string(),
    }
}

#[cfg(not(windows))]
pub fn scan() -> DefenderReport {
    DefenderReport {
        note: "Defender checks run on Windows only.".to_string(),
        ..Default::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn admin_message_is_not_an_exclusion() {
        let out = parse_exclusions("N/A: Must be an administrator to view exclusions\r\n");
        assert!(needs_admin(&out));
        assert!(!needs_admin(&parse_exclusions("C:\\Projects\r\n")));
    }

    #[test]
    fn parses_exclusion_list() {
        let out = "C:\\Projects\r\n\r\nD:\\DevDrive\r\n";
        assert_eq!(parse_exclusions(out), vec!["C:\\Projects", "D:\\DevDrive"]);
    }
}
