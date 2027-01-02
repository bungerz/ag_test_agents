//! Headless experiment runner, speed benchmark, and First Rule static audit tests.

mod bench;
mod bridge;
mod doings;
mod layer2;
mod layer3;
mod layer4;
mod layer5;
mod parallel;
mod people;
mod replay_export;
mod runner;
mod stats;
mod v2_culture;
mod v2_life;
mod v2_records;
mod v2_suite;

use bench::run_speed_bench;
use layer2::{layer2_reports_to_json, run_layer2_suite, run_mill_principle_suite};
use layer3::{
    is_craft_label, layer3_reports_to_json, mill3_reports_to_json, run_layer3_suite,
    run_mill_layer3_suite, Layer3Condition,
};
use layer4::{
    compute_mutual_info_bits, layer4_reports_to_json, run_layer4_suite, Layer4Condition,
};
use layer5::{layer5_reports_to_json, run_layer5_suite, Layer5Condition};
use replay_export::export_v2_replay;
use runner::{reports_to_json, run_layer1_suite, MindKind};
use std::collections::HashMap;
use std::env;
use std::fs;
use v2_culture::{print_v2_culture_summary, run_v2_culture_suite};
use v2_suite::{print_v2_summary, run_v2_suite, V2Opts};

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut bench_speed = false;
    let mut suite: Option<String> = None;
    let mut worlds: usize = 10;
    let mut seeds: usize = 1;
    let mut json_out: Option<String> = None;
    let mut export_replay: Option<String> = None;
    let mut v2_opts = V2Opts::default();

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
            "--seeds" => {
                if i + 1 < args.len() {
                    seeds = args[i + 1].parse().unwrap_or(1).max(1);
                    i += 1;
                }
            }
            "--json-out" => {
                if i + 1 < args.len() {
                    json_out = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--seed-offset" => {
                if i + 1 < args.len() {
                    v2_opts.seed_offset = args[i + 1].parse().unwrap_or(0);
                    i += 1;
                }
            }
            "--bench" => {
                if i + 1 < args.len() {
                    v2_opts.benches = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--only" => {
                if i + 1 < args.len() {
                    v2_opts.only = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            "--compare" => {
                if i + 2 < args.len() {
                    let read = |p: &str| fs::read_to_string(p).expect("failed reading json report");
                    v2_records::print_before_after(&read(&args[i + 1]), &read(&args[i + 2]));
                    return;
                }
            }
            "--export-replay" => {
                if i + 1 < args.len() {
                    export_replay = Some(args[i + 1].clone());
                    i += 1;
                }
            }
            _ => {}
        }
        i += 1;
    }

    if let Some(ref path) = export_replay {
        export_v2_replay(path);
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

    match suite.as_deref() {
        Some("layer1") => {
            let reports = run_layer1_suite(worlds);
            if let Some(ref path) = json_out {
                fs::write(path, reports_to_json(&reports)).expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_layer1_summary(&reports);
        }
        Some("layer2") => {
            let reports = run_layer2_suite(worlds);
            let mill = run_mill_principle_suite();
            if let Some(ref path) = json_out {
                fs::write(path, layer2_reports_to_json(&reports, &mill))
                    .expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_layer2_summary(&reports, &mill);
        }
        Some("layer3") => {
            let reports = run_layer3_suite(worlds, seeds);
            if let Some(ref path) = json_out {
                fs::write(path, layer3_reports_to_json(&reports))
                    .expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_layer3_summary(&reports, seeds);
        }
        Some("layer4") => {
            let reports = run_layer4_suite(worlds, seeds);
            if let Some(ref path) = json_out {
                fs::write(path, layer4_reports_to_json(&reports))
                    .expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_layer4_summary(&reports, seeds);
        }
        Some("layer5") => {
            let reports = run_layer5_suite(worlds, seeds);
            if let Some(ref path) = json_out {
                fs::write(path, layer5_reports_to_json(&reports))
                    .expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_layer5_summary(&reports, seeds);
        }
        Some("v2") | Some("v2-multigen") => {
            v2_opts.seeds = if seeds > 1 { seeds } else { 5 };
            if suite.as_deref() == Some("v2-multigen") {
                v2_opts.benches = Some("arena_multigen,wilderness_multigen".to_string());
            }
            let report = run_v2_suite(&v2_opts);
            if let Some(ref path) = json_out {
                fs::write(path, report.records.to_json()).expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_v2_summary(&report);
        }
        Some("people") => people::start(&args),
        Some("v2-culture") => {
            print_v2_culture_summary(&run_v2_culture_suite(v2_opts.seed_offset, seeds.max(5)));
        }
        Some("mill") => {
            let mill = run_mill_principle_suite();
            print_mill_summary(&mill);
        }
        Some("mill3") => {
            let mill_seeds = if seeds > 1 { seeds } else { 2 };
            let reports = run_mill_layer3_suite(mill_seeds);
            if let Some(ref path) = json_out {
                fs::write(path, mill3_reports_to_json(&reports))
                    .expect("failed writing json output");
                println!("Wrote JSON report to {}", path);
            }
            print_mill3_summary(&reports, mill_seeds);
        }
        _ => {}
    }

    if !bench_speed && suite.is_none() && export_replay.is_none() {
        eprintln!(
            "Usage: sim_runner [--bench-speed] [--suite layer1|layer2|layer3|layer4|layer5|v2|v2-multigen|people|mill|mill3 --worlds 10 --seeds 1] [--json-out path] [--export-replay path]\n       v2 only: [--seed-offset 0] [--bench crisis,arena] [--only full] [--compare before.json after.json]"
        );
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

fn print_layer2_summary(reports: &[layer2::Layer2WorldReport], mill: &[layer2::MillPhaseReport]) {
    println!(
        "=== LAYER 2 MULTI-GENERATION RESULTS ({} runs, 12,000 ticks = 25 years) ===",
        reports.len()
    );
    println!(
        "{:<17} {:<13} {:>4} {:>4} {:>4} {:>5} {:>5} {:>4} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5} {:>5}",
        "preset", "mind", "end", "max", "mgen", "birth", "death", "slot", "objs", "plnt", "food", "e_us", "l_us", "forg", "c_tol", "acc"
    );
    for r in reports {
        println!(
            "{:<17} {:<13} {:>4} {:>4} {:>4} {:>5} {:>5} {:>4} {:>5} {:>5} {:>5} {:>5.2} {:>5.2} {:>5} {:>5.3} {:>5.3}",
            r.preset,
            r.mind,
            r.final_living,
            r.max_living,
            r.max_generation,
            r.total_births,
            r.total_deaths,
            r.final_body_vec_len,
            r.final_objects,
            r.final_plants,
            r.final_edible_items,
            r.early_us_per_agent_tick,
            r.late_us_per_agent_tick,
            r.total_forgotten_across_lives,
            r.final_cold_tol,
            r.mean_final_cold_acclimation,
        );
    }

    println!("\n=== AGGREGATE BY MIND ===");
    for kind in [MindKind::GrowingIdea, MindKind::SimpleReflex, MindKind::Random] {
        let sub: Vec<_> = reports.iter().filter(|r| r.mind == kind.name()).collect();
        if sub.is_empty() {
            continue;
        }
        let n = sub.len() as f32;
        let survived = sub.iter().filter(|r| r.final_living > 0).count();
        let mean_end = sub.iter().map(|r| r.final_living as f32).sum::<f32>() / n;
        let mean_mgen = sub.iter().map(|r| r.max_generation as f32).sum::<f32>() / n;
        let max_mgen = sub.iter().map(|r| r.max_generation).max().unwrap_or(0);
        let hits_cap = sub.iter().filter(|r| r.hit_pop_cap).count();
        let births: u64 = sub.iter().map(|r| r.total_births).sum();
        let deaths: u64 = sub.iter().map(|r| r.total_deaths).sum();
        let forg: u64 = sub.iter().map(|r| r.total_forgotten_across_lives).sum();
        let g0_ct = sub.iter().map(|r| r.gen0_cold_tol).sum::<f32>() / n;
        let f_ct = sub.iter().filter(|r| r.final_living > 0).map(|r| r.final_cold_tol).sum::<f32>()
            / survived.max(1) as f32;
        let f_acc = sub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_final_cold_acclimation)
            .sum::<f32>()
            / survived.max(1) as f32;
        let f_mal = sub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_childhood_malnutrition)
            .sum::<f32>()
            / survived.max(1) as f32;
        let f_str = sub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_final_strength)
            .sum::<f32>()
            / survived.max(1) as f32;
        let e_us = sub
            .iter()
            .filter(|r| r.early_us_per_agent_tick > 0.0)
            .map(|r| r.early_us_per_agent_tick)
            .sum::<f64>()
            / sub
                .iter()
                .filter(|r| r.early_us_per_agent_tick > 0.0)
                .count()
                .max(1) as f64;
        let l_us = sub
            .iter()
            .filter(|r| r.late_us_per_agent_tick > 0.0)
            .map(|r| r.late_us_per_agent_tick)
            .sum::<f64>()
            / sub
                .iter()
                .filter(|r| r.late_us_per_agent_tick > 0.0)
                .count()
                .max(1) as f64;
        println!(
            "{:<13}: persisted={}/{} end_pop={:.1} max_gen_mean={:.1} best_gen={} cap_hits={}/{} | births={} deaths={} forg={} | DNA cold_tol {:.3}->{:.3} | plast[str={:.3} acc={:.3} mal={:.3}] | speed {:.2}->{:.2} us/at",
            kind.name(),
            survived,
            sub.len(),
            mean_end,
            mean_mgen,
            max_mgen,
            hits_cap,
            sub.len(),
            births,
            deaths,
            forg,
            g0_ct,
            f_ct,
            f_str,
            f_acc,
            f_mal,
            e_us,
            l_us
        );
    }

    print_mill_summary(mill);

    let gi: Vec<_> = reports
        .iter()
        .filter(|r| r.mind == MindKind::GrowingIdea.name())
        .collect();
    if !gi.is_empty() {
        let persisted = gi.iter().filter(|r| r.final_living > 0).count();
        let best_gen = gi.iter().map(|r| r.max_generation).max().unwrap_or(0);
        let max_slots = gi.iter().map(|r| r.final_body_vec_len).max().unwrap_or(0);
        let e_us_vals: Vec<f64> = gi
            .iter()
            .filter(|r| r.early_us_per_agent_tick > 0.0 && r.late_us_per_agent_tick > 0.0)
            .map(|r| r.early_us_per_agent_tick)
            .collect();
        let l_us_vals: Vec<f64> = gi
            .iter()
            .filter(|r| r.early_us_per_agent_tick > 0.0 && r.late_us_per_agent_tick > 0.0)
            .map(|r| r.late_us_per_agent_tick)
            .collect();
        let mean_e = if !e_us_vals.is_empty() {
            e_us_vals.iter().sum::<f64>() / e_us_vals.len() as f64
        } else {
            0.0
        };
        let mean_l = if !l_us_vals.is_empty() {
            l_us_vals.iter().sum::<f64>() / l_us_vals.len() as f64
        } else {
            0.0
        };
        let speed_ratio = if mean_e > 0.0 { mean_l / mean_e } else { 0.0 };
        let total_forg: u64 = gi.iter().map(|r| r.total_forgotten_across_lives).sum();

        let (m_drop, m_rec) = mill_metrics(mill);
        println!("\n=== PRE-COMMITTED LAYER 2 GATES ===");
        println!(
            "1. Persistence >= 7/10 worlds & max_gen >= 15 ({}/10, best_gen={}): {}",
            persisted,
            best_gen,
            if persisted >= 7 && best_gen >= 15 {
                "PASS"
            } else {
                "FAIL"
            }
        );
        println!(
            "2. Flat speed (<=1.25x) & bounded slots (<=256) (slots={}, ratio={:.2}x): {}",
            max_slots,
            speed_ratio,
            if max_slots <= world_core::scales::MAX_LIVING_BODIES && speed_ratio <= 1.25 && mean_l > 0.0 {
                "PASS"
            } else {
                "FAIL"
            }
        );
        println!(
            "3. Natural forgetting in living worlds (total_forgotten={}): {}",
            total_forg,
            if total_forg > 0 { "PASS" } else { "FAIL" }
        );
        println!(
            "4. Mill Principle resource shift (>=50% drop in P2 & recovery in P3): drop={:.1}%, recovered={}: {}",
            m_drop * 100.0,
            m_rec,
            if m_drop >= 0.50 && m_rec { "PASS" } else { "FAIL" }
        );
    }
}

fn mill_metrics(mill: &[layer2::MillPhaseReport]) -> (f32, bool) {
    if mill.is_empty() {
        return (0.0, false);
    }
    let n = mill.len() as f32;
    let p1 = mill.iter().map(|m| m.p1_crush_idea_frac + m.p1_fire_idea_frac).sum::<f32>() / (2.0 * n);
    let p2 = mill.iter().map(|m| m.p2_crush_idea_frac + m.p2_fire_idea_frac).sum::<f32>() / (2.0 * n);
    let p3 = mill.iter().map(|m| m.p3_crush_idea_frac + m.p3_fire_idea_frac).sum::<f32>() / (2.0 * n);
    let drop = if p1 > 0.001 { (p1 - p2) / p1 } else { 0.0 };
    (drop, p3 > p2)
}

fn print_mill_summary(mill: &[layer2::MillPhaseReport]) {
    println!("\n=== MILL PRINCIPLE 3-PHASE SHIFT (P1 hard+cold -> P2 soft+mild -> P3 hard+cold) ===");
    println!(
        "{:<17} {:>4}/{:>4}/{:>4} {:>7} {:>7} {:>7} {:>7} {:>7} {:>7} {:>6}",
        "preset", "p1n", "p2n", "p3n", "cr1%", "cr2%", "cr3%", "fr1%", "fr2%", "fr3%", "forg"
    );
    for m in mill {
        println!(
            "{:<17} {:>4}/{:>4}/{:>4} {:>6.1}% {:>6.1}% {:>6.1}% {:>6.1}% {:>6.1}% {:>6.1}% {:>6}",
            m.preset,
            m.p1_living,
            m.p2_living,
            m.p3_living,
            m.p1_crush_idea_frac * 100.0,
            m.p2_crush_idea_frac * 100.0,
            m.p3_crush_idea_frac * 100.0,
            m.p1_fire_idea_frac * 100.0,
            m.p2_fire_idea_frac * 100.0,
            m.p3_fire_idea_frac * 100.0,
            m.total_forgotten,
        );
    }
    if !mill.is_empty() {
        let n = mill.len() as f32;
        let c1 = mill.iter().map(|m| m.p1_crush_idea_frac).sum::<f32>() / n * 100.0;
        let c2 = mill.iter().map(|m| m.p2_crush_idea_frac).sum::<f32>() / n * 100.0;
        let c3 = mill.iter().map(|m| m.p3_crush_idea_frac).sum::<f32>() / n * 100.0;
        let f1 = mill.iter().map(|m| m.p1_fire_idea_frac).sum::<f32>() / n * 100.0;
        let f2 = mill.iter().map(|m| m.p2_fire_idea_frac).sum::<f32>() / n * 100.0;
        let f3 = mill.iter().map(|m| m.p3_fire_idea_frac).sum::<f32>() / n * 100.0;
        let s1 = mill.iter().map(|m| m.p1_shape_per_1k).sum::<f32>() / n;
        let s2 = mill.iter().map(|m| m.p2_shape_per_1k).sum::<f32>() / n;
        let s3 = mill.iter().map(|m| m.p3_shape_per_1k).sum::<f32>() / n;
        let fr1 = mill.iter().map(|m| m.p1_fire_per_1k).sum::<f32>() / n;
        let fr2 = mill.iter().map(|m| m.p2_fire_per_1k).sum::<f32>() / n;
        let fr3 = mill.iter().map(|m| m.p3_fire_per_1k).sum::<f32>() / n;
        println!(
            "MEAN ideas:  crush {:.1}% -> {:.1}% -> {:.1}% | fire {:.1}% -> {:.1}% -> {:.1}%",
            c1, c2, c3, f1, f2, f3
        );
        println!(
            "MEAN /1k at: shape {:.2} -> {:.2} -> {:.2} | fire {:.2} -> {:.2} -> {:.2}",
            s1, s2, s3, fr1, fr2, fr3
        );
    }
}

fn print_layer3_summary(reports: &[layer3::Layer3WorldReport], seeds: usize) {
    println!(
        "=== LAYER 3 MULTI-WORLD RESULTS ({} runs = {} seeds, 12,000 ticks = 25 years) ===",
        reports.len(),
        seeds
    );
    println!(
        "{:<17} {:>2} {:<17} {:>4} {:>4} {:>4} {:>5} {:>4} {:>5} {:>5} {:>4} {:>4} {:>5} {:>5} {:>5} {:>4} {:>4} {:>4} {:>4}",
        "preset", "sd", "condition", "end", "max", "mgen", "birth", "slot", "e_us", "l_us", "f_kl", "b_mv", "copy", "rev", "a_id", "a_ck", "hops", "ogen", "forg"
    );
    for r in reports {
        println!(
            "{:<17} {:>2} {:<17} {:>4} {:>4} {:>4} {:>5} {:>4} {:>5.2} {:>5.2} {:>4} {:>4} {:>5} {:>5} {:>5} {:>4} {:>4} {:>4} {:>4}",
            r.preset,
            r.seed_idx,
            r.condition,
            r.final_living,
            r.max_living,
            r.max_generation,
            r.total_births,
            r.final_body_vec_len,
            r.early_us_per_agent_tick,
            r.late_us_per_agent_tick,
            r.total_large_fauna_coop_kills,
            r.total_heavy_boulder_coop_moves,
            r.total_copied_ideas,
            r.total_reverse_eng_ideas,
            r.final_ancestor_ideas_active,
            r.final_ancestor_chunks_active,
            r.max_cultural_hops,
            r.oldest_active_origin_gen,
            r.total_forgotten,
        );
    }

    if seeds > 1 {
        println!("\n=== PER-PRESET SUMMARY (PERSISTED / MEAN END / MEAN BIRTHS ACROSS {} SEEDS) ===", seeds);
        println!(
            "{:<17} {:<18} {:<18} {:<18}",
            "preset", "full (p/end/brth)", "no_copy (p/e/b)", "no_cf (p/end/brth)"
        );
        for preset in world_core::WorldPreset::ALL {
            let pname = preset.name();
            let fmt_cond = |cname: &str| {
                let s: Vec<_> = reports
                    .iter()
                    .filter(|r| r.preset == pname && r.condition == cname)
                    .collect();
                if s.is_empty() {
                    return "-".to_string();
                }
                let pers = s.iter().filter(|r| r.final_living > 0).count();
                let end = s.iter().map(|r| r.final_living as f32).sum::<f32>() / s.len() as f32;
                let br = s.iter().map(|r| r.total_births as f32).sum::<f32>() / s.len() as f32;
                format!("{}/{}/{:.0}/{:.0}", pers, s.len(), end, br)
            };
            if reports.iter().any(|r| r.preset == pname) {
                println!(
                    "{:<17} {:<18} {:<18} {:<18}",
                    pname,
                    fmt_cond("full"),
                    fmt_cond("no_copying"),
                    fmt_cond("no_combined_force")
                );
            }
        }
    }

    println!("\n=== AGGREGATE BY CONDITION ===");
    for cond in Layer3Condition::ALL {
        let sub: Vec<_> = reports.iter().filter(|r| r.condition == cond.name()).collect();
        if sub.is_empty() {
            continue;
        }
        let n = sub.len() as f32;
        let persisted = sub.iter().filter(|r| r.final_living > 0).count();
        let mean_end = sub.iter().map(|r| r.final_living as f32).sum::<f32>() / n;
        let births: u64 = sub.iter().map(|r| r.total_births).sum();
        let best_gen = sub.iter().map(|r| r.max_generation).max().unwrap_or(0);
        let cf_hits: u64 = sub.iter().map(|r| r.total_combined_force_hits).sum();
        let f_kl: u64 = sub.iter().map(|r| r.total_large_fauna_coop_kills).sum();
        let b_mv: u64 = sub.iter().map(|r| r.total_heavy_boulder_coop_moves).sum();
        let copies: u64 = sub.iter().map(|r| r.total_copied_ideas).sum();
        let revs: u64 = sub.iter().map(|r| r.total_reverse_eng_ideas).sum();
        let a_id: usize = sub.iter().map(|r| r.final_ancestor_ideas_active).sum();
        let a_ck: usize = sub.iter().map(|r| r.final_ancestor_chunks_active).sum();
        let cr_id: usize = sub.iter().map(|r| r.final_craft_anc_ideas).sum();
        let cr_ck: usize = sub.iter().map(|r| r.final_craft_anc_chunks).sum();
        let max_hops = sub.iter().map(|r| r.max_cultural_hops).max().unwrap_or(0);
        let ds: u64 = sub.iter().map(|r| r.deaths_starvation).sum();
        let dh: u64 = sub.iter().map(|r| r.deaths_hypothermia).sum();
        let di: u64 = sub.iter().map(|r| r.deaths_injury).sum();
        let doa: u64 = sub.iter().map(|r| r.deaths_old_age).sum();
        let e_us_cnt = sub.iter().filter(|r| r.early_us_per_agent_tick > 0.0).count();
        let l_us_cnt = sub.iter().filter(|r| r.late_us_per_agent_tick > 0.0).count();
        let e_us = sub.iter().map(|r| r.early_us_per_agent_tick).sum::<f64>()
            / e_us_cnt.max(1) as f64;
        let l_us = sub.iter().map(|r| r.late_us_per_agent_tick).sum::<f64>()
            / l_us_cnt.max(1) as f64;
        let cr_pct = if a_id > 0 { cr_id as f32 * 100.0 / a_id as f32 } else { 0.0 };
        println!(
            "{:<17}: persisted={}/{} end={:.1} births={} best_gen={} | cf_hits={} fauna_coop={} bldr_coop={} | copy={} rev={} anc_id={}({:.0}%cr) anc_ck={}({}cr) max_hops={} | deaths[S={} H={} I={} O={}] | speed {:.2}->{:.2} us/at",
            cond.name(),
            persisted,
            sub.len(),
            mean_end,
            births,
            best_gen,
            cf_hits,
            f_kl,
            b_mv,
            copies,
            revs,
            a_id,
            cr_pct,
            a_ck,
            cr_ck,
            max_hops,
            ds,
            dh,
            di,
            doa,
            e_us,
            l_us
        );
    }

    let full: Vec<_> = reports.iter().filter(|r| r.condition == "full").collect();
    let nocp: Vec<_> = reports.iter().filter(|r| r.condition == "no_copying").collect();
    let nocf: Vec<_> = reports.iter().filter(|r| r.condition == "no_combined_force").collect();

    if !full.is_empty() && !nocp.is_empty() && !nocf.is_empty() {
        // Paired (preset, seed) win rates.
        let mut fc_end_w = 0usize;
        let mut fc_end_l = 0usize;
        let mut fc_br_w = 0usize;
        let mut fc_br_l = 0usize;
        let mut ff_end_w = 0usize;
        let mut ff_end_l = 0usize;
        let mut ff_br_w = 0usize;
        let mut ff_br_l = 0usize;
        for f in &full {
            if let Some(c) = nocp
                .iter()
                .find(|r| r.preset == f.preset && r.seed_idx == f.seed_idx)
            {
                if f.final_living > c.final_living {
                    fc_end_w += 1;
                } else if f.final_living < c.final_living {
                    fc_end_l += 1;
                }
                if f.total_births > c.total_births {
                    fc_br_w += 1;
                } else if f.total_births < c.total_births {
                    fc_br_l += 1;
                }
            }
            if let Some(c) = nocf
                .iter()
                .find(|r| r.preset == f.preset && r.seed_idx == f.seed_idx)
            {
                if f.final_living > c.final_living {
                    ff_end_w += 1;
                } else if f.final_living < c.final_living {
                    ff_end_l += 1;
                }
                if f.total_births > c.total_births {
                    ff_br_w += 1;
                } else if f.total_births < c.total_births {
                    ff_br_l += 1;
                }
            }
        }
        println!("\n=== PAIRED MATCHED-SEED WIN RATES ({} pairs) ===", full.len());
        println!(
            "full vs no_copying       : end_pop {}W/{}L | births {}W/{}L",
            fc_end_w, fc_end_l, fc_br_w, fc_br_l
        );
        println!(
            "full vs no_combined_force: end_pop {}W/{}L | births {}W/{}L",
            ff_end_w, ff_end_l, ff_br_w, ff_br_l
        );

        // Top 12 surviving ancestor skills & chunks across all `full` worlds.
        let mut agg: HashMap<String, (usize, bool, u32, u32, f32)> = HashMap::new();
        for f in &full {
            for l in &f.top_cultural_labels {
                let e = agg
                    .entry(l.label.clone())
                    .or_insert((0, l.is_chunk, l.oldest_origin_gen, l.max_hops, 0.0));
                e.0 += l.holders;
                e.1 |= l.is_chunk;
                e.2 = e.2.min(l.oldest_origin_gen);
                e.3 = e.3.max(l.max_hops);
                e.4 += l.mean_reality * l.holders as f32;
            }
        }
        let mut ranked: Vec<_> = agg.into_iter().collect();
        ranked.sort_unstable_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(&b.0)));
        ranked.truncate(12);
        println!("\n=== TOP 12 SURVIVING ANCESTOR SKILLS & CHUNKS (`full`, at tick 12,000) ===");
        println!(
            "{:<5} {:<5} {:>6} {:>4} {:>4} {:>6}  {}",
            "type", "kind", "hold", "hop", "ogen", "meanR", "skill"
        );
        for (label, (holders, is_chunk, ogen, hops, sum_r)) in ranked {
            let kind = if is_craft_label(&label) { "craft" } else { "basic" };
            let ty = if is_chunk { "chunk" } else { "prim" };
            println!(
                "{:<5} {:<5} {:>6} {:>4} {:>4} {:>6.3}  {}",
                ty,
                kind,
                holders,
                hops,
                ogen,
                sum_r / holders.max(1) as f32,
                label
            );
        }

        let full_coop: u64 = full
            .iter()
            .map(|r| r.total_large_fauna_coop_kills + r.total_heavy_boulder_coop_moves)
            .sum();
        let nocf_coop: u64 = nocf
            .iter()
            .map(|r| r.total_large_fauna_coop_kills + r.total_heavy_boulder_coop_moves)
            .sum();
        let full_anc_chunks: usize = full.iter().map(|r| r.final_ancestor_chunks_active).sum();
        let full_max_hops = full.iter().map(|r| r.max_cultural_hops).max().unwrap_or(0);
        let nocp_anc_chunks: usize = nocp.iter().map(|r| r.final_ancestor_chunks_active).sum();
        let max_slots = full.iter().map(|r| r.final_body_vec_len).max().unwrap_or(0);
        let both_speed: Vec<_> = full
            .iter()
            .filter(|r| r.early_us_per_agent_tick > 0.0 && r.late_us_per_agent_tick > 0.0)
            .collect();
        let mean_e = both_speed.iter().map(|r| r.early_us_per_agent_tick).sum::<f64>()
            / both_speed.len().max(1) as f64;
        let mean_l = both_speed.iter().map(|r| r.late_us_per_agent_tick).sum::<f64>()
            / both_speed.len().max(1) as f64;
        let ratio = if mean_e > 0.0 { mean_l / mean_e } else { 0.0 };

        let g1 = full_coop > 0 && nocf_coop == 0;
        let g2 = full_anc_chunks > 0 && full_max_hops >= 2 && nocp_anc_chunks == 0;
        let g3 = max_slots <= world_core::scales::MAX_LIVING_BODIES
            && (ratio <= 1.40 || mean_l < 6.0)
            && mean_l > 0.0;

        println!("\n=== PRE-COMMITTED LAYER 3 GATES ===");
        println!(
            "1. Cooperative physics (full coop={} > 0, no_combined_force coop={} == 0): {}",
            full_coop,
            nocf_coop,
            if g1 { "PASS" } else { "FAIL" }
        );
        println!(
            "2. Cultural ratchet (full anc_chunks={} > 0, max_hops={} >= 2, no_copying anc_chunks={} == 0): {}",
            full_anc_chunks,
            full_max_hops,
            nocp_anc_chunks,
            if g2 { "PASS" } else { "FAIL" }
        );
        println!(
            "3. Bounded slots (<=256) & flat speed (<=1.40x or <6.0 us/at) (slots={}, ratio={:.2}x, late={:.2} us/at): {}",
            max_slots,
            ratio,
            mean_l,
            if g3 { "PASS" } else { "FAIL" }
        );
    }
}

fn print_mill3_summary(reports: &[layer3::MillLayer3Report], seeds: usize) {
    println!(
        "=== MILL PRINCIPLE WITH LAYER 3 COPYING ({} runs = {} seeds, P1 hard+cold -> P2 mild+soft -> P3 hard+cold) ===",
        reports.len(),
        seeds
    );
    println!(
        "{:<17} {:>2} {:<10} {:>3}/{:>3}/{:>3}/{:>3} {:>4} {:>5} {:>6} {:>6} {:>6} {:>6}  {:>5}->{:>5}->{:>5}->{:>5}",
        "preset", "sd", "arm", "p1n", "p2n", "p3e", "p3n", "clr", "p3rev", "fr_p1", "fr_p2", "fr_p3e", "fr_p3", "sh_p1", "sh_p2", "sh_3e", "sh_p3"
    );
    for r in reports {
        let arm = if r.with_ruins { "with_ruins" } else { "no_ruins" };
        println!(
            "{:<17} {:>2} {:<10} {:>3}/{:>3}/{:>3}/{:>3} {:>4} {:>5} {:>5.1}% {:>5.1}% {:>5.1}% {:>5.1}%  {:>5.2}->{:>5.2}->{:>5.2}->{:>5.2}",
            r.preset,
            r.seed_idx,
            arm,
            r.p1_living,
            r.p2_living,
            r.p3e_living,
            r.p3_living,
            r.ruins_cleared,
            r.p3_reverse_eng_ideas,
            r.ret_fire[0] * 100.0,
            r.ret_fire[1] * 100.0,
            r.ret_fire[2] * 100.0,
            r.ret_fire[3] * 100.0,
            r.rate_shape[0],
            r.rate_shape[1],
            r.rate_shape[2],
            r.rate_shape[3],
        );
    }

    println!("\n=== MILL3 AGGREGATE COMPARISON (`with_ruins` vs `no_ruins`, surviving P2->P3 runs) ===");
    for with_ruins in [true, false] {
        let arm = if with_ruins { "with_ruins" } else { "no_ruins" };
        let sub: Vec<_> = reports.iter().filter(|r| r.with_ruins == with_ruins).collect();
        let alive: Vec<_> = sub.iter().filter(|r| r.p2_living > 0 && r.p3_living > 0).collect();
        let d = alive.len().max(1) as f32;
        let mean4 = |f: fn(&&layer3::MillLayer3Report) -> [f32; 4]| {
            let mut acc = [0.0f32; 4];
            for r in &alive {
                let v = f(r);
                for k in 0..4 {
                    acc[k] += v[k];
                }
            }
            [acc[0] / d, acc[1] / d, acc[2] / d, acc[3] / d]
        };
        let rc = mean4(|r| r.ret_crush);
        let rf = mean4(|r| r.ret_fire);
        let rb = mean4(|r| r.ret_bind);
        let rs = mean4(|r| r.ret_shelter);
        let bs = mean4(|r| r.rate_shape);
        let bf = mean4(|r| r.rate_fire);
        let bb = mean4(|r| r.rate_bind);
        let bsh = mean4(|r| r.rate_shelter);
        let p3_rev: u64 = alive.iter().map(|r| r.p3_reverse_eng_ideas).sum();
        let forg: u64 = sub.iter().map(|r| r.total_forgotten).sum();
        let cleared: usize = sub.iter().map(|r| r.ruins_cleared).sum();
        println!(
            "\n[{}] survived_all_phases={}/{} | ruins_cleared={} | p3_reverse_eng={} | total_forgotten={}",
            arm, alive.len(), sub.len(), cleared, p3_rev, forg
        );
        println!(
            "  retained ideas [P1 -> P2 -> P3e(8400) -> P3(11200)]:"
        );
        println!("    crush  : {:>5.1}% -> {:>5.1}% -> {:>5.1}% -> {:>5.1}%", rc[0]*100.0, rc[1]*100.0, rc[2]*100.0, rc[3]*100.0);
        println!("    fire   : {:>5.1}% -> {:>5.1}% -> {:>5.1}% -> {:>5.1}%", rf[0]*100.0, rf[1]*100.0, rf[2]*100.0, rf[3]*100.0);
        println!("    bind   : {:>5.1}% -> {:>5.1}% -> {:>5.1}% -> {:>5.1}%", rb[0]*100.0, rb[1]*100.0, rb[2]*100.0, rb[3]*100.0);
        println!("    shelter: {:>5.1}% -> {:>5.1}% -> {:>5.1}% -> {:>5.1}%", rs[0]*100.0, rs[1]*100.0, rs[2]*100.0, rs[3]*100.0);
        println!(
            "  physical behavior (/1k agent-ticks) [P1 -> P2 -> P3e -> P3]:"
        );
        println!("    shape  : {:>5.2} -> {:>5.2} -> {:>5.2} -> {:>5.2}", bs[0], bs[1], bs[2], bs[3]);
        println!("    fire   : {:>5.2} -> {:>5.2} -> {:>5.2} -> {:>5.2}", bf[0], bf[1], bf[2], bf[3]);
        println!("    bind   : {:>5.2} -> {:>5.2} -> {:>5.2} -> {:>5.2}", bb[0], bb[1], bb[2], bb[3]);
        println!("    shelter: {:>5.2} -> {:>5.2} -> {:>5.2} -> {:>5.2}", bsh[0], bsh[1], bsh[2], bsh[3]);
    }
}

fn print_layer4_summary(reports: &[layer4::Layer4WorldReport], seeds: usize) {
    println!(
        "=== LAYER 4 MULTI-WORLD RESULTS ({} runs = {} seeds, 12,000 ticks = 25 years) ===",
        reports.len(),
        seeds
    );
    println!("\n=== AGGREGATE BY CONDITION ===");
    let mut full_slots = 0usize;
    let mut full_ratio = 0.0f64;
    let mut full_late_us = 0.0f64;
    let mut full_coop = 0u64;
    let mut full_anc_ck = 0usize;
    let mut full_max_hops = 0u32;
    let mut full_pair_rate = 0.0f64;
    let mut no_face_pair_rate = 0.0f64;
    let mut full_post_harm = 0.0f64;
    let mut no_face_post_harm = 0.0f64;
    let mut full_mi = 0.0f64;
    let mut full_lis_diff = 0.0f64;
    let mut full_marked_pct = 0.0f64;
    let mut full_unmarked_pct = 0.0f64;
    let mut full_active_marked = 0u64;

    for cond in Layer4Condition::ALL {
        let sub: Vec<_> = reports.iter().filter(|r| r.condition == cond.name()).collect();
        if sub.is_empty() {
            continue;
        }
        let n = sub.len() as f64;
        let persisted = sub.iter().filter(|r| r.final_living > 0).count();
        let mean_end = sub.iter().map(|r| r.final_living as f64).sum::<f64>() / n;
        let births: u64 = sub.iter().map(|r| r.total_births).sum();
        let best_gen = sub.iter().map(|r| r.max_generation).max().unwrap_or(0);
        let max_slots = sub.iter().map(|r| r.final_body_vec_len).max().unwrap_or(0);
        let coop_f: u64 = sub.iter().map(|r| r.total_large_fauna_coop_kills).sum();
        let coop_b: u64 = sub.iter().map(|r| r.total_heavy_boulder_coop_moves).sum();
        let anc_ck: usize = sub.iter().map(|r| r.final_ancestor_chunks_active).sum();
        let max_hops = sub.iter().map(|r| r.max_cultural_hops).max().unwrap_or(0);
        let ds: u64 = sub.iter().map(|r| r.deaths_starvation).sum();
        let dh: u64 = sub.iter().map(|r| r.deaths_hypothermia).sum();
        let di: u64 = sub.iter().map(|r| r.deaths_injury).sum();
        let doa: u64 = sub.iter().map(|r| r.deaths_old_age).sum();
        let strikes: u64 = sub.iter().map(|r| r.agent_strikes_total).sum();

        let e_sub: Vec<_> = sub.iter().filter(|r| r.early_us_per_agent_tick > 0.0).collect();
        let l_sub: Vec<_> = sub.iter().filter(|r| r.late_us_per_agent_tick > 0.0).collect();
        let e_us = if !e_sub.is_empty() {
            e_sub.iter().map(|r| r.early_us_per_agent_tick).sum::<f64>() / e_sub.len() as f64
        } else {
            0.0
        };
        let l_us = if !l_sub.is_empty() {
            l_sub.iter().map(|r| r.late_us_per_agent_tick).sum::<f64>() / l_sub.len() as f64
        } else {
            0.0
        };
        let ratio = if e_us > 0.0 { l_us / e_us } else { 0.0 };

        let pair_hits: u64 = sub.iter().map(|r| r.pair_repeat_hits).sum();
        let pair_tot: u64 = sub.iter().map(|r| r.pair_repeat_total).sum();
        let pair_rate = if pair_tot > 0 {
            pair_hits as f64 / pair_tot as f64
        } else {
            0.0
        };
        let ph_sum: f64 = sub.iter().map(|r| r.post_harm_dist_sum).sum();
        let ph_cnt: u64 = sub.iter().map(|r| r.post_harm_dist_cnt).sum();
        let ph_dist = if ph_cnt > 0 { ph_sum / ph_cnt as f64 } else { 0.0 };

        let sig_a: u64 = sub.iter().map(|r| r.signals_emitted_a).sum();
        let sig_b: u64 = sub.iter().map(|r| r.signals_emitted_b).sum();
        let sig_h: u64 = sub.iter().map(|r| r.signals_heard).sum();
        let marks: u64 = sub.iter().map(|r| r.marks_made).sum();

        println!(
            "{:<15}: persisted={}/{} end={:.1} births={} bgen={} slots={} | coop={}({}/{}) anc_ck={} hops={} | strikes={} pair={:.1}% ph5={:.2} | sig={}/{} hrd={} mrk={} | deaths[S={} H={} I={} O={}] | speed {:.2}->{:.2} ({:.2}x)",
            cond.name(),
            persisted,
            sub.len(),
            mean_end,
            births,
            best_gen,
            max_slots,
            coop_f + coop_b,
            coop_f,
            coop_b,
            anc_ck,
            max_hops,
            strikes,
            pair_rate * 100.0,
            ph_dist,
            sig_a,
            sig_b,
            sig_h,
            marks,
            ds,
            dh,
            di,
            doa,
            e_us,
            l_us,
            ratio
        );

        if cond == Layer4Condition::Full {
            full_slots = max_slots;
            full_ratio = ratio;
            full_late_us = l_us;
            full_coop = coop_f + coop_b;
            full_anc_ck = anc_ck;
            full_max_hops = max_hops;
            full_pair_rate = pair_rate;
            full_post_harm = ph_dist;
        } else if cond == Layer4Condition::NoFaceMemory {
            no_face_pair_rate = pair_rate;
            no_face_post_harm = ph_dist;
        }
    }

    // Paired win rates vs controls.
    println!("\n=== PAIRED MATCHED-SEED WIN RATES (full vs controls) ===");
    for other in [
        Layer4Condition::NoSignals,
        Layer4Condition::NoFaceMemory,
        Layer4Condition::NoMarks,
    ] {
        let mut ew = 0usize;
        let mut el = 0usize;
        let mut bw = 0usize;
        let mut bl = 0usize;
        for f in reports.iter().filter(|r| r.condition == "full") {
            if let Some(o) = reports
                .iter()
                .find(|r| r.preset == f.preset && r.seed == f.seed && r.condition == other.name())
            {
                if f.final_living > o.final_living {
                    ew += 1;
                } else if f.final_living < o.final_living {
                    el += 1;
                }
                if f.total_births > o.total_births {
                    bw += 1;
                } else if f.total_births < o.total_births {
                    bl += 1;
                }
            }
        }
        println!(
            "full vs {:<15}: end_pop {}W/{}L | births {}W/{}L",
            other.name(),
            ew,
            el,
            bw,
            bl
        );
    }

    // Detailed face, signal grounding, and mark clustering audits for `full`.
    let fsub: Vec<_> = reports.iter().filter(|r| r.condition == "full").collect();
    if !fsub.is_empty() {
        let dp_sum: f64 = fsub.iter().map(|r| r.dist_pos_face_sum).sum();
        let dp_cnt: u64 = fsub.iter().map(|r| r.dist_pos_face_cnt).sum();
        let dn_sum: f64 = fsub.iter().map(|r| r.dist_neg_face_sum).sum();
        let dn_cnt: u64 = fsub.iter().map(|r| r.dist_neg_face_cnt).sum();
        let mean_kf = fsub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_known_faces)
            .sum::<f64>()
            / fsub.iter().filter(|r| r.final_living > 0).count().max(1) as f64;
        let mean_pf = fsub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_pos_faces)
            .sum::<f64>()
            / fsub.iter().filter(|r| r.final_living > 0).count().max(1) as f64;
        let mean_nf = fsub
            .iter()
            .filter(|r| r.final_living > 0)
            .map(|r| r.mean_neg_faces)
            .sum::<f64>()
            / fsub.iter().filter(|r| r.final_living > 0).count().max(1) as f64;
        println!("\n=== FACE ASSOCIATION AUDIT (`full`) ===");
        println!(
            "surviving mean faces: known={:.2} pos={:.2} neg={:.2}",
            mean_kf, mean_pf, mean_nf
        );
        println!(
            "mean dist while visible: pos_face={:.3} (n={}) vs neg_face={:.3} (n={})",
            if dp_cnt > 0 { dp_sum / dp_cnt as f64 } else { 0.0 },
            dp_cnt,
            if dn_cnt > 0 { dn_sum / dn_cnt as f64 } else { 0.0 },
            dn_cnt
        );
        println!(
            "5-tick post-harm separation: full={:.3} vs no_face_memory={:.3} | pair_repeat: full={:.2}% vs no_face_memory={:.2}%",
            full_post_harm,
            no_face_post_harm,
            full_pair_rate * 100.0,
            no_face_pair_rate * 100.0
        );

        let mut agg_ct = [[0u64; 2]; 4];
        for r in &fsub {
            for c in 0..4 {
                agg_ct[c][0] += r.ctx_token_counts[c][0];
                agg_ct[c][1] += r.ctx_token_counts[c][1];
            }
        }
        full_mi = compute_mutual_info_bits(&agg_ct);
        let tot_a = (agg_ct[0][0] + agg_ct[1][0] + agg_ct[2][0] + agg_ct[3][0]).max(1) as f64;
        let tot_b = (agg_ct[0][1] + agg_ct[1][1] + agg_ct[2][1] + agg_ct[3][1]).max(1) as f64;
        let la_app: u64 = fsub.iter().map(|r| r.listener_a_approach).sum();
        let la_ret: u64 = fsub.iter().map(|r| r.listener_a_retreat).sum();
        let la_tot: u64 = fsub.iter().map(|r| r.listener_a_total).sum();
        let lb_app: u64 = fsub.iter().map(|r| r.listener_b_approach).sum();
        let lb_ret: u64 = fsub.iter().map(|r| r.listener_b_retreat).sum();
        let lb_tot: u64 = fsub.iter().map(|r| r.listener_b_total).sum();
        let app_a = if la_tot > 0 { la_app as f64 / la_tot as f64 } else { 0.0 };
        let ret_a = if la_tot > 0 { la_ret as f64 / la_tot as f64 } else { 0.0 };
        let app_b = if lb_tot > 0 { lb_app as f64 / lb_tot as f64 } else { 0.0 };
        let ret_b = if lb_tot > 0 { lb_ret as f64 / lb_tot as f64 } else { 0.0 };
        full_lis_diff = (app_a - app_b).abs();

        println!("\n=== SIGNAL GROUNDING & LISTENER AUDIT (`full`) ===");
        println!("Pooled I(Context; Token) = {:.5} bits", full_mi);
        let labels = ["large_fauna", "nutritious ", "inj_or_cold", "other      "];
        for c in 0..4 {
            println!(
                "  {} : A={:>6} ({:>5.1}%) | B={:>6} ({:>5.1}%)",
                labels[c],
                agg_ct[c][0],
                agg_ct[c][0] as f64 * 100.0 / tot_a,
                agg_ct[c][1],
                agg_ct[c][1] as f64 * 100.0 / tot_b
            );
        }
        println!(
            "  listener next-tick vs A (n={}): approach={:.1}% retreat={:.1}%",
            la_tot,
            app_a * 100.0,
            ret_a * 100.0
        );
        println!(
            "  listener next-tick vs B (n={}): approach={:.1}% retreat={:.1}% | |appA-appB|={:.2}%",
            lb_tot,
            app_b * 100.0,
            ret_b * 100.0,
            full_lis_diff * 100.0
        );

        let mk_tot: u64 = fsub.iter().map(|r| r.active_marked_end).sum();
        let mk_use: u64 = fsub.iter().map(|r| r.marked_near_useful_end).sum();
        let um_tot: u64 = fsub.iter().map(|r| r.unmarked_total_end).sum();
        let um_use: u64 = fsub.iter().map(|r| r.unmarked_near_useful_end).sum();
        full_active_marked = mk_tot;
        full_marked_pct = if mk_tot > 0 { mk_use as f64 / mk_tot as f64 } else { 0.0 };
        full_unmarked_pct = if um_tot > 0 { um_use as f64 / um_tot as f64 } else { 0.0 };
        println!("\n=== SURFACE MARK CLUSTERING AUDIT (`full`, tick 12,000) ===");
        println!(
            "  marked near useful: {}/{} ({:.1}%) vs unmarked durable near useful: {}/{} ({:.1}%)",
            mk_use,
            mk_tot,
            full_marked_pct * 100.0,
            um_use,
            um_tot,
            full_unmarked_pct * 100.0
        );
    }

    let g1 = full_slots <= 256
        && (full_ratio <= 1.40 || full_late_us < 6.0)
        && full_coop > 0
        && full_anc_ck > 0
        && full_max_hops >= 2;
    let g2 = full_post_harm > no_face_post_harm + 0.10 || full_pair_rate > no_face_pair_rate + 0.01;
    let g3 = full_mi >= 0.01 && full_lis_diff >= 0.02;
    let g4 = full_active_marked > 0 && full_marked_pct > full_unmarked_pct + 0.05;

    println!("\n=== PRE-COMMITTED LAYER 4 GATES ===");
    println!(
        "1. No regressions (slots={}<=256, ratio={:.2}x, late={:.2} us/at, coop={}, anc_ck={}, hops={}): {}",
        full_slots, full_ratio, full_late_us, full_coop, full_anc_ck, full_max_hops,
        if g1 { "PASS" } else { "FAIL" }
    );
    println!(
        "2. Face-based behavior (post_harm {:.3} vs {:.3}, pair_repeat {:.2}% vs {:.2}%): {}",
        full_post_harm, no_face_post_harm, full_pair_rate * 100.0, no_face_pair_rate * 100.0,
        if g2 { "PASS" } else { "NULL" }
    );
    println!(
        "3. Emergent signaling (I={:.5} bits >= 0.01, |appA-appB|={:.2}% >= 2%): {}",
        full_mi, full_lis_diff * 100.0,
        if g3 { "PASS" } else { "NULL" }
    );
    println!(
        "4. Surface mark clustering (marked {:.1}% vs unmarked {:.1}%, active={}): {}",
        full_marked_pct * 100.0, full_unmarked_pct * 100.0, full_active_marked,
        if g4 { "PASS" } else { "NULL" }
    );
}

fn print_layer5_summary(reports: &[layer5::Layer5WorldReport], n_seeds: usize) {
    println!(
        "\n=== LAYER 5 AGGREGATE BY CONDITION ({} runs, {} seed(s)) ===",
        reports.len(),
        n_seeds
    );
    let mut full_slots = 0usize;
    let mut full_ratio = 0.0f64;
    let mut full_late_us = 0.0f64;
    let mut full_coop = 0u64;
    let mut full_anc_ck = 0usize;
    let mut full_max_hops = 0u32;
    let mut full_persisted = 0usize;
    let mut full_mean_end = 0.0f64;
    let mut full_food_gives = 0u64;
    let mut full_ate5 = 0u64;
    let mut full_recip = 0u64;
    let mut full_pair_rate = 0.0f64;
    let mut full_post_harm = 0.0f64;
    let mut no_give_persisted = 0usize;
    let mut no_give_mean_end = 0.0f64;
    let mut no_cf_persisted = 0usize;
    let mut no_cf_mean_end = 0.0f64;
    let mut no_face_pair_rate = 0.0f64;
    let mut no_face_post_harm = 0.0f64;
    let mut no_face_recip = 0u64;
    let mut full_mi = 0.0f64;
    let mut full_lis_diff = 0.0f64;
    let mut full_beats_surv_control = false;

    for cond in Layer5Condition::ALL {
        let sub: Vec<_> = reports.iter().filter(|r| r.condition == cond.name()).collect();
        if sub.is_empty() {
            continue;
        }
        let n = sub.len() as f64;
        let persisted = sub.iter().filter(|r| r.final_living > 0).count();
        let mean_end = sub.iter().map(|r| r.final_living as f64).sum::<f64>() / n;
        let births: u64 = sub.iter().map(|r| r.total_births).sum();
        let best_gen = sub.iter().map(|r| r.max_generation).max().unwrap_or(0);
        let max_slots = sub.iter().map(|r| r.final_body_vec_len).max().unwrap_or(0);
        let coop_f: u64 = sub.iter().map(|r| r.total_large_fauna_coop_kills).sum();
        let coop_b: u64 = sub.iter().map(|r| r.total_heavy_boulder_coop_moves).sum();
        let anc_ck: usize = sub.iter().map(|r| r.final_ancestor_chunks_active).sum();
        let max_hops = sub.iter().map(|r| r.max_cultural_hops).max().unwrap_or(0);
        let gives: u64 = sub.iter().map(|r| r.total_gives).sum();
        let fgives: u64 = sub.iter().map(|r| r.total_food_gives).sum();
        let dgives: u64 = sub.iter().map(|r| r.gives_to_distressed).sum();
        let ate5: u64 = sub.iter().map(|r| r.receiver_ate_within_5).sum();
        let recip: u64 = sub.iter().map(|r| r.reciprocal_pairs).sum();
        let ds: u64 = sub.iter().map(|r| r.deaths_starvation).sum();
        let dh: u64 = sub.iter().map(|r| r.deaths_hypothermia).sum();
        let di: u64 = sub.iter().map(|r| r.deaths_injury).sum();
        let doa: u64 = sub.iter().map(|r| r.deaths_old_age).sum();
        let e_cnt = sub.iter().filter(|r| r.early_us_per_agent_tick > 0.0).count().max(1) as f64;
        let l_cnt = sub.iter().filter(|r| r.late_us_per_agent_tick > 0.0).count().max(1) as f64;
        let e_us = sub.iter().map(|r| r.early_us_per_agent_tick).sum::<f64>() / e_cnt;
        let l_us = sub.iter().map(|r| r.late_us_per_agent_tick).sum::<f64>() / l_cnt;
        let ratio = if e_us > 0.0 { l_us / e_us } else { 0.0 };
        let pr_hits: u64 = sub.iter().map(|r| r.pair_repeat_hits).sum();
        let pr_tot: u64 = sub.iter().map(|r| r.pair_repeat_total).sum();
        let pair_rate = if pr_tot > 0 { pr_hits as f64 / pr_tot as f64 } else { 0.0 };
        let ph_sum: f64 = sub.iter().map(|r| r.post_harm_dist_sum).sum();
        let ph_cnt: u64 = sub.iter().map(|r| r.post_harm_dist_cnt).sum();
        let ph_dist = if ph_cnt > 0 { ph_sum / ph_cnt as f64 } else { 0.0 };
        let strikes: u64 = sub.iter().map(|r| r.agent_strikes_total).sum();
        let sig_a: u64 = sub.iter().map(|r| r.signals_emitted_a).sum();
        let sig_b: u64 = sub.iter().map(|r| r.signals_emitted_b).sum();
        let sig_h: u64 = sub.iter().map(|r| r.signals_heard).sum();
        let marks: u64 = sub.iter().map(|r| r.marks_made).sum();

        println!(
            "{:<18}: persisted={}/{} end={:.1} births={} bgen={} slots={} | coop={}({}/{}) anc_ck={} hops={} | give={}(food={},dist={},ate5={},rec={}) | strikes={} pair={:.1}% ph5={:.2} | sig={}/{} hrd={} mrk={} | deaths[S={} H={} I={} O={}] | speed {:.2}->{:.2} ({:.2}x)",
            cond.name(),
            persisted,
            sub.len(),
            mean_end,
            births,
            best_gen,
            max_slots,
            coop_f + coop_b,
            coop_f,
            coop_b,
            anc_ck,
            max_hops,
            gives,
            fgives,
            dgives,
            ate5,
            recip,
            strikes,
            pair_rate * 100.0,
            ph_dist,
            sig_a,
            sig_b,
            sig_h,
            marks,
            ds,
            dh,
            di,
            doa,
            e_us,
            l_us,
            ratio
        );

        match cond {
            Layer5Condition::Full => {
                full_slots = max_slots;
                full_ratio = ratio;
                full_late_us = l_us;
                full_coop = coop_f + coop_b;
                full_anc_ck = anc_ck;
                full_max_hops = max_hops;
                full_persisted = persisted;
                full_mean_end = mean_end;
                full_food_gives = fgives;
                full_ate5 = ate5;
                full_recip = recip;
                full_pair_rate = pair_rate;
                full_post_harm = ph_dist;
            }
            Layer5Condition::NoGive => {
                no_give_persisted = persisted;
                no_give_mean_end = mean_end;
            }
            Layer5Condition::NoCombinedForce => {
                no_cf_persisted = persisted;
                no_cf_mean_end = mean_end;
            }
            Layer5Condition::NoFaceMemory => {
                no_face_pair_rate = pair_rate;
                no_face_post_harm = ph_dist;
                no_face_recip = recip;
            }
            Layer5Condition::NoSignals => {}
        }
    }

    // Paired win rates vs controls.
    println!("\n=== PAIRED MATCHED-SEED WIN RATES (full vs controls) ===");
    for other in [
        Layer5Condition::NoGive,
        Layer5Condition::NoSignals,
        Layer5Condition::NoFaceMemory,
        Layer5Condition::NoCombinedForce,
    ] {
        let mut ew = 0usize;
        let mut el = 0usize;
        let mut bw = 0usize;
        let mut bl = 0usize;
        for f in reports.iter().filter(|r| r.condition == "full") {
            if let Some(o) = reports
                .iter()
                .find(|r| r.preset == f.preset && r.seed == f.seed && r.condition == other.name())
            {
                if f.final_living > o.final_living {
                    ew += 1;
                } else if f.final_living < o.final_living {
                    el += 1;
                }
                if f.total_births > o.total_births {
                    bw += 1;
                } else if f.total_births < o.total_births {
                    bl += 1;
                }
            }
        }
        if matches!(other, Layer5Condition::NoGive | Layer5Condition::NoCombinedForce) && ew > el {
            full_beats_surv_control = true;
        }
        println!(
            "full vs {:<18}: end_pop {}W/{}L | births {}W/{}L",
            other.name(),
            ew,
            el,
            bw,
            bl
        );
    }

    let fsub: Vec<_> = reports.iter().filter(|r| r.condition == "full").collect();
    if !fsub.is_empty() {
        let gives: u64 = fsub.iter().map(|r| r.total_gives).sum();
        let fgives: u64 = fsub.iter().map(|r| r.total_food_gives).sum();
        let dgives: u64 = fsub.iter().map(|r| r.gives_to_distressed).sum();
        let ate5: u64 = fsub.iter().map(|r| r.receiver_ate_within_5).sum();
        let recip: u64 = fsub.iter().map(|r| r.reciprocal_pairs).sum();
        let ate5_pct = if fgives > 0 {
            ate5 as f64 * 100.0 / fgives as f64
        } else {
            0.0
        };
        println!("\n=== PHYSICAL TRANSFER & RECIPROCITY AUDIT (`full`) ===");
        println!(
            "  gives={} | food_gives={} | to_distressed={} | ate_within_5={}/{} ({:.1}%) | reciprocal_pairs={}",
            gives, fgives, dgives, ate5, fgives, ate5_pct, recip
        );

        let dp_sum: f64 = fsub.iter().map(|r| r.dist_pos_face_sum).sum();
        let dp_cnt: u64 = fsub.iter().map(|r| r.dist_pos_face_cnt).sum();
        let dn_sum: f64 = fsub.iter().map(|r| r.dist_neg_face_sum).sum();
        let dn_cnt: u64 = fsub.iter().map(|r| r.dist_neg_face_cnt).sum();
        let alive_runs = fsub.iter().filter(|r| r.final_living > 0).count().max(1) as f64;
        let mean_kf = fsub.iter().filter(|r| r.final_living > 0).map(|r| r.mean_known_faces).sum::<f64>() / alive_runs;
        let mean_pf = fsub.iter().filter(|r| r.final_living > 0).map(|r| r.mean_pos_faces).sum::<f64>() / alive_runs;
        let mean_nf = fsub.iter().filter(|r| r.final_living > 0).map(|r| r.mean_neg_faces).sum::<f64>() / alive_runs;
        println!("\n=== FACE ASSOCIATION AUDIT (`full`) ===");
        println!(
            "  surviving mean faces: known={:.2} pos={:.2} neg={:.2}",
            mean_kf, mean_pf, mean_nf
        );
        println!(
            "  mean dist while visible: pos_face={:.3} (n={}) vs neg_face={:.3} (n={})",
            if dp_cnt > 0 { dp_sum / dp_cnt as f64 } else { 0.0 },
            dp_cnt,
            if dn_cnt > 0 { dn_sum / dn_cnt as f64 } else { 0.0 },
            dn_cnt
        );
        println!(
            "  5-tick post-harm separation: full={:.3} vs no_face_memory={:.3} | pair_repeat: full={:.2}% vs no_face_memory={:.2}% | recip: full={} vs no_face_memory={}",
            full_post_harm,
            no_face_post_harm,
            full_pair_rate * 100.0,
            no_face_pair_rate * 100.0,
            full_recip,
            no_face_recip
        );

        let mut agg_ct = [[0u64; 2]; 4];
        for r in &fsub {
            for c in 0..4 {
                agg_ct[c][0] += r.ctx_token_counts[c][0];
                agg_ct[c][1] += r.ctx_token_counts[c][1];
            }
        }
        full_mi = compute_mutual_info_bits(&agg_ct);
        let tot_a = (agg_ct[0][0] + agg_ct[1][0] + agg_ct[2][0] + agg_ct[3][0]).max(1) as f64;
        let tot_b = (agg_ct[0][1] + agg_ct[1][1] + agg_ct[2][1] + agg_ct[3][1]).max(1) as f64;
        let la_app: u64 = fsub.iter().map(|r| r.listener_a_approach).sum();
        let la_ret: u64 = fsub.iter().map(|r| r.listener_a_retreat).sum();
        let la_tot: u64 = fsub.iter().map(|r| r.listener_a_total).sum();
        let lb_app: u64 = fsub.iter().map(|r| r.listener_b_approach).sum();
        let lb_ret: u64 = fsub.iter().map(|r| r.listener_b_retreat).sum();
        let lb_tot: u64 = fsub.iter().map(|r| r.listener_b_total).sum();
        let app_a = if la_tot > 0 { la_app as f64 / la_tot as f64 } else { 0.0 };
        let ret_a = if la_tot > 0 { la_ret as f64 / la_tot as f64 } else { 0.0 };
        let app_b = if lb_tot > 0 { lb_app as f64 / lb_tot as f64 } else { 0.0 };
        let ret_b = if lb_tot > 0 { lb_ret as f64 / lb_tot as f64 } else { 0.0 };
        let da_sum: f64 = fsub.iter().map(|r| r.lis_a_d5_sum).sum();
        let da_cnt: u64 = fsub.iter().map(|r| r.lis_a_d5_cnt).sum();
        let db_sum: f64 = fsub.iter().map(|r| r.lis_b_d5_sum).sum();
        let db_cnt: u64 = fsub.iter().map(|r| r.lis_b_d5_cnt).sum();
        let d5_a = if da_cnt > 0 { da_sum / da_cnt as f64 } else { 0.0 };
        let d5_b = if db_cnt > 0 { db_sum / db_cnt as f64 } else { 0.0 };
        full_lis_diff = (app_a - app_b).abs();

        println!("\n=== SIGNAL GROUNDING & LISTENER AUDIT (`full`) ===");
        println!("  Pooled I(Context; Token) = {:.5} bits", full_mi);
        let labels = ["large_fauna", "nutritious ", "inj_or_cold", "other      "];
        for c in 0..4 {
            println!(
                "  {} : A={:>6} ({:>5.1}%) | B={:>6} ({:>5.1}%)",
                labels[c],
                agg_ct[c][0],
                agg_ct[c][0] as f64 * 100.0 / tot_a,
                agg_ct[c][1],
                agg_ct[c][1] as f64 * 100.0 / tot_b
            );
        }
        println!(
            "  listener 1-tick vs A (n={}): approach={:.1}% retreat={:.1}% | d(t+5)-d(t)={:+.3} (n={})",
            la_tot, app_a * 100.0, ret_a * 100.0, d5_a, da_cnt
        );
        println!(
            "  listener 1-tick vs B (n={}): approach={:.1}% retreat={:.1}% | d(t+5)-d(t)={:+.3} (n={}) | |appA-appB|={:.2}%",
            lb_tot, app_b * 100.0, ret_b * 100.0, d5_b, db_cnt, full_lis_diff * 100.0
        );

        let mk_tot: u64 = fsub.iter().map(|r| r.active_marked_end).sum();
        let mk_use: u64 = fsub.iter().map(|r| r.marked_near_useful_end).sum();
        let um_tot: u64 = fsub.iter().map(|r| r.unmarked_total_end).sum();
        let um_use: u64 = fsub.iter().map(|r| r.unmarked_near_useful_end).sum();
        let mk_pct = if mk_tot > 0 { mk_use as f64 / mk_tot as f64 } else { 0.0 };
        let um_pct = if um_tot > 0 { um_use as f64 / um_tot as f64 } else { 0.0 };
        println!("\n=== SURFACE MARK CLUSTERING AUDIT (`full`, tick 12,000) ===");
        println!(
            "  marked near useful: {}/{} ({:.1}%) vs unmarked durable near useful: {}/{} ({:.1}%)",
            mk_use, mk_tot, mk_pct * 100.0, um_use, um_tot, um_pct * 100.0
        );
    }

    let g1 = full_slots <= 256
        && (full_ratio <= 1.40 || full_late_us < 6.0)
        && full_coop > 0
        && full_anc_ck > 0
        && full_max_hops >= 2;
    let ate_ratio = if full_food_gives > 0 {
        full_ate5 as f64 / full_food_gives as f64
    } else {
        0.0
    };
    let beats_surv = full_persisted > no_give_persisted
        || full_persisted > no_cf_persisted
        || full_mean_end > no_give_mean_end
        || full_mean_end > no_cf_mean_end
        || full_beats_surv_control;
    let g2 = full_food_gives > 0 && ate_ratio >= 0.20 && beats_surv;
    let g3 = full_mi >= 0.01 && full_lis_diff >= 0.02;
    let g4 = full_post_harm > no_face_post_harm + 0.10
        || full_pair_rate > no_face_pair_rate + 0.01
        || (full_recip >= 10 && full_recip as f64 >= (no_face_recip as f64) * 1.20);

    println!("\n=== PRE-COMMITTED LAYER 5 GATES ===");
    println!(
        "1. No regressions (slots={}<=256, ratio={:.2}x, late={:.2} us/at, coop={}, anc_ck={}, hops={}): {}",
        full_slots, full_ratio, full_late_us, full_coop, full_anc_ck, full_max_hops,
        if g1 { "PASS" } else { "FAIL" }
    );
    println!(
        "2. Transfer & survival (food_gives={}, ate5={:.1}%>=20%, persisted {}/{} vs no_give {}/{}, no_cf {}/{}): {}",
        full_food_gives, ate_ratio * 100.0, full_persisted, n_seeds * 10, no_give_persisted, n_seeds * 10, no_cf_persisted, n_seeds * 10,
        if g2 { "PASS" } else { "NULL" }
    );
    println!(
        "3. Emergent signaling (I={:.5} bits >= 0.01, |appA-appB|={:.2}% >= 2%): {}",
        full_mi, full_lis_diff * 100.0,
        if g3 { "PASS" } else { "NULL" }
    );
    println!(
        "4. Reciprocity & face grouping (ph5 {:.3} vs {:.3}, pair {:.2}% vs {:.2}%, recip {} vs {}): {}",
        full_post_harm, no_face_post_harm, full_pair_rate * 100.0, no_face_pair_rate * 100.0, full_recip, no_face_recip,
        if g4 { "PASS" } else { "NULL" }
    );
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
        scan_dir(&manifest_dir.join("../env_v2/src"), &mut hits);
        scan_dir(&manifest_dir.join("../macro_sketch/src"), &mut hits);
        scan_dir(&manifest_dir.join("../living/src"), &mut hits);
        scan_dir(&manifest_dir.join("../watch/src"), &mut hits);
        assert!(
            hits.is_empty(),
            "First Rule violation(s) found:\n{}",
            hits.join("\n")
        );
    }

    #[test]
    fn v2_mind_zero_phase1_domain_imports() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let v2_dir = manifest_dir.join("../mind_core/src/v2");
        let banned = ["crate::idea", "ActionTemplate", "sit::", "eff::", "world_core"];
        let mut hits = Vec::new();
        for entry in fs::read_dir(&v2_dir).expect("failed reading mind_core/src/v2").flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                let text = fs::read_to_string(&path).expect("failed reading v2 file");
                for &pat in &banned {
                    if text.contains(pat) {
                        hits.push(format!("{}: banned Phase-1/domain reference '{}'", path.display(), pat));
                    }
                }
            }
        }
        assert!(
            hits.is_empty(),
            "v2 mind domain-boundary violation(s):\n{}",
            hits.join("\n")
        );
    }
}
