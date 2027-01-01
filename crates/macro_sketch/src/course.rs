//! Keeps the project on course: one page that says what is being asked, and a list of everything
//! that was given to the people, so that nothing is slipped in unseen.

use crate::life::{Temper, Without, DEED_NAMES};

const MOST_LINES: usize = 80;
const FIELDS: [&str; 5] = ["**Goal:**", "**Level:**", "**Question:**", "**Round:**", "**Stop when:**"];

fn read(name: &str) -> String {
    let path = format!("{}/../../{name}", env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{name} is missing: {e}"))
}

/// What is wrong with the page that says where we are.
fn off_course(plan: &str) -> Vec<String> {
    let mut wrong = Vec::new();
    let lines = plan.lines().count();
    if lines > MOST_LINES {
        wrong.push(format!("plan.md has {lines} lines. It is one page: move the past to HISTORY.md"));
    }
    for field in FIELDS {
        let said = plan.lines().find_map(|l| l.strip_prefix(field)).map_or("", str::trim);
        if said.is_empty() {
            wrong.push(format!("plan.md does not say: {field}"));
        } else if field == "**Round:**" && !["1 of 2", "2 of 2"].contains(&said) {
            wrong.push(format!("round {said}: at most two rounds on one question"));
        }
    }
    wrong
}

/// Names of what is given that the list does not mention.
fn not_listed(given: &str, names: &[String]) -> Vec<String> {
    names.iter().filter(|n| !given.contains(&format!("`{n}`"))).cloned().collect()
}

#[test]
fn we_are_on_course() {
    let wrong = off_course(&read("plan.md"));
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn everything_given_is_listed() {
    let parts = Without::ALL.iter().skip(1).map(|w| format!("{w:?}"));
    let names: Vec<String> = DEED_NAMES.iter().chain(&Temper::NAMES).map(|n| n.to_string()).chain(parts).collect();
    let given = read("GIVEN.md");
    let given = given.split("## What we gave").nth(1).expect("GIVEN.md has no list of what we gave");
    let missing = not_listed(given, &names);
    assert!(missing.is_empty(), "given to the people, but not listed in GIVEN.md: {missing:?}");
}

#[test]
fn the_guard_notices() {
    let good = FIELDS.map(|f| if f == "**Round:**" { format!("{f} 2 of 2") } else { format!("{f} x") }).join("\n");
    assert!(off_course(&good).is_empty());
    assert_eq!(off_course(&good.replace("2 of 2", "3 of 2")).len(), 1);
    assert_eq!(off_course(&good.replace("**Question:** x", "**Question:**")).len(), 1);
    assert_eq!(off_course(&(good + &"\n".repeat(90))).len(), 1);
    assert_eq!(not_listed("`WORK`", &["WORK".into(), "OBEY".into()]), ["OBEY"]);
}
