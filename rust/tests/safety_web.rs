//! Checks the policy against the expectations shared with the Go engine.
use std::fmt::Write;
use tsqr::{Outcome, apply, oxc_host, tsrs_host};

fn path(name: &str) -> String {
    let root = env!("CARGO_MANIFEST_DIR").trim_end_matches("/rust");
    format!("{root}/testdata/safety-web/{name}")
}

fn check(name: &str, src: &str, outcome: &Outcome) {
    let mut got = String::new();
    for f in &outcome.findings {
        let line = src[..f.span.start].matches('\n').count() + 1;
        let mut action = if f.fix.is_empty() { "" } else { " fix" }.to_string();
        for s in &f.suggestions {
            action += &format!("\n    {}{}", s.title, if s.preferred { " *" } else { "" });
        }
        if let Some(reason) = &f.withheld {
            action += &format!("\n    withheld: {reason}");
        }
        writeln!(got, "{line} {} {}{action}", f.rule, f.confidence).unwrap();
    }
    writeln!(got, "skipped {}", outcome.skipped).unwrap();
    assert_eq!(got, std::fs::read_to_string(path(name)).unwrap());
}

#[test]
fn policy() {
    let file = path("input.ts");
    let src = std::fs::read_to_string(&file).unwrap();
    let outcome = oxc_host::scan(&safety_web::engine(), &file, &src).unwrap();
    check("syntax.txt", &src, &outcome);

    let program = tsrs_host::open(None, std::slice::from_ref(&file), 1).unwrap();
    tsrs_host::scan(
        &safety_web::engine(),
        program,
        std::slice::from_ref(&file),
        |_, _, outcome| {
            let outcome = outcome.unwrap();
            check("typed.txt", &src, &outcome);
            let fixed = apply(&file, &src, tsqr::fixes(&outcome.findings, true)).unwrap();
            assert_eq!(fixed, std::fs::read_to_string(path("fixed.txt")).unwrap());
        },
    );
}
