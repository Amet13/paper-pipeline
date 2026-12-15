//! The paper pipeline design system (shared/pipeline.shared.css) is carried byte for byte by the
//! sites of paperlock, overfull and proofback. It changes only together with its version line,
//! in all the repositories: update VERSION and HASH here too.

use std::fs;

const VERSION: &str = "v5";
/// FNV-1a 64-bit hash of the file.
const HASH: u64 = 0x3b18_363e_064a_5854;

fn read(name: &str) -> String {
    fs::read_to_string(format!(
        "{}/../../shared/{name}",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap()
}

#[test]
fn shared_design_system_is_unchanged() {
    let css = read("pipeline.shared.css");
    let first = css.lines().next().unwrap();
    assert_eq!(first, format!("/* paper pipeline design system {VERSION}"));
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in css.bytes() {
        h = (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3);
    }
    assert_eq!(
        h, HASH,
        "pipeline.shared.css changed without a new version; change every repository together"
    );
}
