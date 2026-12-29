use log_summary::{find_level, normalize, summarize, Level};

const LOG: &str = "\
2026-01-01 10:00:00 INFO Server started
2026-01-01 10:00:01 [ERROR] User 12 not found
2026-01-01 10:00:02 [ERROR] User 99 not found
2026-01-01 10:00:03 WARN: Disk is 90% full
2026-01-01 10:00:04 FATAL - Out of memory
2026-01-01 10:00:05 DEBUG cache hit
    at line 10
";

#[test]
fn counts_each_level() {
    let summary = summarize(LOG.as_bytes()).unwrap();
    assert_eq!(summary.lines, 7);
    assert_eq!(summary.errors, 3);
    assert_eq!(summary.warnings, 1);
    assert_eq!(summary.infos, 1);
    assert_eq!(summary.debugs, 1);
    assert_eq!(summary.other, 1);
}

#[test]
fn groups_errors_that_differ_only_by_number() {
    let summary = summarize(LOG.as_bytes()).unwrap();
    assert_eq!(
        summary.top_errors(5),
        vec![("User # not found", 2), ("Out of memory", 1)]
    );
    assert_eq!(summary.top_errors(1).len(), 1);
}

#[test]
fn finds_whole_words_only() {
    assert_eq!(find_level("no errors here, information only"), None);
    assert_eq!(find_level("error"), Some((Level::Error, "")));
    assert_eq!(find_level("warning: hot"), Some((Level::Warning, ": hot")));
}

#[test]
fn replaces_numbers() {
    assert_eq!(normalize("] took 1500 ms on port 80"), "took # ms on port #");
}

#[test]
fn handles_empty_and_invalid_input() {
    assert_eq!(summarize(&b""[..]).unwrap().lines, 0);
    assert_eq!(summarize(&b"ERROR \xff bad\n"[..]).unwrap().errors, 1);
}
