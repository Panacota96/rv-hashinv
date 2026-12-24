//! Paths that are written in a case folder (`run_dir` in the case log, `path` in the registry).
//!
//! A case folder can come from someone else, so a path in it is data: it is judged as text before any file call.
//! A run folder must be `runs/<tool>/<RUN-ID>` inside the case, reached without a link. Evidence may lie anywhere
//! on this computer, but a network or device path is opened only when the examiner asks for it.
//!
//! A file that is exchanged between this check and its use is not detected.
//!
//! Shared by all Rakvor tools: keep this file identical in every repository.

use std::path::{Path, PathBuf};

/// Where a path leads, judged from its text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathClass {
    /// On this computer (mapped drives included: the examiner connected them).
    Local,
    /// `\\server\share\...`
    Network,
    /// `\\.\...`, `\\?\Volume{...}`, `NUL`, ...
    Device,
}

const DEVICE_NAMES: [&str; 6] = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"];

fn is_device_name(name: &str) -> bool {
    let stem = name.split(['.', ':']).next().unwrap_or("").trim_end();
    let stem = stem.to_ascii_uppercase();
    DEVICE_NAMES.contains(&stem.as_str())
        || (stem.starts_with("COM") || stem.starts_with("LPT"))
            && stem.chars().count() == 4
            && stem.ends_with(|c: char| c.is_ascii_digit() || "\u{b9}\u{b2}\u{b3}".contains(c))
}

/// Classifies `text` without touching the file system. A Windows network path is one on every system: a case can
/// be checked on another computer than the one that wrote it.
pub fn classify(text: &str) -> PathClass {
    let windows = cfg!(windows);
    let t = if windows {
        text.replace('/', "\\")
    } else {
        text.to_string()
    };
    if let Some(rest) = t.strip_prefix(r"\\?\") {
        let b = rest.as_bytes();
        return if b.len() >= 4
            && rest.is_char_boundary(4)
            && rest[..4].eq_ignore_ascii_case(r"UNC\")
        {
            PathClass::Network
        } else if b.len() >= 3 && b[0].is_ascii_alphabetic() && &b[1..3] == br":\" {
            PathClass::Local
        } else {
            PathClass::Device
        };
    }
    if t.starts_with(r"\\.\") || t.starts_with(r"\??\") {
        return PathClass::Device;
    }
    if t.starts_with(r"\\") {
        return PathClass::Network;
    }
    if windows && t.rsplit('\\').next().is_some_and(is_device_name) {
        return PathClass::Device;
    }
    PathClass::Local
}

/// Like [`classify`], and follows the links on the way (each link is read, its target is not opened while it leads
/// to a network or device path). A path that does not exist is judged by the part that does.
pub fn classify_followed(path: &Path) -> PathClass {
    let mut todo = path.to_path_buf();
    for _ in 0..40 {
        match classify(&todo.to_string_lossy()) {
            PathClass::Local => {}
            other => return other,
        }
        let Some(next) = first_link(&todo) else {
            return PathClass::Local;
        };
        todo = next;
    }
    // More links than Windows or Linux follow.
    PathClass::Device
}

/// `path` with its first link replaced by the link's target; None when no part of it is a link.
fn first_link(path: &Path) -> Option<PathBuf> {
    let mut at = PathBuf::new();
    let mut parts = path.components();
    while let Some(c) = parts.next() {
        let parent = at.clone();
        at.push(c);
        let Ok(m) = std::fs::symlink_metadata(&at) else {
            continue; // a drive prefix, or a part that does not exist
        };
        if m.file_type().is_symlink() {
            let target = std::fs::read_link(&at).ok()?;
            return Some(parent.join(target).join(parts.as_path()));
        }
    }
    None
}

/// Whether `rel` is exactly `runs/<tool>/<RUN-ID>`: relative, forward slashes, no `..`, no `:`.
pub fn safe_run_dir(rel: &str) -> bool {
    let parts: Vec<&str> = rel.split('/').collect();
    parts.len() == 3
        && parts[0] == "runs"
        && parts.iter().all(|p| {
            !p.is_empty()
                && *p != "."
                && *p != ".."
                && !p.contains(['\\', ':'])
                && !p.chars().any(char::is_control)
                && !p.ends_with(['.', ' '])
                && !is_device_name(p)
        })
}

/// The folder of a run named in the case log. Err (with the reason) when the text is not a run folder of `tool`
/// and `run_id`, or when a link is on the way; nothing outside the case is touched. An empty `tool` or `run_id` is
/// not compared.
pub fn run_folder(case: &Path, rel: &str, tool: &str, run_id: &str) -> Result<PathBuf, String> {
    if !safe_run_dir(rel) {
        return Err("not a run folder of this case (runs/<tool>/<RUN-ID>), not opened".into());
    }
    let mut parts = rel.split('/').skip(1);
    let (t, r) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    if (!tool.is_empty() && t != tool) || (!run_id.is_empty() && r != run_id) {
        return Err("the folder is not the one of this tool and run, not opened".into());
    }
    without_links(case, rel)
}

