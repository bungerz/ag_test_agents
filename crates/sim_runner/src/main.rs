//! Headless experiment runner, speed benchmark, and First Rule static audit tests.

mod bench;
mod bridge;
mod runner;

use bench::run_speed_bench;
use runner::{reports_to_json, run_layer1_suite, MindKind};
use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut bench_speed = false;
    let mut suite: Option<String> = None;
    let mut worlds: usize = 10;
    let mut json_out: Option<String> = None;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--bench-speed" => bench_speed = true,
            "--suite" => {
                if i + 1 < args.len() {
                    suite = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--worlds" => {
                if i + 1 < args.len() {
                    worlds = args[i + 1].parse().unwrap_or(10);
                    i += 1;
                }
            }
            "--json-out" => {
                if i + 1 < args.len() {
                    json_out = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if bench_speed {
        let res = run_speed_bench(200, 2_000);
        println!("=== SPEED GATE BENCHMARK ===");
        println!("Agents: {} | Ticks: {}", res.agents, res.ticks);
        println!("Elapsed: {:.3} s", res.elapsed_secs);
        println!("Cost per agent-tick: {:.2} us", res.us_per_agent_tick);
        println!(
            "Extrapolated 200 agents x 60,000 ticks (50 gen, 1 core): {:.1} s (limit: 180.0 s)",
            res.extrapolated_50gen_secs
        );
        println!("GATE: {}", if res.pass { "PASS" } else { "FAIL" });
        if !res.pass {
            std::process::exit(1);
        }
    }

    if suite.as_deref() == Some("layer1") {
        let reports = run_layer1_suite(worlds);
        if let Some(path) = json_out {
            fs::write(&path, reports_to_json(&reports)).expect("failed writing json output");
            println!("Wrote JSON report to {}", path);
        }
        print_layer1_summary(&reports);
    }

    if !bench_speed && suite.is_none() {
        eprintln!("Usage: sim_runner [--bench-speed] [--suite layer1 --worlds 10] [--json-out path]");
    }
}

fn print_layer1_summary(reports: &[runner::WorldRunReport]) {
    println!("=== LAYER 1 MULTI-WORLD RESULTS ({} runs) ===", reports.len());
    println!(
        "{:<17} {:<13} {:>7} {:>6} {:>6} {:>6} {:>7} {:>7} {:>7} {:>6} {:>6} {:>5} {:>5} {:>5}",
        "preset", "mind", "surv_t", "y1%", "y2%", "y3%", "w1_th", "w2_th", "ideas", "chnk", "mdep", "eats", "fire", "shlt"
    );
    for r in reports {
        println!(
            "{:<17} {:<13} {:>7.1} {:>5.0}% {:>5.0}% {:>5.0}% {:>7.3} {:>7.3} {:>7.1} {:>6.1} {:>6} {:>5} {:>5} {:>5}",
            r.preset,
            r.mind,
            r.mean_survival_ticks,
            r.survival_rate_y1 * 100.0,
            r.survival_rate_y2 * 100.0,
            r.survival_rate_y3 * 100.0,
            r.winter_y1_mean_warmth,
            r.winter_y2_mean_warmth,
            r.mean_ideas,
            r.mean_chunks,
            r.max_chunk_depth,
            r.total_eats,
            r.total_fire_starts,
            r.total_shelter_placements,
        );
    }

    println!("\n=== AGGREGATE BY MIND ===");
    for kind in [MindKind::GrowingIdea, MindKind::SimpleReflex, MindKind::Random] {
        let subset: Vec<_> = reports.iter().filter(|r| r.mind == kind.name()).collect();
        if subset.is_empty() {
            continue;
        }
        let n = subset.len() as f32;
        let mean_surv: f32 = subset.iter().map(|r| r.mean_survival_ticks).sum::<f32>() / n;
        let y1: f32 = subset.iter().map(|r| r.survival_rate_y1).sum::<f32>() / n;
        let y2: f32 = subset.iter().map(|r| r.survival_rate_y2).sum::<f32>() / n;
        let y3: f32 = subset.iter().map(|r| r.survival_rate_y3).sum::<f32>() / n;
        let w1_t: f32 = subset.iter().map(|r| r.winter_y1_mean_warmth).sum::<f32>() / n;
        let w2_t: f32 = subset.iter().map(|r| r.winter_y2_mean_warmth).sum::<f32>() / n;
        let w1_d: f32 = subset
            .iter()
            .map(|r| r.winter_y1_cold_dmg_per_agent_tick)
            .sum::<f32>()
            / n;
        let w2_d: f32 = subset
            .iter()
            .map(|r| r.winter_y2_cold_dmg_per_agent_tick)
            .sum::<f32>()
            / n;
        let chunks: f32 = subset.iter().map(|r| r.mean_chunks).sum::<f32>() / n;
        let worlds_with_pos_chunks = subset.iter().filter(|r| r.positive_chunk_agents > 0).count();
        let total_bwd: u64 = subset.iter().map(|r| r.total_backward_chains).sum();
        let total_eats: u64 = subset.iter().map(|r| r.total_eats).sum();
        let total_fire: u64 = subset.iter().map(|r| r.total_fire_starts).sum();
        let total_shape: u64 = subset.iter().map(|r| r.total_shape_events).sum();
        let total_bind: u64 = subset.iter().map(|r| r.total_bind_events).sum();
        let total_shlt: u64 = subset.iter().map(|r| r.total_shelter_placements).sum();
        let total_germ: u64 = subset.iter().map(|r| r.total_germinations).sum();
        let total_forg: u64 = subset.iter().map(|r| r.total_forgotten).sum();
        let ds: usize = subset.iter().map(|r| r.deaths_starvation).sum();
        let dh: usize = subset.iter().map(|r| r.deaths_hypothermia).sum();
        let di: usize = subset.iter().map(|r| r.deaths_injury).sum();
        let doa: usize = subset.iter().map(|r| r.deaths_old_age).sum();
        let ae: usize = subset.iter().map(|r| r.alive_at_end).sum();
        println!(
            "{:<13}: surv={:.1}t | y1={:.1}% y2={:.1}% y3={:.1}% | w1_warmth={:.3} w2_warmth={:.3} w1_dmg={:.5} w2_dmg={:.5} | chunks={:.2} pos_worlds={}/{} bwd={} forg={} | eats={} fire={} shape={} bind={} shlt={} germ={} | deaths[S={} H={} I={} O={} A={}]",
            kind.name(),
            mean_surv,
            y1 * 100.0,
            y2 * 100.0,
            y3 * 100.0,
            w1_t,
            w2_t,
            w1_d,
            w2_d,
            chunks,
            worlds_with_pos_chunks,
            subset.len(),
            total_bwd,
            total_forg,
            total_eats,
            total_fire,
            total_shape,
            total_bind,
            total_shlt,
            total_germ,
            ds,
            dh,
            di,
            doa,
            ae
        );
    }

    // Evaluate pre-committed Layer 1 gates.
    let g_sub: Vec<_> = reports
        .iter()
        .filter(|r| r.mind == MindKind::GrowingIdea.name())
        .collect();
    let r_sub: Vec<_> = reports
        .iter()
        .filter(|r| r.mind == MindKind::SimpleReflex.name())
        .collect();
    let x_sub: Vec<_> = reports
        .iter()
        .filter(|r| r.mind == MindKind::Random.name())
        .collect();
    if !g_sub.is_empty() && !r_sub.is_empty() && !x_sub.is_empty() {
        let gm = g_sub.iter().map(|r| r.mean_survival_ticks).sum::<f32>() / g_sub.len() as f32;
        let rm = r_sub.iter().map(|r| r.mean_survival_ticks).sum::<f32>() / r_sub.len() as f32;
        let xm = x_sub.iter().map(|r| r.mean_survival_ticks).sum::<f32>() / x_sub.len() as f32;
        let gw1 = g_sub.iter().map(|r| r.winter_y1_mean_warmth).sum::<f32>() / g_sub.len() as f32;
        let gw2 = g_sub.iter().map(|r| r.winter_y2_mean_warmth).sum::<f32>() / g_sub.len() as f32;
        let gd1 = g_sub
            .iter()
            .map(|r| r.winter_y1_cold_dmg_per_agent_tick)
            .sum::<f32>()
            / g_sub.len() as f32;
        let gd2 = g_sub
            .iter()
            .map(|r| r.winter_y2_cold_dmg_per_agent_tick)
            .sum::<f32>()
            / g_sub.len() as f32;
        let chunk_worlds = g_sub
            .iter()
            .filter(|r| r.positive_chunk_agents > 0 && r.max_chunk_depth >= 2)
            .count();

        let gate_surv_rand = gm >= xm * 2.0;
        let gate_surv_reflex = gm > rm;
        let gate_winter = gw2 > gw1 || gd2 < gd1;
        let gate_chunks = chunk_worlds * 2 > g_sub.len();

        println!("\n=== PRE-COMMITTED LAYER 1 GATES ===");
        println!(
            "1. Survival >= 2x Random ({:.1} vs {:.1} = {:.2}x): {}",
            gm,
            xm,
            gm / xm.max(1.0),
            if gate_surv_rand { "PASS" } else { "FAIL" }
        );
        println!(
            "2. Survival > SimpleReflex ({:.1} vs {:.1}): {}",
            gm,
            rm,
            if gate_surv_reflex { "PASS" } else { "FAIL" }
        );
        println!(
            "3. Winter Y2 improved vs Y1 (warmth {:.3}->{:.3}, dmg {:.5}->{:.5}): {}",
            gw1,
            gw2,
            gd1,
            gd2,
            if gate_winter { "PASS" } else { "FAIL" }
        );
        println!(
            "4. Positive depth>=2 chunks in majority of worlds ({}/{}): {}",
            chunk_worlds,
            g_sub.len(),
            if gate_chunks { "PASS" } else { "FAIL" }
        );
    }
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::path::Path;

    const FORBIDDEN: &[&str] = &[
        "group_id",
        "tribe",
        "leader",
        "owner",
        "property",
        "trade",
        "currency",
        "reputation",
        "law",
        "vote",
        "recipe",
        "tech_tree",
        "building_type",
        "profession",
    ];

    fn scan_dir(dir: &Path, hits: &mut Vec<String>) {
        let entries = fs::read_dir(dir).expect("failed reading source dir");
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                scan_dir(&path, hits);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = fs::read_to_string(&path).expect("failed reading rs file");
                let lower = text.to_lowercase();
                for &word in FORBIDDEN {
                    if contains_word(&lower, word) {
                        hits.push(format!("{}: forbidden word '{}'", path.display(), word));
                    }
                }
            }
        }
    }

    fn contains_word(haystack: &str, needle: &str) -> bool {
        let bytes = haystack.as_bytes();
        let nb = needle.as_bytes();
        if nb.len() > bytes.len() {
            return false;
        }
        let is_ident = |c: u8| c.is_ascii_alphanumeric() || c == b'_';
        let mut i = 0;
        while i + nb.len() <= bytes.len() {
            if &bytes[i..i + nb.len()] == nb {
                let left_ok = i == 0 || !is_ident(bytes[i - 1]);
                let right_ok = i + nb.len() == bytes.len() || !is_ident(bytes[i + nb.len()]);
                if left_ok && right_ok {
                    return true;
                }
            }
            i += 1;
        }
        false
    }

    #[test]
    fn first_rule_static_audit_zero_social_code() {
        let mut hits = Vec::new();
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        scan_dir(&manifest_dir.join("../world_core/src"), &mut hits);
        scan_dir(&manifest_dir.join("../mind_core/src"), &mut hits);
        assert!(
            hits.is_empty(),
            "First Rule violation(s) found:\n{}",
            hits.join("\n")
        );
    }
}
