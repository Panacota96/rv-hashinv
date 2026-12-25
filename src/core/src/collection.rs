//! Link to an RV Triage collection (gap G29 of rv-triage's admissibility notes).
//!
//! An input folder that holds a `manifest.json` of format `rakvor.triage-manifest/1` is an RV Triage package. Its
//! collection's audit log sits in the standard layout, `<OUT>/logs/<RUN-ID>/audit.jsonl` for a package at
//! `<OUT>/reports/<RUN-ID>/package`. The intake verifies that log with the same code as `verify-log` (chain,
//! timestamp, re-hash of every packaged file it records), records the collection's run id and final audit head
//! in its own audit log (`collection_linked`), and compares every file it registers with the digest the
//! collection recorded for it on the machine where it was collected. A manifest of another version is named as unknown
//! (`COLLECTION_FORMAT_UNKNOWN`); the log is verified and the digests are compared all the same.
//!
//! ```text
//! package/manifest.json ──► ../../../logs/<RUN-ID>/audit.jsonl ──► verify_log ──► collection_linked
//!            every registered item under the package ──► digest recorded by the collection? ──► finding or none
//! ```

use crate::analyzer::{Finding, Severity};
use crate::hash::HashAlgo;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const MANIFEST_FORMAT: &str = "rakvor.triage-manifest/1";
/// Any version of it: another one is a package too, and said to be unknown.
const MANIFEST_FAMILY: &str = "rakvor.triage-manifest/";
pub const COLLECTION_DIGEST_MISMATCH: &str = "COLLECTION_DIGEST_MISMATCH";
pub const COLLECTION_LOG_UNVERIFIED: &str = "COLLECTION_LOG_UNVERIFIED";
pub const COLLECTION_FORMAT_UNKNOWN: &str = "COLLECTION_FORMAT_UNKNOWN";

/// What the collection's audit log says, and whether it can be trusted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LogState {
    /// Chain intact and every check of `verify-log` passed.
    Intact,
    /// Chain intact (the recorded digests are authentic) but `verify-log` reported problems, e.g. a packaged file
    /// edited or deleted after the collection, or a timestamp that does not verify.
    Problems(Vec<String>),
    /// Chain broken: nothing the log records can be trusted.
    Broken(Vec<String>),
    /// No collection log next to the package (copied without its `logs/` folder).
    Missing(String),
}

impl LogState {
    pub fn key(&self) -> &'static str {
        match self {
            LogState::Intact => "intact",
            LogState::Problems(_) => "problems",
            LogState::Broken(_) => "chain_broken",
            LogState::Missing(_) => "missing",
        }
    }
    /// True when the digests the log records can be used (its chain is intact).
    pub fn digests_usable(&self) -> bool {
        matches!(self, LogState::Intact | LogState::Problems(_))
    }
    fn reason(&self) -> String {
        match self {
            LogState::Intact => String::new(),
            LogState::Problems(p) | LogState::Broken(p) => {
                p.iter().take(3).cloned().collect::<Vec<_>>().join("; ")
            }
            LogState::Missing(m) => m.clone(),
        }
    }
}

/// One package and its collection.
#[derive(Clone, Debug)]
pub struct PackageLink {
    /// The package folder, normalised like item paths (`case::normalize`).
    pub package: PathBuf,
    pub manifest_sha256: String,
    pub manifest: Value,
    pub log: PathBuf,
    pub state: LogState,
    /// Why this version cannot read the manifest (another format, or damaged), if it cannot. It hides nothing of
    /// `state`: whoever edits the manifest must not turn off the other checks.
    pub unknown_format: Option<String>,
    /// Final audit entry of the collection (seq, entry hash), when the log is readable.
    pub head: Option<(u64, String)>,
    pub timestamps: Vec<String>,
    /// Collection tool, version and run id: from the log's `run_started` entry, else from the manifest (rv-triage
    /// 0.2.0 manifests do not carry them).
    pub tool: Option<String>,
    pub version: Option<String>,
    pub run_id: Option<String>,
    /// Normalised path of every packaged file → the digests the collection recorded (`output_written`).
    pub recorded: BTreeMap<String, BTreeMap<String, String>>,
}

/// Why this version cannot read this manifest; None when it can.
fn unknown_format(manifest: &std::io::Result<Vec<u8>>) -> Option<String> {
    let manifest = match manifest {
        Ok(b) if b.is_empty() => return Some("manifest.json is empty".into()),
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Some("manifest.json is missing".into());
        }
        Err(e) => return Some(format!("manifest.json cannot be read: {e}")),
    };
    match serde_json::from_slice::<Value>(manifest) {
        Ok(m) if m["format"] == MANIFEST_FORMAT => None,
        Ok(m) => Some(format!(
            "manifest format {} (this version reads {MANIFEST_FORMAT})",
            m["format"].to_string().chars().take(80).collect::<String>()
        )),
        Err(e) => Some(format!("manifest.json cannot be read: {e}")),
    }
}