/// `rel` below `root`, refused when a part of it is a symbolic link or junction. A missing part is no error: the
/// caller reports the missing file.
pub fn without_links(root: &Path, rel: &str) -> Result<PathBuf, String> {
    let mut at = root.to_path_buf();
    for part in rel.split('/') {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(format!("{part} is a link, not followed"));
        }
    }
    Ok(at)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_are_classified_as_text() {
        use PathClass::*;
        for (text, class) in [
            (r"C:\evidence\a.jpg", Local),
            (r"\\?\C:\evidence\a.jpg", Local),
            ("evidence/a.jpg", Local),
            ("", Local),
            (r"\\server\share\a.jpg", Network),
            (r"\\?\UNC\server\share\a.jpg", Network),
            (r"\\?\unc\server\share\a.jpg", Network),
            (r"\\.\PhysicalDrive0", Device),
            (r"\\?\GLOBALROOT\Device\x", Device),
            (r"\\?\Volume{0}\a", Device),
            (r"\??\C:\a", Device),
        ] {
            assert_eq!(classify(text), class, "{text}");
        }
        if cfg!(windows) {
            for (text, class) in [
                ("//server/share/a.jpg", Network),
                (r"\/server\share\a.jpg", Network),
                ("//?/UNC/server/share/a.jpg", Network),
                (r"C:\evidence\NUL", Device),
                ("com1.txt", Device),
                (r"C:\evidence\common.txt", Local),
                (r"C:\evidence\com10", Local),
            ] {
                assert_eq!(classify(text), class, "{text}");
            }
        }
    }

    #[test]
    fn only_a_run_folder_is_a_run_folder() {
        assert!(safe_run_dir("runs/rv-hashinv/20261110T100000Z-ab12cd"));
        for bad in [
            "",
            "runs",
            "runs/rv-hashinv",
            "runs/rv-hashinv/x/logs",
            "runs//x",
            "runs/../x",
            "runs/rv-hashinv/..",
            "runs/rv-hashinv/.. ",
            "/runs/rv-hashinv/x",
            "other/rv-hashinv/x",
            r"runs\rv-hashinv\x",
            r"\\server\share\x",
            "C:/runs/x",
            "runs/C:/x",
            "runs/rv-hashinv/x:stream",
            "runs/rv-hashinv/NUL",
            "runs/rv-hashinv/a\nb",
        ] {
            assert!(!safe_run_dir(bad), "{bad:?}");
        }
        let case = Path::new("no-such-case");
        let rel = "runs/rv-hashinv/R1";
        assert_eq!(
            run_folder(case, rel, "rv-hashinv", "R1").unwrap(),
            case.join("runs").join("rv-hashinv").join("R1")
        );
        assert!(run_folder(case, rel, "", "").is_ok());
        assert!(run_folder(case, rel, "rv-pdfauth", "R1").is_err());
        assert!(run_folder(case, rel, "rv-hashinv", "R2").is_err());
    }

    /// A link to a folder: a symbolic link, or a junction on Windows (which needs no privilege).
    fn link_dir(target: &Path, link: &Path) {
        #[cfg(windows)]
        assert!(
            std::process::Command::new("cmd")
                .args(["/c", "mklink", "/J"])
                .arg(link)
                .arg(target)
                .output()
                .unwrap()
                .status
                .success()
        );
        #[cfg(not(windows))]
        std::os::unix::fs::symlink(target, link).unwrap();
    }

    #[test]
    fn a_link_on_the_way_is_refused_and_a_local_one_followed() {
        let d = std::env::temp_dir().join(format!("rv-casepath-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let outside = d.join("outside");
        std::fs::create_dir_all(outside.join("R1")).unwrap();
        let runs = d.join("case").join("runs");
        std::fs::create_dir_all(&runs).unwrap();
        let link = runs.join("rv-hashinv");
        link_dir(&outside, &link);
        let e = run_folder(&d.join("case"), "runs/rv-hashinv/R1", "", "").unwrap_err();
        assert!(e.contains("is a link"), "{e}");
        assert_eq!(classify_followed(&link.join("R1")), PathClass::Local);
        assert_eq!(classify_followed(&d.join("missing/x")), PathClass::Local);
        // The link itself, not the folder it leads to.
        std::fs::remove_dir(&link)
            .or_else(|_| std::fs::remove_file(&link))
            .unwrap();
        assert!(outside.join("R1").is_dir());
        std::fs::remove_dir_all(&d).unwrap();
    }
}
