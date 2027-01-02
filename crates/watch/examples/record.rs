//! Writes down a whole run, exactly as the experiments have it, to be opened in the viewer.
//!
//! cargo run --release -p watch --example record -- 7003 1500 world-7003.rec [luck] [who] [varied]
//!
//! `who` is a name as in the experiments (Full, Alone, NoTelling, ...). Nature is the kinder one
//! (`--ideal`) unless the last word is `varied`. About 10 to 25 KB per moment; `gzip` makes it much
//! smaller, and the viewer opens that as well.

use std::io::Write;
use watch::{Watching, WHO};

fn main() -> std::io::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let number = |k: usize, otherwise: u64| args.get(k).and_then(|v| v.parse().ok()).unwrap_or(otherwise);
    let (seed, moments, luck) = (number(0, 7003), number(1, 1500), number(3, 0));
    let path = args.get(2).cloned().unwrap_or_else(|| format!("world-{seed}.rec"));
    let arm = args.get(4).map_or(WHO[0], |n| *WHO.iter().find(|a| format!("{a:?}") == *n).expect("nobody is called that"));
    let mut w = Watching::settle(seed, luck, arm, !args.iter().any(|a| a == "varied"));
    let mut out = std::io::BufWriter::new(std::fs::File::create(&path)?);
    out.write_all(b"AWW1")?;
    out.write_all(&(seed as u32).to_le_bytes())?;
    for v in w.life.land.grows.iter().flatten() {
        out.write_all(&v.to_le_bytes())?;
    }
    for k in 0..=moments {
        if k > 0 {
            w.moment();
        }
        out.write_all(&(w.seen.len() as u32).to_le_bytes())?;
        for v in &w.seen {
            out.write_all(&v.to_le_bytes())?;
        }
    }
    println!("{path}: world {seed}, {moments} moments, {} people at the end", w.life.land.living().count());
    Ok(())
}