/// Input folders that are RV Triage packages: a `manifest.json` of [`MANIFEST_FAMILY`] directly inside, or a folder
/// that has a collection log at the place where RV Triage writes it, whatever its manifest says.
/// The reports of any other Rakvor tool have a log at that place too: the folder is named `package`, or RV Triage
/// wrote the log.
pub fn detect(inputs: &[PathBuf]) -> Vec<PathBuf> {
    let mut out: Vec<PathBuf> = inputs
        .iter()
        .filter(|p| p.is_dir())
        .filter(|p| {
            let format = std::fs::read(p.join("manifest.json"))
                .ok()
                .and_then(|b| serde_json::from_slice::<Value>(&b).ok())
                .and_then(|m| m["format"].as_str().map(String::from));
            format.is_some_and(|f| f.starts_with(MANIFEST_FAMILY))
                || has_collection_log(&crate::case::normalize(p))
        })
        .map(|p| crate::case::normalize(p))
        .collect();
    out.sort();
    out.dedup();
    out
}

/// `<OUT>/logs/<RUN-ID>/audit.jsonl` for a package at `<OUT>/reports/<RUN-ID>/package`.
pub fn collection_log(package: &Path) -> Option<PathBuf> {
    let run = package.parent()?;
    let reports = run.parent()?;
    // Windows: the path may be typed in another case.
    if !reports.file_name()?.eq_ignore_ascii_case("reports") {
        return None;
    }
    Some(
        reports
            .parent()?
            .join("logs")
            .join(run.file_name()?)
            .join("audit.jsonl"),
    )
}

fn has_collection_log(folder: &Path) -> bool {
    let Some(log) = collection_log(folder).filter(|l| l.is_file()) else {
        return false;
    };
    let named = |name: &str| {
        folder
            .file_name()
            .is_some_and(|n| n.eq_ignore_ascii_case(name))
    };
    if named("package") {
        return true;
    }
    // The reports of the collection itself are beside its package.
    if named("items") && folder.with_file_name("package").is_dir() {
        return false;
    }
    let Ok(bytes) = std::fs::read(&log) else {
        return true; // named, with the reason: the log cannot be checked
    };
    let text = String::from_utf8_lossy(&bytes);
    match serde_json::from_str::<Value>(text.lines().next().unwrap_or_default()) {
        Ok(first) => first["details"]["tool"] == "rv-triage",
        Err(_) => text.contains("rv-triage"), // damaged at the start
    }
}

/// `rel` (with `/`) below `folder`.
fn below(folder: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(folder.to_path_buf(), |p, part| p.join(part))
}

/// A file that the collection recorded, looked for in the folder as given instead of `package`: None when it is not
/// there, else whether it is the recorded one. Every file is read: not all of them need be items of this run.
fn check_moved(package: &Path, rel: &str, entry: Option<&Value>) -> Option<Result<(), String>> {
    let path = match crate::casepath::without_links(package, rel) {
        Ok(p) if p.is_file() => p,
        Ok(_) => return None,
        Err(e) => return Some(Err(e)),
    };
    let hashes = entry.and_then(|e| e["details"]["hashes"].as_object());
    let recorded: Vec<(HashAlgo, String)> = hashes
        .into_iter()
        .flatten()
        .filter_map(|(k, v)| Some((HashAlgo::parse(k)?, v.as_str()?.to_ascii_lowercase())))
        .collect();
    if recorded.is_empty() {
        return Some(Err("no digest recorded, not compared".into()));
    }
    // At most two algorithms per read.
    for pair in recorded.chunks(2) {
        let algos: Vec<HashAlgo> = pair.iter().map(|(a, _)| *a).collect();
        let now = std::fs::File::open(&path)
            .and_then(|f| crate::hash::hash_reader(f, &algos, |_| true))
            .map(|o| o.map(|o| o.digests).unwrap_or_default());
        match now {
            Err(e) => return Some(Err(format!("cannot be read ({e})"))),
            Ok(d) if d == pair => {}
            Ok(_) => {
                return Some(Err(
                    "differs from the collection's log: edited or replaced".into()
                ));
            }
        }
    }
    Some(Ok(()))
}

