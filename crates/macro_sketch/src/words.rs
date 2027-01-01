//! Says in plain words what people do.

use macro_sketch::customs::Custom;
use crate::life::{ANYBODY, GIVE, MAKE, MOVE, SAW_TAKING, TAKE, TRY, WATCH, WAS_GIVEN, WAS_TAKEN_FROM, WHOM_IT_HIT, WHO_DID_IT, WORK, COME_ALONG, WAYS_TO_ACT};

pub fn situation(s: u8) -> String {
    let what = match usize::from(s / 2) {
        WAS_GIVEN => "when given something",
        WAS_TAKEN_FROM => "when something was taken from them",
        SAW_TAKING => "when they saw someone take from another",
        _ => "when nothing special happened",
    };
    format!("{what}{}", if s % 2 == 1 { " and they are hungry" } else { "" })
}

pub fn deed(what: u16) -> String {
    let (deed, role) = (what as usize / 4, what as usize % 4);
    let whom = match role {
        ANYBODY => "someone",
        WHO_DID_IT => "the one who did it",
        WHOM_IT_HIT => "the one it was taken from",
        _ => "someone hungry",
    };
    debug_assert!((what as usize) < WAYS_TO_ACT);
    match deed {
        WORK => "work".into(),
        COME_ALONG => format!("go along with {whom}"),
        TRY => "try something".into(),
        WATCH => format!("watch {whom}"),
        TAKE => format!("take from {whom}"),
        GIVE => format!("give to {whom}"),
        MOVE => "move away".into(),
        MAKE => "make a thing".into(),
        _ => "?".into(),
    }
}

pub fn custom(c: &Custom) -> String {
    let part = |v: f32| format!("{:.0}%", 100.0 * v);
    format!("{}, they {}: {} then {} of the time at place {}, but {} then {} at place {}",
        situation(c.situation), deed(c.what), part(c.most.1), part(c.most.2), c.most.0 + 1,
        part(c.least.1), part(c.least.2), c.least.0 + 1)
}
