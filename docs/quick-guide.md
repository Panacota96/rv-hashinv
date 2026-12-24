# Quick guide

<!-- forge:domain -->
RV HashInv is the intake tool of the Rakvor suite. It reads each piece of evidence you give it (one file, a
folder or a list of files) without changing it. It hashes each file with one or two algorithms, detects the real
file type from the first bytes, and flags anomalies: empty files, extensions that do not match the content,
programs under another name, and duplicates. It writes reports for the examiner and for the client, and records
every action in a hash-chained audit log. Its findings are **signals, not verdicts**: each one says what it shows
and what it does not prove. A file without findings is not proven authentic, and a finding does not show who
changed a file, when, or why. This page covers the five common tasks. The full guide is [usage.md](usage.md), and
every option is in [usage-cli.md](usage-cli.md).
<!-- /forge:domain -->

```mermaid
flowchart LR
    E[/"Evidence<br/>file, folder or list"/] --> S["1 · scan"]
    E --> SC["2 · scan --case-dir"]
    S --> O[("rakvor-out/<br/>logs + reports")]
    SC --> C[("Case folder<br/>registry + case log + runs")]
    O --> VL["3 · verify-log"]
    C --> VC["4 · verify-case"]
    O -. "offline run" .-> TS["5 · timestamp"]
    TS --> VL
```

## Two ways to use it

| Mode | Program | When to use it |
| --- | --- | --- |
| Desktop app (GUI) | `rv-hashinv-gui.exe` (Start menu: *RV HashInv*) | Windows 10/11. You pick the evidence and the options in one window, then press **Start review**. |
| Command line (CLI) | `rv-hashinv.exe` | Scripts, batches, and the verification commands (`verify-log`, `verify-case`, `timestamp`). |

Both use the same engine. With the same evidence and options they give the same hashes and findings, and both
write the same files.

## Desktop app: what each button does

Nothing is written to disk until you press **Start review**. Each change you make before that is kept in memory,
then written to the run's audit log as a `ui_*` entry when the run starts.