fn read_entries(path: &Path) -> Vec<Value> {
    std::fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

/// Verifies the collection of `package` and reads what it recorded.
pub fn link(package: &Path) -> PackageLink {
    link_with_missing(package).0
}

/// Keep the public PackageLink API stable. Capture typed issues in the same verification pass.
pub(crate) fn link_with_missing(package: &Path) -> (PackageLink, Vec<Value>) {
    let mut missing = Vec::new();
    let manifest_read = std::fs::read(package.join("manifest.json"));
    let unknown_format = unknown_format(&manifest_read);
    let manifest_bytes = manifest_read.unwrap_or_default();
    let manifest: Value = serde_json::from_slice(&manifest_bytes).unwrap_or(Value::Null);
    let manifest_sha256 = crate::hash::hash_bytes(&manifest_bytes, HashAlgo::Sha256);
    let log = collection_log(package).unwrap_or_else(|| package.join("..").join("audit.jsonl"));
    let mut l = PackageLink {
        package: package.to_path_buf(),
        manifest_sha256,
        manifest,
        log: log.clone(),
        state: LogState::Missing(String::new()),
        unknown_format,
        head: None,
        timestamps: vec![],
        tool: None,
        version: None,
        run_id: None,
        recorded: BTreeMap::new(),
    };
    let text = |v: &Value| v.as_str().map(String::from);
    l.tool = text(&l.manifest["tool"]);
    l.version = text(&l.manifest["version"]);
    l.run_id = text(&l.manifest["run_id"]);
    if !log.is_file() {
        l.state = LogState::Missing(format!(
            "no collection audit log at {} (the package was copied without the collection's logs folder)",
            log.display()
        ));
        return (l, missing);
    }
    match crate::verify::verify_log(&log) {
        Err(e) => {
            l.state = LogState::Missing(e);
            return (l, missing);
        }
        Ok(v) => {
            l.timestamps = v.timestamps.clone();
            let chain_broken = v.entries == 0 || v.outputs.is_none();
            let mut problems = v.problems.clone();
            let mut renamed = 0;
            let entries = read_entries(&log);
            let by_seq: std::collections::HashMap<u64, &Value> = entries
                .iter()
                .filter_map(|e| Some((e["seq"].as_u64()?, e)))
                .collect();
            if !chain_broken && let Some(outputs) = &v.outputs {
                for issue in &outputs.problems {
                    if issue.kind == crate::outputs::ProblemKind::Missing
                        && let Some(path) = issue.file.strip_prefix("reports/package/")
                    {
                        // Looked for under `package`; the folder as given may have another name.
                        let entry = by_seq.get(&issue.seq).copied();
                        if let Some(checked) = check_moved(package, path, entry) {
                            let line = issue.to_string();
                            problems.retain(|p| *p != line);
                            match checked {
                                Ok(()) => renamed += 1,
                                Err(e) => problems.push(format!("output package/{path}: {e}")),
                            }
                            continue;
                        }
                        let name = path.rsplit(['/', '\\']).next().unwrap_or_default();
                        missing.push(json!({"entry": issue.seq, "name": name}));
                    }
                }
            }
            if renamed > 0 {
                problems.push(format!(
                    "the package is not in the collection's folder `package`: {renamed} recorded files were found unchanged in {}",
                    package.display()
                ));
            }
            l.state = if chain_broken {
                LogState::Broken(if problems.is_empty() {
                    vec!["the collection audit chain does not verify".into()]
                } else {
                    problems
                })
            } else if problems.is_empty() {
                LogState::Intact
            } else {
                LogState::Problems(problems)
            };
        }
    }
    l.head = crate::audit::heads(&log).into_iter().next_back();
    if l.state.digests_usable()
        && let Some(first) = read_entries(&log).into_iter().next()
        && first["action"] == "run_started"
    {
        l.tool = text(&first["details"]["tool"]).or(l.tool);
        l.version = text(&first["details"]["version"]).or(l.version);
        l.run_id = text(&first["run_id"]).or(l.run_id);
    }
    if l.state.digests_usable() {
        for e in read_entries(&log) {
            if e["action"] != "output_written" {
                continue;
            }
            let Some(file) = e["details"]["file"].as_str() else {
                continue;
            };
            let Some(rel) = file.strip_prefix("package/") else {
                continue;
            };
            // From the folder as it was given: it may have been renamed, or typed in another case.
            let p = below(package, rel);
            let digests: BTreeMap<String, String> = e["details"]["hashes"]
                .as_object()
                .map(|m| {
                    m.iter()
                        .filter_map(|(k, v)| {
                            v.as_str().map(|h| (k.clone(), h.to_ascii_lowercase()))
                        })
                        .collect()
                })
                .unwrap_or_default();
            l.recorded.insert(crate::case::normalize_path(&p), digests);
        }
    }
    (l, missing)
}

/// Per-package tally of [`check_item`] results.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub matched: u64,
    pub mismatched: u64,
    pub not_in_collection: u64,
    pub unverified: u64,
}

