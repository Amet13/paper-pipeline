use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn shipout(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_shipout"))
        .args(args)
        .output()
        .unwrap()
}

fn example() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/paper")
}

fn scratch(name: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("shipout-test-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&p);
    fs::create_dir_all(&p).unwrap();
    p
}

fn stdout(o: &Output) -> String {
    String::from_utf8_lossy(&o.stdout).into_owned()
}

#[test]
fn flatten_inlines_and_strips() {
    let main = example().join("main.tex");
    let out = shipout(&["flatten", main.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(0));
    let t = stdout(&out);
    assert!(t.contains("Intro text. 50\\% of runs agree.%"), "{t}");
    assert!(t.contains("\\clearpage\n\\section{Method}"), "{t}");
    assert!(
        !t.contains("private note") && !t.contains("TODO") && !t.contains("our repo"),
        "{t}"
    );
    assert!(!t.contains("\\input{sections/intro}"), "{t}");
}

#[test]
fn check_camera_ready_finds_no_identity() {
    let main = example().join("main.tex");
    let out = shipout(&["check", main.to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let t = stdout(&out);
    assert!(t.contains("main.tex:3  todo-marker"), "{t}");
    assert!(t.contains("main.tex:11  leftover-comment"), "{t}");
    assert!(!t.contains("identity"), "{t}");
}

#[test]
fn check_reports_unused_tex_files() {
    let d = scratch("unused");
    fs::create_dir_all(d.join("old")).unwrap();
    fs::write(d.join("main.tex"), "\\input{a}\n").unwrap();
    fs::write(d.join("a.tex"), "text\n").unwrap();
    fs::write(d.join("old/draft.tex"), "text\n").unwrap();
    let out = shipout(&["check", d.join("main.tex").to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let t = stdout(&out);
    assert!(t.contains("draft.tex:1  unused-file"), "{t}");
    assert!(!t.contains("a.tex"), "{t}");
}

#[test]
fn check_anonymous_finds_identity() {
    let main = example().join("main.tex");
    let out = shipout(&["check", "--anonymous", main.to_str().unwrap()]);
    let t = stdout(&out);
    for rule in ["author-block", "identity-email", "identity-link"] {
        assert!(t.contains(rule), "{rule} missing in:\n{t}");
    }
}

#[test]
fn pack_writes_a_clean_bundle() {
    let main = example().join("main.tex");
    let dir = scratch("pack").join("out");
    let out = shipout(&["pack", main.to_str().unwrap(), "-o", dir.to_str().unwrap()]);
    assert_eq!(
        out.status.code(),
        Some(0),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    for f in ["main.tex", "main.bbl", "figures/plot.pdf"] {
        assert!(dir.join(f).is_file(), "{f} missing");
    }
    assert!(!dir.join("sections").exists());
    assert!(!dir.join("refs.bib").exists());
    let manifest: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(dir.join("shipout-manifest.json")).unwrap())
            .unwrap();
    assert_eq!(manifest["tool"], "shipout");
    let files = manifest["files"].as_array().unwrap();
    assert!(files.iter().any(|f| f["path"] == "main.tex"));
    for f in files {
        assert_eq!(f["sha256"].as_str().unwrap().len(), 64);
    }
    // A second run must not overwrite.
    let again = shipout(&["pack", main.to_str().unwrap(), "-o", dir.to_str().unwrap()]);
    assert_eq!(again.status.code(), Some(2));
}

#[test]
fn missing_files_are_reported_and_paths_cannot_escape() {
    let d = scratch("missing");
    fs::write(
        d.join("main.tex"),
        "\\input{gone}\n\\input{../secret}\n\\includegraphics{nope}\n\\includegraphics{/etc/passwd}\n\\bibliography{refs}\n",
    )
    .unwrap();
    let out = shipout(&["check", d.join("main.tex").to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(1));
    let t = stdout(&out);
    for rule in [
        "missing-input",
        "missing-graphic",
        "absolute-path",
        "missing-bbl",
    ] {
        assert!(t.contains(rule), "{rule} missing in:\n{t}");
    }
    // `../secret` is reported missing, never read.
    assert_eq!(t.matches("missing-input").count(), 2, "{t}");
}

#[test]
fn include_cycle_is_an_error() {
    let d = scratch("cycle");
    fs::write(d.join("main.tex"), "\\input{a}\n").unwrap();
    fs::write(d.join("a.tex"), "\\input{main}\n").unwrap();
    let out = shipout(&["flatten", d.join("main.tex").to_str().unwrap()]);
    assert_eq!(out.status.code(), Some(2));
}

#[test]
fn json_output() {
    let main = example().join("main.tex");
    let out = shipout(&["check", "--json", main.to_str().unwrap()]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v[0]["rule"], "todo-marker");
}

#[test]
fn json_findings_follow_finding_schema_v1() {
    let schema: serde_json::Value =
        serde_json::from_str(include_str!("../docs/schemas/finding-v1.schema.json")).unwrap();
    let main = example().join("main.tex");
    let out = shipout(&["check", "--anonymous", "--json", main.to_str().unwrap()]);
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    let list = v.as_array().unwrap();
    assert_ne!(list.len(), 0);
    for f in list {
        for key in schema["required"].as_array().unwrap() {
            assert!(f.get(key.as_str().unwrap()).is_some(), "missing {key}: {f}");
        }
        assert_eq!(f["tool"], "shipout");
        let sev = f["severity"].as_str().unwrap();
        assert!(["error", "warning", "info"].contains(&sev));
        assert!(f["line"].as_u64().unwrap() >= 1);
        let rule = f["rule"].as_str().unwrap();
        assert!(rule.chars().all(|c| c.is_ascii_lowercase() || c == '-'));
        assert_ne!(f["message"].as_str().unwrap().len(), 0);
        assert_ne!(f["fix_hint"].as_str().unwrap().len(), 0);
        assert!(f["docs_url"].as_str().unwrap().starts_with("https://"));
    }
    let todo = list.iter().find(|f| f["rule"] == "todo-marker").unwrap();
    assert_eq!(todo["severity"], "warning");
}

#[test]
fn venue_flag_checks_style_mode() {
    let d = scratch("venue");
    fs::write(d.join("main.tex"), "\\usepackage{neurips_2025}\n").unwrap();
    let m = d.join("main.tex");
    let m = m.to_str().unwrap();
    let out = shipout(&["check", "--venue", "neurips", m]);
    assert_eq!(out.status.code(), Some(1));
    assert!(
        stdout(&out).contains("main.tex:1  venue-mode"),
        "{}",
        stdout(&out)
    );
    assert!(stdout(&out).contains("\\usepackage[final]{neurips_YYYY}"));
    let out = shipout(&["check", "--venue", "neurips", "--anonymous", m]);
    assert!(!stdout(&out).contains("venue-mode"), "{}", stdout(&out));
    let out = shipout(&["check", "--venue", "cvpr", m]);
    assert!(stdout(&out).contains("venue-style"), "{}", stdout(&out));
}

#[test]
fn action_declares_the_shared_inputs() {
    let text = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("action.yml"),
    )
    .unwrap();
    for input in ["path:", "main:", "json:", "anonymous:"] {
        assert!(text.contains(input), "action.yml misses input {input}");
    }
    assert!(!text.contains("paperlock"));
}

#[test]
fn pack_refuses_when_check_has_errors_unless_forced() {
    let d = scratch("refuse");
    fs::write(
        d.join("main.tex"),
        "\\input{gone}\n\\includegraphics{nope}\n",
    )
    .unwrap();
    let main = d.join("main.tex");
    let out = d.join("out");
    let refused = shipout(&["pack", main.to_str().unwrap(), "-o", out.to_str().unwrap()]);
    assert_eq!(refused.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&refused.stderr).contains("missing-input"));
    assert!(!out.exists(), "nothing may be written when pack refuses");
    let forced = shipout(&[
        "pack",
        main.to_str().unwrap(),
        "-o",
        out.to_str().unwrap(),
        "--force",
    ]);
    assert_eq!(forced.status.code(), Some(1));
    assert!(out.join("shipout-manifest.json").is_file());
}