| Button or box | What it does | What it writes |
| --- | --- | --- |
| **Add files…** | Opens the Windows file picker and adds the chosen files to the evidence list. | `ui_input_added` (one per file) |
| **Add folder…** | Adds a whole folder. | `ui_input_added` |
| **Add path** | Adds the path typed in the box next to it (pressing Enter does the same). | `ui_input_added` |
| Drag and drop | Files or folders dropped onto the window are added to the evidence list, as with **Add files…**. | `ui_input_added` |
| **x** (next to an entry) | Removes that entry from the evidence list. | `ui_input_removed` |
| **Include subfolders** | On by default: the folders are read with their subfolders. | `ui_recursive_changed` |
| **Browse…** next to **Case folder** | Chooses the shared case folder. The output folder then becomes `<case>/runs/rv-hashinv/<RUN-ID>` and you can no longer edit it. | `ui_case_dir_changed` |
| **Browse…** next to **Output folder** | Chooses where `logs/` and `reports/` are written (default `rakvor-out`). | Nothing until the run: the folder used is recorded in `environment.json` |
| **Trusted timestamp**: **Request it (sends only a hash to the server below)** (tick box) and **TSA address** | On by default. Asks the RFC 3161 authority at that address to timestamp the audit log. | `ui_timestamp_changed` |
| **Browse…** next to **Signing certificate (.p12/.pfx)** | Chooses your certificate. Each PDF report is then signed with it. Type the **Certificate password** in the field below it. The password is kept in memory only and is never logged. | `ui_signing_certificate_changed` (the path only) |
| **Start review** | Starts the run with the settings shown. | `ui_start_clicked`, then the whole run (see [Where the outputs go](#where-the-outputs-go)) |
| **Cancel** | Stops after the file being read and writes partial reports. | `item_cancelled`, `run_cancelled` |
| **Open report** | Opens the statistics report (`statistics.<LANG>.html`) of the finished run. | Nothing |
| **Open log folder** | Opens the run's `logs/<RUN-ID>` folder. | Nothing |
| **Examiner** and **Case ID** (text fields) | The examiner's name (default: your Windows user) and an optional case reference. | Nothing until the run: the examiner is written in every audit entry and report, the case ID on the reports |
| **Evidence IDs** (result panel) | After a run in a case folder, lists each item's evidence id (E0001…) and its status. Read-only. | Nothing |
| **Warnings** (result panel) | Lists the errors met during the run. Read-only. | Nothing here: the run logs each error as `item_error` |

The timestamp is eIDAS-qualified only if the TSA address is that of a qualified trust service provider (QTSP) on an EU
trusted list; the default address (DigiCert) is not one.

The selectors (hash algorithms, report language, interface language, custody form) are recorded too:
`ui_hash_selection_changed`, `ui_language_changed`, `ui_interface_language_changed` and `ui_jurisdiction_changed`.

## In-app help

**How to use** opens the help. Select **Close** or press Escape to return to the form. Select **Open the guide** to open the installed quick guide.

<!-- help:begin (generated from i18n help data: do not edit by hand) -->

### RV HashInv

Inventory files and folders by computing hashes, identifying file types from their bytes, and reporting anomalies such as extension mismatches. In a case folder, the app registers hashed items and flags a registered path if its newly computed hashes differ from the recorded hashes.

1. Add files or folders using the Windows pickers, by typing a path and pressing Enter or Add path, or by dropping files onto the window.
2. To work in a case, fill in Case folder. Enter a Case ID to create a case. In an existing case, leaving the input list empty reviews the registered paths.
3. Select one or two hash algorithms, then check the report language, output folder, examiner and case reference.
4. Choose the custody form and timestamp settings. To request PDF signing, select a PKCS#12 file and provide its password if it has one.
5. Click Start review. Follow the progress and read the statistics report and the warnings. Cancel requests a stop and the app writes partial reports if it completes the output stage.

| Field (as shown) | What it means | Required? | What to enter | Invalid when |
| --- | --- | --- | --- | --- |
| **Interface language** | Changes window labels and help independently of the report language. | Optional (default: English) | Choose English, Español or Français. | - |
| **1. Evidence** | Files and folders to review. A case run with an empty list uses the paths already in the registry. | Required | Add files or folders to the list, or supply a case folder. | Without a case folder, an empty list disables Start review. An empty case registry still needs at least one input. An inaccessible or unsupported path fails when the app collects the inputs. |
| **Add files…** | Adds selected files to the evidence list. | Button | On Windows, choose one or more files in the picker. | - |
| **Add folder…** | Adds a selected folder to the evidence list. | Button | On Windows, choose a folder in the picker. | - |
| **…or type / paste a path and press Enter** | Takes a typed or pasted file or folder path. | Optional (default: Empty) | Enter one path, then press Enter or click Add path. | - |
| **Add path** | Adds the path in the text box to the evidence list. | Button | Click after entering a path. Blank input has no effect. | - |
| **x** | Removes one entry from the list without deleting the file or folder. | Button | Click x next to the entry. | - |
| **Include subfolders** | Includes nested folders when collecting files from an input folder. | Optional (default: Ticked) | Tick to include subfolders. Clear to collect only files directly in the folder. | - |
| **Case folder** | Uses a case folder for the run and locks the output location. RV Hub can prefill it. | Optional (default: Empty) | Type a folder path and leave the field to apply it, or use Browse on Windows. A new case also needs a Case ID. | A new case needs a Case ID. An existing case with an invalid log, registry, or conflicting Case ID is rejected. |
| **Browse…** | Opens the picker for the case folder. | Button | On Windows, select a folder. | - |
| **2. Hash algorithms (choose 1 or 2)** | Sets the hashes to compute per file. A case run may add or substitute an algorithm to compare with registered hashes. | Required | Select one or two. sha256 is selected initially. | The last selected box cannot be cleared. With two selected, the other boxes are disabled. |
| **md5** | Computes the md5 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha1** | Computes the sha1 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha256** | Computes the sha256 hash for each file. | Optional (default: Ticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha512** | Computes the sha512 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **sha3-256** | Computes the sha3-256 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **blake3** | Computes the blake3 hash for each file. | Optional (default: Unticked) | Tick or clear within the one- or two-algorithm limit. | - |
| **Report language** | Selects the languages of the statistics, technical reviews and summaries. The custody form follows the jurisdiction. | Optional (default: The interface language) | Choose English, Español, Français or All three (EN + ES + FR). | - |
| **Output folder** | Sets where the run writes its logs and reports. With a case folder, the app fills and locks this field. | Required | Without a case, enter or browse to a writable folder. The initial value is rakvor-out. | Without a case, an empty path disables Start review. A folder inside an evidence folder is refused before anything is written. An unwritable path fails during the run. |
| **Browse…** | Opens the picker for the output folder of a standalone run. | Button | On Windows, select a folder. The button is hidden when a case folder is set. | - |
| **Examiner** | Names the examiner in the audit log and reports. | Optional (default: Operating-system user) | Enter a name. Clearing it restores the operating-system user for the run. | - |
| **Case ID** | Adds the case reference to the reports. For a new case it is saved in case.json. | Optional (default: Empty (needed only to create a case)) | Enter an ID when creating a case. An existing case supplies its stored ID and rejects a different one. | A new case is refused without an ID. An existing case is refused if the supplied ID differs from the saved one. |
| **Custody form** | Selects the custody form. Colombia produces Spanish and English. France produces French and English. An existing case uses its saved jurisdiction. | Optional (default: Colombia (Fiscalía)) | Choose Colombia (Fiscalía) or France (scellé). | - |
| **Trusted timestamp** | Contacts the server at the TSA address and requests an RFC 3161 timestamp for the audit chain head (only a hash is sent), after the per-item reports, before the statistics report. | Optional (default: Ticked) | Tick to request a timestamp. Clear to skip the request. | - |
| **TSA address** | Sets the address for the timestamp request. A failed request leaves the timestamp pending and the run can continue. | Optional (default: http://timestamp.digicert.com) | Enter the HTTP or HTTPS address of a timestamping authority. While timestamping is ticked, an empty address disables Start review; an unsupported scheme leaves the timestamp pending. The field is editable when timestamping is enabled. | - |
| **Signing certificate (.p12/.pfx)** | Supplies a PKCS#12 file for signing the generated PDFs. The file must contain an RSA private key. | Optional (default: Empty (unsigned PDFs)) | Enter the file path or use Browse on Windows. The app rejects a path that does not point to a file. | - |
| **Browse…** | Opens the picker for a PKCS#12 signing file. | Button | On Windows, select a .p12 or .pfx file. | - |
| **Certificate password** | Unlocks the PKCS#12 file. The password stays in memory and is never logged. | Optional (default: Empty) | Enter the file's password if it has one. The run fails if the file cannot be opened. | - |
| **Start review** | Starts the review. The evidence and run settings are locked while it runs. | Button | Click once there is a case folder or both an evidence entry and a nonblank output folder. Further validation takes place after clicking. | - |
| **Cancel** | Requests a stop between files or chunks during hashing. If the output stage succeeds, the app writes partial reports from the available results. | Button | Click while the run is in progress. | - |
| **Evidence IDs** | Shows the case evidence IDs and the recorded status for the listed items. | Optional (default: Expanded) | Click the heading to expand or collapse it when case results are available. | - |
| **Open report** | Opens the HTML statistics report for the first selected report language. | Button | Click when a completed or cancelled run shows its results. | - |
| **Open log folder** | Opens the run's log folder. | Button | Click when a completed or cancelled run shows its results. | - |
| **Warnings** | Lists warnings from the run, including a failed timestamp request. | Optional (default: Expanded) | Click the heading to collapse or expand the list when warnings are present. | - |

What it writes and shows:

- Without a case, &lt;OUT&gt;/logs/&lt;RUN-ID&gt;/ holds audit.jsonl, audit.log, hashes.csv and environment.json. &lt;OUT&gt;/reports/&lt;RUN-ID&gt;/ holds statistics.json and statistics.&lt;LANG&gt;.html and statistics.&lt;LANG&gt;.pdf. Each processed item has an items/&lt;INDEX&gt;-&lt;FILENAME&gt;/ subfolder with technical.json, summary.json, custody.json and the corresponding .&lt;LANG&gt;.html and .&lt;LANG&gt;.pdf files. Statistics, technical reviews and summaries use the selected report languages. Custody forms use the jurisdiction's languages.
- With a case, those files go into logs/ and reports/ under &lt;CASE&gt;/runs/rv-hashinv/&lt;RUN-ID&gt;/. The case holds case.json and case-log.jsonl. Registering items writes evidence/registry.json and evidence/registry.csv.
- If the RFC 3161 timestamp succeeds, timestamp-&lt;SEQ&gt;.tsr and timestamp-&lt;SEQ&gt;.json are written in the log folder. The sequence number is padded to at least five digits. If the request fails, the app records the timestamp as pending and shows a warning.
- The window shows progress, timing, file and error counts, findings by severity, case evidence IDs when available, and warnings. Help actions join the GUI actions queued for the next run's audit preamble.

The app reads evidence files without modifying them. Findings describe observations about the bytes read and the hashes compared. When audit verification succeeds, it found no edited, deleted or reordered entry. Detecting truncation or a full rewrite requires an outside anchor.
<!-- help:end -->

## Task 1: Scan a file or a folder

1. Check the build once on this PC: `rv-hashinv self-test` must print `PASS` for every algorithm (exit code 0).
2. Run the scan on a verified copy of the evidence, never on the original media. Leave out `--no-timestamp` when the
   PC can reach the TSA: the run then also obtains the timestamp (`timestamp: ok …`).

   ```powershell
   rv-hashinv scan -i D:\evidence -r --hash sha256,md5 --lang es --case CASE-2026-014 --actor "Ana Ruiz" --no-timestamp
   ```

3. Read the summary. On the sample evidence, offline (`--no-timestamp`), the command above prints:

   ```text
   DONE  run 20261125T201247Z-464fbc
     items: 3  bytes: 234  errors: 0  elapsed: 0.1 s
     findings: high 0, medium 1, low 0, info 2
     timestamp: off
     report: rakvor-out\reports\20261125T201247Z-464fbc\statistics.es.html
     logs:   rakvor-out\logs\20261125T201247Z-464fbc
   ```

4. Open the `report:` file. Then, for each item, open `technical.<LANG>.html` (for the examiner) or
   `summary.<LANG>.html` (for the client).

**What it writes:** `rakvor-out/logs/<RUN-ID>/` (audit log, `hashes.csv`, `environment.json`) and
`rakvor-out/reports/<RUN-ID>/` (statistics report, and per item a technical review, a summary and a custody form).

**How to read the result:** `DONE` with exit code 0 means no high-severity finding. `DONE (high-severity findings)`
with exit code 3 is a normal outcome for evidence, not an error: open the items whose status is `problem`. Each
finding states what it shows and what it does not prove. `timestamp: pending` means that the authority could not be
reached (see Task 5).

<!-- forge:domain -->
Scan options:

| Option | What it sets |
| --- | --- |
| `--input` (`-i`) | A file or folder to review. Repeat it for several. |
| `--input-list` (`-L`) | A text file with one path per line. |
| `--recursive` (`-r`) | Also read subfolders. |
| `--hash` (`-H`) | One or two of md5, sha1, sha256, sha512, sha3-256, blake3 (default sha256). |
| `--out` (`-o`) | Output folder (default `rakvor-out`). A folder inside an evidence folder is refused before anything is written. |
| `--lang` (`-l`) | Report language: en, es, fr or all. |
| `--actor` (`-a`) | Examiner name in the audit log and the reports. |
| `--case` (`-c`) | Case identifier printed on the reports. |
| `--progress` (`-p`) | bar, jsonl (one JSON event per line) or none. |
| `--jurisdiction` (`-j`) | Custody form: co (Colombia) or fr (France). |
| `--tsa-url` | RFC 3161 authority (default `http://timestamp.digicert.com`). |
| `--no-timestamp` | No timestamp request (offline labs). |
| `--sign-cert` | Your `.p12`/`.pfx` certificate: each PDF report is signed with it. |
| `--sign-pass-env` | The environment variable that holds its password (default `RV_SIGN_PASSWORD`). |
| `--case-dir` | The shared case folder (Task 2). |
| `--evidence` (`-E`) | Registered evidence ids to examine again (Task 2). |
<!-- /forge:domain -->

## Task 2: Scan into a case folder

<!-- forge:domain -->
1. Choose one folder for the case, on the case volume, for example `D:\cases\CASE-2026-014`.
2. Run the intake. The first run creates the case, so give `--case` and `--jurisdiction`:

   ```powershell
   rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --case CASE-2026-014 --jurisdiction co -i E:\export -r
   ```

3. Read the last line of the summary:

   ```text
     case:   CASE-2026-014 (intake) registered 3 (new 3), verified 0, mismatched 0, not in registry 0
   ```

4. Later, to examine some registered items again, give their ids:
   `rv-hashinv scan --case-dir D:\cases\CASE-2026-014 --evidence E0001,E0002`.

**What it writes:** `case.json` (only once, at creation), `case-log.jsonl`, `evidence/registry.json` and `.csv`
(ids `E0001`, `E0002`, …), and the run under `runs/rv-hashinv/<RUN-ID>/logs` and `/reports`.

**How to read the result:** `new` counts the files registered for the first time. A file at a registered path whose
content changed gets a new id and the finding `REGISTRY_PATH_CONTENT_CHANGED`. Exit code 3 before anything is read
means that the case folder failed verification: nothing was written to it (run Task 4). Exit code 2 means a usage
error, for example a folder that belongs to another case.
<!-- /forge:domain -->

## Task 3: Verify a run's audit log

1. Point `verify-log` at the run's log folder (or at the `audit.jsonl` in it):

   ```powershell
   rv-hashinv verify-log rakvor-out\logs\20261125T201247Z-464fbc
   ```

2. Read the output:

   ```text
   OK  19 entries, chain intact: rakvor-out\logs\20261125T201247Z-464fbc\audit.jsonl
       truncation not detectable without a timestamp or case record
       outputs: 38 verified of 38 recorded (md5, sha256)
   ```

3. If the run has a timestamp, add `--tsa-ca <TSA roots.pem>` to also check the TSA certificate chain against the
   TSA's own root certificates.

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means verification found no edited, deleted or reordered entry.
The timestamp tokens and output files that verification checked match the recorded values. `BROKEN` (exit code 3)
lists one problem per line. The `truncation` line indicates how far the log is covered. Detecting truncation or
a full rewrite requires an outside anchor, such as a separately retained digest. Revocation of the TSA
certificate is never checked.

## Task 4: Verify a whole case

1. Run `verify-case` on the folder that holds `case.json`:

   ```powershell
   rv-hashinv verify-case D:\cases\CASE-2026-014 --rehash
   ```

2. Read the output:

   ```text
   OK  case CASE-2026-014: 4 case-log entries, 3 registered items, 1 runs verified: D:\cases\CASE-2026-014
       outputs: 38 verified of 38 recorded by the runs' audit logs
       re-hashed 3 of 3 registered items: 3 match the registry
       final case-log entry: #4 9f2c…
       note: a case whose logs were all rewritten, or cut at the end with their run folders, cannot be told from an original: compare the final hash with a copy kept elsewhere
   ```

**What it writes:** nothing. It only reads.

**How to read the result:** `OK` (exit code 0) means that the case log, the registry, every run's audit log and
the runs' recorded outputs are intact. Warnings (for example a run still in progress) are printed but do not fail
the check. `--rehash` reads each registered file again; a file that is not reachable from this PC is a warning. A file
that differs from the registry is a problem. A run folder that the case log does not announce, or a finished run whose end
is missing there, is a problem too. Items registered on a network path are named, not opened, unless you add
`--allow-network-paths`: whoever made the case wrote that path. Add
`--tsa-ca <CA bundle>` to check who issued the timestamps too; without it, that is a warning. `BROKEN` (exit code 3) lists each failed check. Exit code 1 means that
the folder is not a case folder (no `case.json`).

## Task 5: Add the timestamp after offline work

1. Offline, run the scan as usual, or with `--no-timestamp` (or `RV_NO_TIMESTAMP=1`) so that no request is sent.
   Without `--no-timestamp`, the summary shows `timestamp: pending`.
2. Once the network is back, timestamp the run's log folder:

   ```powershell
   rv-hashinv timestamp rakvor-out\logs\20261125T181941Z-86dd6e
   ```

3. Read the result: `OK  timestamp 2026-11-25T18:20:10Z by <TSA> covers entry #20`. Use `--tsa-url` to choose
   another authority, and `--actor` to name the examiner in the new audit entry.
4. Run Task 3 on the same folder. It now shows the timestamp line and `TSA signature valid`.

**What it writes:** `timestamp-<SEQ>.tsr` (the RFC 3161 token) and `timestamp-<SEQ>.json` in the log folder, and
the `timestamp_obtained` entry in `audit.jsonl`.

**How to read the result:** exit code 0 means that the timestamp was obtained and logged. Exit code 1 means that the
authority could not be reached; nothing changed, so try again later. Exit code 3 means that the log is missing or
broken; no timestamp is added to a log whose chain is broken. The timestamp proves when the log existed, not that the evidence is
authentic.

## Other commands

| Command | What it does |
| --- | --- |
| `rv-hashinv self-test` | Checks every hash algorithm against published test values. |
| `rv-hashinv update-check` | Tells you whether a newer release is published. It only notifies: nothing is downloaded. `RV_NO_UPDATE_CHECK=1` turns it off. |
| `rv-hashinv describe --json` | Prints the tool's description for RV Hub. It reads and writes nothing. |

## Exit codes

| Code | Meaning | Returned by |
| --- | --- | --- |
| 0 | Completed; no high-severity finding (verification commands: everything checked is intact). | every command |
| 1 | Runtime error: input not found, output not writable, case log locked, TSA unreachable (`timestamp` only; `scan` shows `timestamp: pending` and goes on), not a case folder, a failed self-test, or an update check that could not be made. | `scan`, `verify-log`, `verify-case`, `timestamp`, `self-test`, `update-check` |
| 2 | Usage error: unknown option, bad value, more than two algorithms, case folder of another case. | every command (unknown option); `scan` |
| 3 | At least one high-severity finding, a broken or truncated log, a failed case check, or (for `update-check`) a newer release. | `scan`, `verify-log`, `verify-case`, `timestamp`, `update-check` |
| 130 | Cancelled with Ctrl+C: partial reports are written and the cancellation is in the audit log. | `scan` |

## Where the outputs go

```mermaid
flowchart TB
    OUT["--out (default rakvor-out)"] --> L["logs/&lt;RUN-ID&gt;/<br/>audit.jsonl · audit.log · hashes.csv<br/>environment.json · timestamp-SEQ.tsr/.json"]
    OUT --> R["reports/&lt;RUN-ID&gt;/<br/>statistics.json/.LANG.html/.LANG.pdf"]
    R --> I["items/NNNNN-name/<br/>technical · summary · custody"]
    CASE["--case-dir CASE"] --> CJ["case.json · case-log.jsonl"]
    CASE --> EV["evidence/registry.json · registry.csv"]
    CASE --> RUN["runs/rv-hashinv/&lt;RUN-ID&gt;/<br/>logs/ + reports/"]
```

Without `--case-dir`, each run creates `logs/<RUN-ID>/` and `reports/<RUN-ID>/` under `--out` (default
`.\rakvor-out`, relative to the current folder). With `--case-dir`, they go to `<CASE>/runs/rv-hashinv/<RUN-ID>/`.
Keep the log folder with the reports: it is the proof of what was done.