impl Tally {
    pub fn add(&mut self, c: ItemCheck) {
        match c {
            ItemCheck::Matched => self.matched += 1,
            ItemCheck::Mismatched => self.mismatched += 1,
            ItemCheck::NotInCollection => self.not_in_collection += 1,
            ItemCheck::Unverified => self.unverified += 1,
        }
    }
}

/// The `collection_linked` audit details.
pub fn details(l: &PackageLink, t: Tally) -> Value {
    json!({
        "package": l.package.display().to_string(),
        "manifest_sha256": l.manifest_sha256,
        "collection": {
            "tool": l.tool, "version": l.version, "run_id": l.run_id,
            "log": l.log.display().to_string(),
            "audit_entries": l.head.as_ref().map(|h| h.0),
            "audit_head": l.head.as_ref().map(|h| h.1.clone()),
            "timestamps": l.timestamps,
        },
        // A problem of the collection's log says more than a manifest of another version.
        "verification": match (&l.unknown_format, &l.state) {
            (Some(_), LogState::Intact | LogState::Missing(_)) => "unknown_format",
            (_, state) => state.key(),
        },
        "problems": match &l.state {
            LogState::Problems(p) | LogState::Broken(p) => p.clone(),
            LogState::Missing(m) => vec![m.clone()],
            LogState::Intact => vec![],
        }.into_iter().chain(l.unknown_format.clone()).collect::<Vec<_>>(),
        "items": {"matched": t.matched, "mismatched": t.mismatched, "not_in_collection": t.not_in_collection,
                  "unverified": t.unverified},
    })
}

/// How one registered item relates to its collection.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ItemCheck {
    Matched,
    Mismatched,
    NotInCollection,
    Unverified,
}

/// Compares an item under `l.package` with the digests its collection recorded. Returns the check and the finding to
/// add to the item: what is wrong with it or with the collection's log, else that the package has an unknown format.
pub fn check_item(
    l: &PackageLink,
    path: &Path,
    hashes: &[(HashAlgo, String)],
) -> (ItemCheck, Option<Finding>) {
    let (check, finding) = compare_item(l, path, hashes);
    let Some(why) = &l.unknown_format else {
        return (check, finding);
    };
    let reason = match &l.state {
        LogState::Missing(m) => format!("{why}; {m}"),
        _ => why.clone(),
    };
    let unknown = Finding::new(COLLECTION_FORMAT_UNKNOWN, Severity::Medium).with("reason", reason);
    match &l.state {
        LogState::Missing(_) => (check, Some(unknown)),
        _ => (check, finding.or(Some(unknown))),
    }
}

fn compare_item(
    l: &PackageLink,
    path: &Path,
    hashes: &[(HashAlgo, String)],
) -> (ItemCheck, Option<Finding>) {
    if !l.state.digests_usable() {
        return (
            ItemCheck::Unverified,
            Some(
                Finding::new(COLLECTION_LOG_UNVERIFIED, Severity::Medium)
                    .with("state", l.state.key())
                    .with("reason", l.state.reason())
                    .with("log", l.log.display().to_string()),
            ),
        );
    }
    let Some(rec) = l.recorded.get(&crate::case::normalize_path(path)) else {
        return (ItemCheck::NotInCollection, None);
    };
    for (alg, now) in hashes {
        if let Some(then) = rec.get(alg.name())
            && !then.eq_ignore_ascii_case(now)
        {
            return (
                ItemCheck::Mismatched,
                Some(
                    Finding::new(COLLECTION_DIGEST_MISMATCH, Severity::High)
                        .with("algorithm", alg.name())
                        .with("collected", then.clone())
                        .with("registered", now.clone())
                        .with("run_id", l.run_id.clone().unwrap_or_else(|| "?".into())),
                ),
            );
        }
    }
    if hashes.iter().any(|(a, _)| rec.contains_key(a.name())) {
        return (ItemCheck::Matched, None);
    }
    // No algorithm in common (e.g. an intake with blake3 of a sha256 collection): hash the file again with the
    // collection's algorithm, so an edited file is never passed over as "not in the collection".
    for (name, then) in rec {
        let Some(alg) = HashAlgo::parse(name) else {
            continue;
        };
        let now = match std::fs::File::open(path)
            .and_then(|f| crate::hash::hash_reader(f, &[alg], |_| true))
        {
            Ok(Some(o)) => o.digests[0].1.clone(),
            _ => continue,
        };
        if !then.eq_ignore_ascii_case(&now) {
            return (
                ItemCheck::Mismatched,
                Some(
                    Finding::new(COLLECTION_DIGEST_MISMATCH, Severity::High)
                        .with("algorithm", alg.name())
                        .with("collected", then.clone())
                        .with("registered", now)
                        .with("run_id", l.run_id.clone().unwrap_or_else(|| "?".into())),
                ),
            );
        }
        return (ItemCheck::Matched, None);
    }
    (ItemCheck::NotInCollection, None)
}

