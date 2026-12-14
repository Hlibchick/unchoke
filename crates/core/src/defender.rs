//! Defender / Dev Drive report: is real-time scanning eating your
//! builds, and is there a Dev Drive? Read-only; exclusions are never
//! changed here — that is a security decision for the user.

use serde::Serialize;

#[derive(Debug, Clone, Serialize, Default)]
pub struct DefenderReport {
    pub available: bool,
    pub real_time_protection: Option<bool>,
    pub exclusion_paths: Vec<String>,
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

#[cfg(windows)]
pub fn scan() -> DefenderReport {
    let ps = |script: &str| -> String {
        std::process::Command::new("powershell")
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
    let exclusions = parse_exclusions(&ps(
        "Get-MpPreference | Select-Object -ExpandProperty ExclusionPath",
    ));
    let dev_drives = parse_exclusions(&ps(
        "Get-Volume | Where-Object { $_.FileSystem -eq 'ReFS' } | ForEach-Object { $_.DriveLetter }",
    ));
    DefenderReport {
        available: real_time.is_some(),
        real_time_protection: real_time,
        exclusion_paths: exclusions,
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
    fn parses_exclusion_list() {
        let out = "C:\\Projects\r\n\r\nD:\\DevDrive\r\n";
        assert_eq!(parse_exclusions(out), vec!["C:\\Projects", "D:\\DevDrive"]);
    }
}