/// The package (if any) an item belongs to.
pub fn package_of<'a>(links: &'a [PackageLink], path: &Path) -> Option<&'a PackageLink> {
    let p = crate::case::normalize(path);
    links.iter().find(|l| p.starts_with(&l.package))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{RunConfig, run};
    use std::sync::atomic::AtomicBool;

    /// `<out>/reports/<RUN>/package` with two files and a manifest, and the collection's audit log at
    /// `<out>/logs/<RUN>/audit.jsonl` recording their digests, as RV Triage writes them.
    fn package(out: &Path) -> PathBuf {
        let manifest = json!({"format": MANIFEST_FORMAT, "collected": []});
        package_with(out, &serde_json::to_vec_pretty(&manifest).unwrap())
    }

    fn package_with(out: &Path, manifest: &[u8]) -> PathBuf {
        let run_id = "20261117T100000Z-c0ffee";
        let pkg = out.join("reports").join(run_id).join("package");
        let files = [
            (
                "artifacts/hives/Windows/System32/config/SYSTEM",
                &b"regf-synthetic"[..],
            ),
            (
                "artifacts/prefetch/Windows/Prefetch/A.pf",
                b"MAM\x04synthetic",
            ),
        ];
        let mut log =
            crate::audit::AuditLog::create(&out.join("logs").join(run_id), run_id, "tester")
                .unwrap();
        log.record(
            "run_started",
            None,
            json!({"tool": "rv-triage", "version": "0.2.0"}),
        )
        .unwrap();
        let mut all: Vec<(String, Vec<u8>)> = files
            .iter()
            .map(|(p, b)| (p.to_string(), b.to_vec()))
            .collect();
        all.push(("manifest.json".into(), manifest.to_vec()));
        for (rel, bytes) in &all {
            let p = rel.split('/').fold(pkg.clone(), |p, part| p.join(part));
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, bytes).unwrap();
            let sha = crate::hash::hash_bytes(bytes, HashAlgo::Sha256);
            log.record(
                "output_written",
                Some(rel),
                json!({"file": format!("package/{rel}"), "hashes": {"sha256": sha}}),
            )
            .unwrap();
        }
        log.record("run_finished", None, json!({})).unwrap();
        pkg
    }

    fn intake(input: &Path, out: &Path) -> (crate::RunSummary, Vec<Value>) {
        let cfg = RunConfig {
            inputs: vec![input.to_path_buf()],
            recursive: true,
            out_dir: out.to_path_buf(),
            langs: vec!["en".into()],
            ..Default::default()
        };
        let s = run(&cfg, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        let entries = read_entries(&s.log_dir.join("audit.jsonl"));
        (s, entries)
    }

    fn linked(entries: &[Value]) -> Vec<&Value> {
        entries
            .iter()
            .filter(|e| e["action"] == "collection_linked")
            .map(|e| &e["details"])
            .collect()
    }

    fn codes(s: &crate::RunSummary) -> Vec<String> {
        let mut c: Vec<String> = Vec::new();
        for tj in std::fs::read_dir(s.report_dir.join("items")).unwrap() {
            let j: Value = serde_json::from_str(
                &std::fs::read_to_string(tj.unwrap().path().join("technical.json")).unwrap(),
            )
            .unwrap();
            c.extend(
                j["findings"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f["code"].as_str().unwrap().to_string()),
            );
        }
        c
    }

    #[test]
    fn an_intact_package_is_linked_to_its_collection_head() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        let (s, e) = intake(&pkg, &t.path().join("out"));
        let l = linked(&e);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0]["verification"], "intact", "{}", l[0]);
        assert_eq!(l[0]["items"]["matched"], 3);
        assert_eq!(l[0]["collection"]["run_id"], "20261117T100000Z-c0ffee");
        assert_eq!(l[0]["collection"]["tool"], "rv-triage");
        let col = t
            .path()
            .join("usb/logs/20261117T100000Z-c0ffee/audit.jsonl");
        let (seq, head) = crate::audit::heads(&col).into_iter().next_back().unwrap();
        assert_eq!(l[0]["collection"]["audit_entries"], seq);
        assert_eq!(l[0]["collection"]["audit_head"], head);
        assert!(!codes(&s).iter().any(|c| c.starts_with("COLLECTION_")));
        assert_eq!(s.high, 0);
    }

    #[test]
    fn a_missing_artifact_is_reported_even_when_every_remaining_file_matches() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        std::fs::remove_file(pkg.join("artifacts/prefetch/Windows/Prefetch/A.pf")).unwrap();
        let (s, entries) = intake(&pkg, &t.path().join("out"));
        let links = linked(&entries);
        assert_eq!(links.len(), 1);
        let d = links[0];
        assert_eq!(d["verification"], "problems");
        assert_eq!(d["items"]["matched"], 2);
        assert_eq!(d["items"]["mismatched"], 0);
        assert!(d["problems"][0].as_str().unwrap().contains("A.pf: missing"));
        let missing = d["missing_outputs"].as_array().unwrap();
        assert_eq!(missing.len(), 1);
        assert_eq!(missing[0]["name"], "A.pf");
        let seq = missing[0]["entry"].as_u64().unwrap();
        assert!(
            d["problems"][0]
                .as_str()
                .unwrap()
                .contains(&format!("#{seq})"))
        );
        assert_eq!(s.high, 0);
    }

    #[test]
    fn a_file_edited_after_the_collection_is_a_high_finding() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        std::fs::write(
            pkg.join("artifacts/prefetch/Windows/Prefetch/A.pf"),
            b"edited",
        )
        .unwrap();
        let (s, e) = intake(&pkg, &t.path().join("out"));
        let l = linked(&e);
        assert_eq!(l[0]["verification"], "problems", "{}", l[0]);
        assert_eq!(l[0]["items"]["mismatched"], 1);
        assert_eq!(l[0]["missing_outputs"], json!([]));
        assert_eq!(l[0]["items"]["matched"], 2);
        assert_eq!(
            codes(&s)
                .iter()
                .filter(|c| *c == COLLECTION_DIGEST_MISMATCH)
                .count(),
            1
        );
        assert!(s.high >= 1);
    }

    #[test]
    fn an_edit_is_caught_even_without_a_common_algorithm() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        std::fs::write(
            pkg.join("artifacts/prefetch/Windows/Prefetch/A.pf"),
            b"edited",
        )
        .unwrap();
        let cfg = RunConfig {
            inputs: vec![pkg.clone()],
            recursive: true,
            algorithms: vec![HashAlgo::Blake3],
            out_dir: t.path().join("out"),
            langs: vec!["en".into()],
            ..Default::default()
        };
        let s = run(&cfg, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        let e = read_entries(&s.log_dir.join("audit.jsonl"));
        let l = linked(&e);
        assert_eq!(l[0]["items"]["mismatched"], 1, "{}", l[0]);
        assert_eq!(l[0]["items"]["matched"], 2);
        assert_eq!(
            codes(&s)
                .iter()
                .filter(|c| *c == COLLECTION_DIGEST_MISMATCH)
                .count(),
            1
        );
        assert!(s.high >= 1);
    }

    #[test]
    fn a_package_named_in_an_input_list_is_linked() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        let list = t.path().join("list.txt");
        std::fs::write(&list, format!("{}\n", pkg.display())).unwrap();
        let cfg = RunConfig {
            input_list: Some(list),
            recursive: true,
            out_dir: t.path().join("out"),
            langs: vec!["en".into()],
            ..Default::default()
        };
        let s = run(&cfg, &mut |_| {}, &AtomicBool::new(false)).unwrap();
        let e = read_entries(&s.log_dir.join("audit.jsonl"));
        let l = linked(&e);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0]["items"]["matched"], 3, "{}", l[0]);
    }

    #[test]
    fn a_package_copied_without_its_logs_is_unverified() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        let copy = t.path().join("copied").join("package");
        for e in walkdir::WalkDir::new(&pkg) {
            let e = e.unwrap();
            let dst = copy.join(e.path().strip_prefix(&pkg).unwrap());
            if e.file_type().is_dir() {
                std::fs::create_dir_all(&dst).unwrap();
            } else {
                std::fs::copy(e.path(), &dst).unwrap();
            }
        }
        let (s, e) = intake(&copy, &t.path().join("out"));
        let l = linked(&e);
        assert_eq!(l[0]["verification"], "missing", "{}", l[0]);
        assert!(!l[0]["problems"].as_array().unwrap().is_empty());
        assert_eq!(l[0]["items"]["matched"], 0);
        assert_eq!(l[0]["items"]["unverified"], 3);
        assert_eq!(
            codes(&s)
                .iter()
                .filter(|c| *c == COLLECTION_LOG_UNVERIFIED)
                .count(),
            3
        );
        assert_eq!(s.high, 0);
    }

    fn count(s: &crate::RunSummary, code: &str) -> usize {
        codes(s).iter().filter(|c| *c == code).count()
    }

    const LATER: &[u8] = br#"{"format":"rakvor.triage-manifest/2"}"#;

    /// A package of a later RV Triage, or with a manifest that cannot be read, is said to be one, and its files are
    /// still compared with the collection's log.
    #[test]
    fn a_package_of_an_unknown_format_is_named_and_compared() {
        for (manifest, reason) in [
            (LATER, "triage-manifest/2"),
            (&br#"{"format":"rakvor.tri"#[..], "cannot be read"),
            (&b"{}"[..], "manifest format null"),
        ] {
            let t = tempfile::tempdir().unwrap();
            let pkg = package_with(&t.path().join("usb"), manifest);
            let (s, e) = intake(&pkg, &t.path().join("out"));
            let l = linked(&e);
            assert_eq!(l.len(), 1, "{reason}");
            assert_eq!(l[0]["verification"], "unknown_format");
            assert!(l[0]["problems"][0].as_str().unwrap().contains(reason));
            assert_eq!(l[0]["items"]["matched"], 3, "{}", l[0]);
            assert_eq!((count(&s, COLLECTION_FORMAT_UNKNOWN), s.high), (3, 0));
        }
    }

    /// Changing the manifest, or deleting it, does not turn off the other checks.
    #[test]
    fn an_unknown_format_hides_no_other_problem() {
        let t = tempfile::tempdir().unwrap();
        // The manifest edited after the collection: a high finding on it.
        let pkg = package(&t.path().join("usb1"));
        std::fs::write(pkg.join("manifest.json"), LATER).unwrap();
        let (s, e) = intake(&pkg, &t.path().join("out1"));
        assert_eq!(linked(&e)[0]["verification"], "problems");
        assert_eq!(count(&s, COLLECTION_DIGEST_MISMATCH), 1);
        assert_eq!(count(&s, COLLECTION_FORMAT_UNKNOWN), 2);

        // The manifest deleted: named as missing, the rest compared.
        std::fs::remove_file(pkg.join("manifest.json")).unwrap();
        let (_, e) = intake(&pkg, &t.path().join("out2"));
        let l = linked(&e);
        assert_eq!(l[0]["missing_outputs"][0]["name"], "manifest.json");
        assert_eq!(l[0]["items"]["matched"], 2);

        // A file edited in a package of a later format.
        let pkg = package_with(&t.path().join("usb3"), LATER);
        std::fs::write(
            pkg.join("artifacts/prefetch/Windows/Prefetch/A.pf"),
            b"edited",
        )
        .unwrap();
        let (s, _) = intake(&pkg, &t.path().join("out3"));
        assert_eq!(count(&s, COLLECTION_DIGEST_MISMATCH), 1);
        assert!(s.high >= 1);

        // Its log edited.
        let log = collection_log(&pkg).unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, text.replacen("tester", "mallory", 1)).unwrap();
        let (s, e) = intake(&pkg, &t.path().join("out4"));
        assert_eq!(linked(&e)[0]["verification"], "chain_broken");
        assert_eq!(count(&s, COLLECTION_LOG_UNVERIFIED), 3);

        // Its log not copied: the unknown format is named, with the reason why nothing was compared.
        std::fs::remove_file(&log).unwrap();
        let (s, e) = intake(&pkg, &t.path().join("out5"));
        assert_eq!(linked(&e)[0]["items"]["unverified"], 3);
        assert_eq!(count(&s, COLLECTION_FORMAT_UNKNOWN), 3);
    }

    #[test]
    fn an_ordinary_folder_has_no_collection_link() {
        let t = tempfile::tempdir().unwrap();
        let ev = t.path().join("ev");
        std::fs::create_dir_all(&ev).unwrap();
        std::fs::write(ev.join("manifest.json"), br#"{"format":"something-else"}"#).unwrap();
        let (_, e) = intake(&ev, &t.path().join("out"));
        assert!(linked(&e).is_empty());
        assert!(detect(&[ev]).is_empty());
    }

    /// The reports of a tool's own run have a log at the same place; they are no RV Triage package.
    #[test]
    fn the_reports_of_another_tool_are_no_package() {
        let t = tempfile::tempdir().unwrap();
        let ev = t.path().join("a.txt");
        std::fs::write(&ev, "a").unwrap();
        let (s, _) = intake(&ev, &t.path().join("out"));
        let items = s.report_dir.join("items");
        assert!(collection_log(&items).is_some_and(|l| l.is_file()));
        assert!(detect(std::slice::from_ref(&items)).is_empty());
        // A package under another folder name is still one, with its manifest gone.
        let pkg = package(&t.path().join("usb"));
        let renamed = pkg.with_file_name("copy");
        std::fs::rename(&pkg, &renamed).unwrap();
        std::fs::remove_file(renamed.join("manifest.json")).unwrap();
        assert_eq!(detect(std::slice::from_ref(&renamed)).len(), 1);
        // Also when the start of the collection log is damaged.
        let log = collection_log(&renamed).unwrap();
        let text = std::fs::read_to_string(&log).unwrap();
        std::fs::write(&log, &text[1..]).unwrap();
        assert_eq!(detect(std::slice::from_ref(&renamed)).len(), 1);
        std::fs::write(&log, &text).unwrap();
        // The collection's own reports are no package while the package is beside them.
        let own = renamed.with_file_name("items");
        std::fs::create_dir(&own).unwrap();
        std::fs::rename(&renamed, &pkg).unwrap();
        assert!(detect(std::slice::from_ref(&own)).is_empty());
    }

    /// Renaming the package folder does not hide an edited file.
    #[test]
    fn a_renamed_package_is_still_compared() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        for (n, name) in ["package-copy", "PACKAGE"].iter().enumerate() {
            let renamed = pkg.with_file_name(name);
            std::fs::rename(&pkg, &renamed).unwrap();
            let edited = renamed.join("artifacts/prefetch/Windows/Prefetch/A.pf");
            std::fs::write(edited, b"edited").unwrap();
            let (s, e) = intake(&renamed, &t.path().join(format!("out{n}")));
            let l = linked(&e);
            assert_eq!(l[0]["items"]["matched"], 2, "{name}: {}", l[0]);
            assert_eq!(l[0]["items"]["mismatched"], 1, "{name}");
            assert_eq!(count(&s, COLLECTION_DIGEST_MISMATCH), 1, "{name}");
            // Found and compared, so not reported as missing.
            assert_eq!(l[0]["missing_outputs"], json!([]), "{name}: {}", l[0]);
            let told = l[0].to_string().contains("not in the collection's folder");
            assert_eq!(told, !pkg.is_dir(), "{name}: {}", l[0]);
            std::fs::rename(&renamed, &pkg).unwrap();
        }
    }

    /// Every recorded file of a renamed package is read, also one that is no item of the run, and no link counts.
    #[test]
    fn an_edit_in_a_renamed_package_is_named_without_a_scan() {
        let t = tempfile::tempdir().unwrap();
        let pkg = package(&t.path().join("usb"));
        let renamed = pkg.with_file_name("package-copy");
        std::fs::rename(&pkg, &renamed).unwrap();
        let problems = || match link(&renamed).state {
            LogState::Problems(p) => p,
            other => panic!("{other:?}"),
        };
        assert_eq!(problems().len(), 1, "{:?}", problems());
        let edited = renamed.join("artifacts/prefetch/Windows/Prefetch/A.pf");
        let original = std::fs::read(&edited).unwrap();
        std::fs::write(&edited, b"edited").unwrap();
        let p = problems();
        assert!(
            p.iter()
                .any(|l| l.contains("A.pf") && l.contains("edited or replaced")),
            "{p:?}"
        );
        std::fs::write(&edited, original).unwrap();
        let elsewhere = t.path().join("elsewhere");
        std::fs::rename(renamed.join("artifacts"), &elsewhere).unwrap();
        crate::casepath::tests::link_dir(&elsewhere, &renamed.join("artifacts"));
        let p = problems();
        assert!(
            p.iter()
                .any(|l| l.contains("A.pf") && l.contains("is a link")),
            "{p:?}"
        );
    }

    #[test]
    fn collection_log_location_follows_the_standard_layout() {
        let p = Path::new("/x/out/reports/RUN-1/package");
        assert_eq!(
            collection_log(p),
            Some(PathBuf::from("/x/out/logs/RUN-1/audit.jsonl"))
        );
        assert!(collection_log(Path::new("/x/out/Reports/RUN-1/package")).is_some());
        assert_eq!(collection_log(Path::new("/x/elsewhere/package")), None);
    }
}
