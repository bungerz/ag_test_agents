//! Multi-world suite for the v2 `MacroHumanMind`: eight experiments on matched worlds,
//! paired statistics against every control, and the pass marks fixed in `HISTORY.md`.

use crate::doings::Wilderness;
use crate::layer2::{live_in, settle_founders};
use crate::layer4::compute_mutual_info_bits;
use crate::parallel::run_parallel;
use crate::runner::MindKind;
use crate::v2_life::{agent_seed, live, LifeTally};
use crate::v2_records::{paired_difference, Comparison, Record, Records};
use env_v2::{
    AlienChemistryEnv, AlienRegime, CoopFrontierEnv, CrisisFrontierEnv, MacroArenaEnv, MAX_ARENA_POP,
    MAX_COOP_POP, MAX_CRISIS_POP,
};
use mind_core::v2::{MacroHumanMind, MacroMindConfig, UniversalMind, UniversalObservation};
use std::collections::BTreeMap;
use std::time::Instant;
use world_core::scales::{MAX_LIVING_BODIES, YEAR_TICKS};
use world_core::{Dna, World, WorldPreset};

const SALIENT_DIMS: [usize; 4] = [4, 9, 11, 14];
const WILDERNESS_FOUNDERS: usize = 20;
/// The long run: both minds settle the same lands with the same founders for 25 years.
const LONG_RUN_FOUNDERS: usize = 24;
const LONG_RUN_TICKS: u32 = 12_000;
/// The speed limit in microseconds per person per tick.
const SPEED_LIMIT: f64 = 15.0;

/// Which worlds, seeds, experiments and conditions to run.
#[derive(Clone, Debug, Default)]
pub struct V2Opts {
    pub seeds: usize,
    /// First seed index. Development uses 0..; final verdicts use indices never run before.
    pub seed_offset: usize,
    /// When set, only experiments whose name is listed here are run. Otherwise all but the long run.
    pub benches: Option<String>,
    /// When set, only the condition with this exact name is run.
    pub only: Option<String>,
}

/// What a condition changes about the world (never about the mind).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum WorldChange {
    None,
    NoSounds,
    /// Sounds can be made at the usual cost, but nobody hears them.
    NoHearing,
    NoMarks,
    /// Nobody can see how full a plant is.
    NoEyes,
}

#[derive(Clone, Copy)]
struct Condition {
    name: &'static str,
    /// `None` is the random baseline.
    mind: Option<MacroMindConfig>,
    world: WorldChange,
}

#[derive(Clone, Copy)]
struct Job {
    bench: &'static str,
    condition: Condition,
    preset: Option<usize>,
    seed_idx: usize,
}

fn conditions(bench: &str) -> Vec<Condition> {
    let all = MacroMindConfig::default();
    let mind = |name, mind| Condition { name, mind: Some(mind), world: WorldChange::None };
    let world = |name, world| Condition { name, mind: Some(all), world };
    let full = mind("full", all);
    let random = Condition { name: "random", mind: None, world: WorldChange::None };
    let no_salience = mind("no_salience", MacroMindConfig { enable_salience: false, ..all });
    let no_faces = mind("no_face_models", MacroMindConfig { enable_face_models: false, ..all });
    let no_habits = mind("no_habits", MacroMindConfig { enable_habits: false, ..all });
    let with_skills = mind("with_skills", MacroMindConfig { enable_routines: true, ..all });
    let no_satiety = mind("no_satiety", MacroMindConfig { enable_satiety: false, ..all });
    let no_doubt = mind("no_doubt", MacroMindConfig { enable_learned_doubt: false, ..all });
    let no_effort = mind("no_effort", MacroMindConfig { enable_felt_effort: false, ..all });
    let no_social = mind("no_social_obs", MacroMindConfig { enable_social_obs: false, ..all });
    match bench {
        "alien" => vec![full, no_salience, random],
        "migration" => vec![full],
        "wilderness" => vec![full, random],
        "long_run" => vec![full, Condition { name: PHASE_1, ..random }, random],
        "arena" => vec![full, no_faces, no_habits, random],
        "arena_multigen" => vec![full, no_social, no_habits, with_skills, random],
        "wilderness_multigen" => {
            let no_eyes = world("no_eyes", WorldChange::NoEyes);
            let no_results = mind("no_results", MacroMindConfig { enable_results: false, ..all });
            vec![
                full, no_eyes, no_results, no_social, with_skills, no_satiety, no_doubt, no_effort, random,
            ]
        }
        "crisis" => vec![
            full,
            no_social,
            world("no_signals", WorldChange::NoSounds),
            world("no_hearing", WorldChange::NoHearing),
            world("no_marks", WorldChange::NoMarks),
            no_habits,
            with_skills,
            random,
        ],
        "coop_frontier" => vec![
            full,
            world("no_signals", WorldChange::NoSounds),
            world("no_hearing", WorldChange::NoHearing),
            random,
        ],
        _ => Vec::new(),
    }
}

/// The older mind, with senses and actions written by hand: a measuring stick, not a rival.
const PHASE_1: &str = "phase_1";

pub const BENCHES: [&str; 9] = [
    "alien",
    "migration",
    "wilderness",
    "arena",
    "arena_multigen",
    "wilderness_multigen",
    "crisis",
    "coop_frontier",
    "long_run",
];

fn common_metrics(t: &LifeTally) -> BTreeMap<String, f64> {
    [
        ("lives", t.lives),
        ("ticks_lived", t.ticks_lived),
        ("born_lives", t.born_lives),
        ("born_ticks", t.born_ticks),
        ("births", t.births),
        ("max_generation", t.max_generation as u64),
        ("end_living", t.end_living),
        ("starved", t.starved),
        ("froze", t.froze),
        ("injured", t.injured),
        ("old_age", t.old_age),
        ("concepts", t.concepts),
        ("habits", t.habits),
        ("habit_fires", t.habit_fires),
        ("routines", t.routines),
        ("routine_fires", t.routine_fires),
        ("decisions", t.habit_fires + t.routine_fires + t.deliberate_fires),
        ("social_priors", t.social_priors),
        ("calm", t.calm),
        ("calm_rest", t.calm_rest),
    ]
    .map(|(k, v)| (k.to_string(), v as f64))
    .into()
}

fn world_seed(job: &Job) -> u64 {
    let s = job.seed_idx as u64;
    let (base, step) = match job.bench {
        "alien" => (0x2a11_e000_0000_0000u64, 7919),
        "migration" => (0x2b22_0000_0000_0000, 10_007),
        "arena" => (0x2d44_0000_0000_0000, 12_347),
        "arena_multigen" => (0x2e55_0000_0000_0000, 15_401),
        "crisis" => (0x3a77_0000_0000_0000, 17_389),
        "coop_frontier" => (0x4b99_0000_0000_0000, 1777),
        "wilderness" => (0x2c33_0000_0000_0000, 1_000_003),
        "long_run" => (0x4b88_0000_0000_0000, 1_000_003),
        _ => (0x2f66_0000_0000_0000, 1_000_003),
    };
    let preset_step = if job.bench == "wilderness" { 1009 } else { 1031 };
    base.wrapping_add(s.wrapping_mul(step))
        .wrapping_add(job.preset.unwrap_or(0) as u64 * preset_step)
}

fn settle_wilderness(job: &Job, seed: u64) -> World {
    let mut world = World::new(48, 48, WorldPreset::ALL[job.preset.unwrap_or(0)], seed);
    let multigen = job.bench == "wilderness_multigen";
    if multigen {
        world.enable_reproduction = true;
    }
    let (cx, cy) = (world.width as i32 / 2, world.height as i32 / 2);
    for _ in 0..WILDERNESS_FOUNDERS {
        let dna = Dna::sample_baseline(&mut world.rng);
        let x = (cx + world.rng.next_range_usize(17) as i32 - 8).clamp(0, world.width as i32 - 1);
        let y = (cy + world.rng.next_range_usize(17) as i32 - 8).clamp(0, world.height as i32 - 1);
        let slot = world.spawn_body(x as usize, y as usize, dna, true);
        if multigen {
            world.bodies[slot].repro_cooldown = world.rng.next_range_usize(200) as u32;
        }
    }
    world
}

fn run_job(job: &Job) -> Record {
    let seed = world_seed(job);
    let mind = job.condition.mind;
    let change = job.condition.world;
    let mut extra: Vec<(&str, f64)> = Vec::new();
    let mut metrics = match job.bench {
        "migration" => run_migration(seed),
        "alien" => {
            let mut env = AlienChemistryEnv::new(12, AlienRegime::RegimeA, seed);
            let tally = live(&mut env, mind, 12, 600, seed);
            for a in &env.agents {
                extra.push(("energy_gained", a.total_energy_gained as f64));
                extra.push(("toxic", a.total_toxic_hits as f64));
                extra.push(("detox", a.total_detoxes as f64));
            }
            let salient: f64 = SALIENT_DIMS.iter().map(|&k| tally.salience[k]).sum();
            extra.push(("salience_f4", tally.salience[4]));
            extra.push(("salience_f9", tally.salience[9]));
            extra.push(("salience_f11", tally.salience[11]));
            extra.push(("salience_f14", tally.salience[14]));
            extra.push(("salience_rest", (tally.salience.iter().sum::<f64>() - salient) / 12.0));
            common_metrics(&tally)
        }
        "arena" | "arena_multigen" => {
            let multigen = job.bench == "arena_multigen";
            let mut env = MacroArenaEnv::new(16, seed);
            env.enable_reproduction = multigen;
            let ticks = if multigen { 2400 } else { 1000 };
            let tally = live(&mut env, mind, MAX_ARENA_POP, ticks, seed);
            let s = &env.stats;
            extra.push(("coop", s.coop_extractions as f64));
            extra.push(("coop_born", s.coop_gen1_plus as f64));
            extra.push(("solo", s.solo_extractions as f64));
            extra.push(("gives", s.total_gives as f64));
            extra.push(("reciprocal", s.reciprocal_pairs as f64));
            extra.push(("strikes", s.total_strikes as f64));
            push_sound_counts(&mut extra, &s.ctx_token_counts);
            common_metrics(&tally)
        }
        "crisis" => {
            let mut env = CrisisFrontierEnv::new(16, seed);
            env.enable_signals = change != WorldChange::NoSounds;
            env.enable_hearing = change != WorldChange::NoHearing;
            env.enable_marks = change != WorldChange::NoMarks;
            env.enable_reproduction = true;
            let tally = live(&mut env, mind, MAX_CRISIS_POP, 1200, seed);
            let s = &env.stats;
            extra.push(("windfalls", s.windfalls_harvested as f64));
            extra.push(("hazard_hits", s.hazard_hits as f64));
            extra.push(("marks", s.marks_placed as f64));
            push_sound_counts(&mut extra, &s.ctx_token_counts);
            common_metrics(&tally)
        }
        "coop_frontier" => {
            let mut env = CoopFrontierEnv::new(16, seed);
            env.enable_signals = change != WorldChange::NoSounds;
            env.enable_hearing = change != WorldChange::NoHearing;
            env.enable_reproduction = true;
            let tally = live(&mut env, mind, MAX_COOP_POP, 1200, seed);
            let s = &env.stats;
            extra.push(("coop", s.coop_extractions as f64));
            extra.push(("solo", s.solo_quarry_attempts as f64));
            extra.push(("hazard_hits", s.hazard_hits as f64));
            extra.push(("gives", s.total_gives as f64));
            push_sound_counts(&mut extra, &s.ctx_token_counts);
            common_metrics(&tally)
        }
        "long_run" => {
            let preset = WorldPreset::ALL[job.preset.unwrap_or(0)];
            let mut land = Wilderness::new(settle_founders(preset, seed, LONG_RUN_FOUNDERS));
            let mut metrics = if job.condition.name == PHASE_1 {
                let (kind, n) = (MindKind::GrowingIdea, LONG_RUN_FOUNDERS);
                let r = live_in(&mut land, preset, seed, kind, n, LONG_RUN_TICKS);
                let lived = (r.mean_living * LONG_RUN_TICKS as f32).round() as f64;
                [
                    ("lives", (n as u64 + r.total_births) as f64),
                    ("ticks_lived", lived),
                    ("births", r.total_births as f64),
                    ("max_generation", r.max_generation as f64),
                    ("end_living", r.final_living as f64),
                ]
                .map(|(k, v)| (k.to_string(), v))
                .into()
            } else {
                common_metrics(&live(&mut land, mind, MAX_LIVING_BODIES, LONG_RUN_TICKS as u64, seed))
            };
            metrics.insert("years".to_string(), land.world.tick as f64 / YEAR_TICKS as f64);
            extra.extend(land.metrics());
            metrics
        }
        _ => {
            let mut land = Wilderness::new(settle_wilderness(job, seed));
            land.world.enable_fullness_sight = change != WorldChange::NoEyes;
            let (slots, ticks) = if job.bench == "wilderness_multigen" {
                (MAX_LIVING_BODIES, 3600)
            } else {
                (WILDERNESS_FOUNDERS, 1440)
            };
            let tally = live(&mut land, mind, slots, ticks, seed);
            extra.extend(land.metrics());
            common_metrics(&tally)
        }
    };
    for (k, v) in extra {
        *metrics.entry(k.to_string()).or_insert(0.0) += v;
    }
    let preset = job.preset.map(|p| WorldPreset::ALL[p].name()).unwrap_or("-");
    Record {
        bench: job.bench.to_string(),
        condition: job.condition.name.to_string(),
        world: format!("{preset}#{}", job.seed_idx),
        metrics,
    }
}

const SOUND_KEYS: [[&str; 2]; 4] = [
    ["sound_0a", "sound_0b"],
    ["sound_1a", "sound_1b"],
    ["sound_2a", "sound_2b"],
    ["sound_3a", "sound_3b"],
];

fn push_sound_counts(extra: &mut Vec<(&str, f64)>, counts: &[[u64; 2]; 4]) {
    for (keys, row) in SOUND_KEYS.iter().zip(counts) {
        extra.push((keys[0], row[0] as f64));
        extra.push((keys[1], row[1] as f64));
    }
}

/// Adults raised in regime A move to the inverted regime B, next to blank newborns.
fn run_migration(seed: u64) -> BTreeMap<String, f64> {
    const GROUP: usize = 16;
    let mut out: BTreeMap<String, f64> = BTreeMap::new();
    let mut add = |key: &str, v: f64| *out.entry(key.to_string()).or_insert(0.0) += v;
    // Choices made by habit, as part of a skill, and in all.
    let fires = |minds: &[MacroHumanMind]| -> [f64; 3] {
        minds.iter().map(UniversalMind::telemetry).fold([0.0; 3], |[h, r, n], t| {
            let automatic = t.habit_fires + t.routine_fires;
            [
                h + t.habit_fires as f64,
                r + t.routine_fires as f64,
                n + (automatic + t.deliberate_fires) as f64,
            ]
        })
    };
    let mut obs = UniversalObservation::default();
    let mut step = |env: &mut AlienChemistryEnv, minds: &mut [MacroHumanMind], seed: u64, t: u64| {
        for (i, mind) in minds.iter_mut().enumerate() {
            env.fill_observation(i, &mut obs);
            let choice = mind.decide(&obs, agent_seed(seed, t, i % GROUP));
            env.apply_action(i, obs.options[choice]);
        }
        env.step_end();
        for (i, mind) in minds.iter_mut().enumerate() {
            env.fill_observation(i, &mut obs);
            mind.observe_outcome(&obs);
        }
    };

    let mut env = AlienChemistryEnv::new(GROUP, AlienRegime::RegimeA, seed);
    env.keep_alive_floor = true;
    let mut minds: Vec<MacroHumanMind> = (0..GROUP).map(|_| MacroHumanMind::new()).collect();
    let mut before = [0.0; 3];
    for t in 0..400 {
        if t == 250 {
            before = fires(&minds);
        }
        step(&mut env, &mut minds, seed, t);
    }
    let after = fires(&minds);
    add("late_a_habits", after[0] - before[0]);
    add("late_a_skills", after[1] - before[1]);
    add("late_a_decisions", after[2] - before[2]);
    add("people", GROUP as f64);
    add("calm_surprise", minds.iter().map(|m| m.telemetry().surprise_ema as f64).sum());

    let mut env = AlienChemistryEnv::new(GROUP * 2, AlienRegime::RegimeB, seed ^ 0x5555);
    env.keep_alive_floor = true;
    for a in &mut env.agents[..GROUP] {
        a.age_ticks = 780;
    }
    minds.extend((0..GROUP).map(|_| MacroHumanMind::new()));
    let start = fires(&minds[..GROUP]);
    let mut peak = [0.0f64; GROUP];
    for t in 0..450 {
        let net = |env: &AlienChemistryEnv| -> [f64; 2] {
            let sum = |range: std::ops::Range<usize>| {
                env.agents[range]
                    .iter()
                    .map(|a| a.total_nourish_hits as f64 - a.total_toxic_hits as f64)
                    .sum()
            };
            [sum(0..GROUP), sum(GROUP..2 * GROUP)]
        };
        let had = net(&env);
        step(&mut env, &mut minds, seed ^ 0x9999, t);
        let has = net(&env);
        if t < 40 {
            for (p, m) in peak.iter_mut().zip(&minds) {
                *p = p.max(m.telemetry().surprise_ema as f64);
            }
        }
        if t == 60 {
            let now = fires(&minds[..GROUP]);
            add("early_b_habits", now[0] - start[0]);
            add("early_b_skills", now[1] - start[1]);
            add("early_b_decisions", now[2] - start[2]);
        }
        if t < 150 {
            add("early_b_adult_net", has[0] - had[0]);
            add("early_b_newborn_net", has[1] - had[1]);
        } else if t >= 300 {
            add("late_b_adult_net", has[0] - had[0]);
            add("late_b_newborn_net", has[1] - had[1]);
        }
    }
    add("shock_surprise", peak.iter().sum());
    out
}

/// Microseconds per person per tick of the full mind, alone on one core.
/// The best of three runs: other programs on the machine can only make a run slower.
fn measure_speed(bench: &'static str) -> f64 {
    (0..3).map(|_| time_one_run(bench)).fold(f64::INFINITY, f64::min)
}

fn time_one_run(bench: &'static str) -> f64 {
    let jobs: Vec<Job> = (0..WorldPreset::ALL.len())
        .map(|p| Job { bench, condition: conditions(bench)[0], preset: Some(p), seed_idx: 0 })
        .collect();
    let (mut secs, mut ticks) = (0.0, 0.0);
    for job in &jobs {
        let seed = world_seed(job);
        let mut world = Wilderness::new(settle_wilderness(job, seed));
        let multigen = bench == "wilderness_multigen";
        let t0 = Instant::now();
        let (slots, span) =
            if multigen { (MAX_LIVING_BODIES, 3600) } else { (WILDERNESS_FOUNDERS, 1440) };
        ticks += live(&mut world, job.condition.mind, slots, span, seed).ticks_lived as f64;
        secs += t0.elapsed().as_secs_f64();
    }
    secs * 1e6 / ticks.max(1.0)
}

pub struct V2Report {
    pub records: Records,
    /// `(experiment, microseconds per person per tick)`
    speed: Vec<(&'static str, f64)>,
}

pub fn run_v2_suite(opts: &V2Opts) -> V2Report {
    let wanted = |name: &str| {
        opts.benches.as_deref().map_or(name != "long_run", |b| b.split(',').any(|x| x == name))
    };
    let mut jobs = Vec::new();
    for bench in BENCHES.into_iter().filter(|b| wanted(b)) {
        let presets: Vec<Option<usize>> = if bench.starts_with("wilderness") || bench == "long_run" {
            (0..WorldPreset::ALL.len()).map(Some).collect()
        } else {
            vec![None]
        };
        for condition in conditions(bench) {
            if opts.only.as_deref().is_some_and(|o| o != condition.name) {
                continue;
            }
            for seed_idx in opts.seed_offset..opts.seed_offset + opts.seeds.max(1) {
                for &preset in &presets {
                    jobs.push(Job { bench, condition, preset, seed_idx });
                }
            }
        }
    }
    let records = Records(run_parallel(&jobs, run_job));
    // Speed is timed afterwards, with nothing else running.
    let speed = ["wilderness", "wilderness_multigen"]
        .into_iter()
        .filter(|b| wanted(b) && records.of(b, "full").next().is_some())
        .map(|b| (b, measure_speed(b)))
        .collect();
    V2Report { records, speed }
}

fn sound_information(r: &Records, bench: &str, condition: &str) -> f64 {
    let counts = SOUND_KEYS.map(|row| row.map(|k| r.sum(bench, condition, k) as u64));
    compute_mutual_info_bits(&counts)
}

fn pass(ok: bool, otherwise: &'static str) -> &'static str {
    if ok {
        "PASS"
    } else {
        otherwise
    }
}

pub fn print_v2_summary(report: &V2Report) {
    let r = &report.records;
    println!("=== MACRO-HUMAN V2 MULTI-WORLD SUITE ===");
    for bench in BENCHES {
        let names = r.conditions(bench);
        if names.is_empty() {
            continue;
        }
        println!("\n--- {} ({} worlds per condition) ---", bench, r.of(bench, names[0]).count());
        if bench == "migration" {
            print_migration(r);
            continue;
        }
        for &c in &names {
            print_condition(r, bench, c);
        }
        for &c in names.iter().filter(|&&c| c != "full") {
            if let Some(cmp) = Comparison::paired(r.of(bench, "full"), r.of(bench, c)) {
                println!("  full vs {c:<15}: {}", cmp.describe());
            }
        }
    }
    println!();
    for (bench, us) in &report.speed {
        println!("speed {bench:<20}: {us:.2} us per person per tick (one core)");
    }
    print_gates(report);
}

fn print_condition(r: &Records, bench: &str, c: &str) {
    let sum = |m: &str| r.sum(bench, c, m);
    print!(
        "  {c:<15}: life={:.1}t concepts={:.1} habits={:.1} habit_rate={:.1}% skills={:.1} skill_rate={:.1}%",
        r.ratio(bench, c, "ticks_lived", "lives"),
        r.ratio(bench, c, "concepts", "lives"),
        r.ratio(bench, c, "habits", "lives"),
        100.0 * r.ratio(bench, c, "habit_fires", "decisions"),
        r.ratio(bench, c, "routines", "lives"),
        100.0 * r.ratio(bench, c, "routine_fires", "decisions"),
    );
    if sum("births") > 0.0 || sum("end_living") > 0.0 {
        let lasting = r.of(bench, c).filter(|x| x.get("end_living") > 0.0).count();
        print!(
            " | lasting={lasting} births={} gen={} born_life={:.1}t priors={}",
            sum("births"),
            r.max(bench, c, "max_generation"),
            r.ratio(bench, c, "born_ticks", "born_lives"),
            sum("social_priors"),
        );
    }
    match bench {
        "alien" => print!(
            " | toxic={:.1} detox={:.1} salience f4={:.2} f9={:.2} f11={:.2} f14={:.2} rest={:.2}",
            r.ratio(bench, c, "toxic", "lives"),
            r.ratio(bench, c, "detox", "lives"),
            r.ratio(bench, c, "salience_f4", "lives"),
            r.ratio(bench, c, "salience_f9", "lives"),
            r.ratio(bench, c, "salience_f11", "lives"),
            r.ratio(bench, c, "salience_f14", "lives"),
            r.ratio(bench, c, "salience_rest", "lives"),
        ),
        "crisis" => print!(
            " | windfalls={} hazard_hits={} marks={} sound_info={:.5}",
            sum("windfalls"),
            sum("hazard_hits"),
            sum("marks"),
            sound_information(r, bench, c)
        ),
        "coop_frontier" => print!(
            " | coop={} solo={} hazard_hits={} gives={} sound_info={:.5}",
            sum("coop"),
            sum("solo"),
            sum("hazard_hits"),
            sum("gives"),
            sound_information(r, bench, c)
        ),
        "arena" | "arena_multigen" => print!(
            " | coop={} (born {}) solo={} gives={} recip={} strikes={} sound_info={:.5}",
            sum("coop"),
            sum("coop_born"),
            sum("solo"),
            sum("gives"),
            sum("reciprocal"),
            sum("strikes"),
            sound_information(r, bench, c)
        ),
        _ => print!(
            " | eats={} starved={} froze={} injured={} old={} rest_when_calm={:.1}%",
            sum("eats"),
            sum("starved"),
            sum("froze"),
            sum("injured"),
            sum("old_age"),
            100.0 * sum("calm_rest") / sum("calm").max(1.0)
        ),
    }
    println!();
    if bench.starts_with("wilderness") || bench == "long_run" {
        print_doings(r, bench, c);
    }
}

/// What people did with the land and with each other. Counts are per 1,000 ticks lived.
fn print_doings(r: &Records, bench: &str, c: &str) {
    let share = |a: &str, b: &str| 100.0 * r.ratio(bench, c, a, b);
    let often = |k: &str| 1000.0 * r.ratio(bench, c, k, "ticks_lived");
    println!(
        "  {:<15}  useless_bites={:.1}% of {:.0} empty_plant_strikes={:.1}% of {:.0} | shaped={:.1} bound={:.1} fires={:.2} shelters={:.1} marks={:.1} gives={:.1} (food {:.1}) joint: strikes={:.2} kills={:.3} lifts={:.3}",
        "",
        share("useless_bites", "bites"),
        often("bites"),
        share("empty_plant_strikes", "plant_strikes"),
        often("plant_strikes"),
        often("shaped"),
        often("bound"),
        often("fires"),
        often("shelters"),
        often("marks"),
        often("gives"),
        often("food_gives"),
        often("joint_strikes"),
        often("joint_kills"),
        often("joint_lifts"),
    );
    if r.sum(bench, c, "births") > 0.0 {
        let (grew, died) = (r.sum(bench, c, "grew_up"), r.sum(bench, c, "died_young"));
        println!(
            "  {:<15}  children who grow up={:.1}% | near each other and still near a season later={:.1}% (any two people {:.1}%)",
            "",
            100.0 * grew / (grew + died).max(1.0),
            share("near_pairs_still", "near_pairs"),
            share("all_pairs_near", "all_pairs"),
        );
    }
    if bench == "long_run" {
        let n = r.of(bench, c).count().max(1) as f64;
        println!("  {:<15}  people are there for {:.1} of 25 years on average", "", r.sum(bench, c, "years") / n);
    }
}

/// The five parts of the migration test.
struct Migration {
    /// Share of choices made by single habits and as part of skills, late in the old world
    /// and early in the new one.
    late_a: [f64; 2],
    early_b: [f64; 2],
    shock: f64,
    /// Good minus bad meals per person: adults early, adults late, newborns early, newborns late.
    net: [f64; 4],
}

impl Migration {
    fn read(r: &Records) -> Option<Self> {
        r.of("migration", "full").next()?;
        let ratio = |a: &str, b: &str| r.ratio("migration", "full", a, b);
        Some(Self {
            late_a: ["late_a_habits", "late_a_skills"].map(|k| ratio(k, "late_a_decisions")),
            early_b: ["early_b_habits", "early_b_skills"].map(|k| ratio(k, "early_b_decisions")),
            shock: ratio("shock_surprise", "calm_surprise"),
            net: ["early_b_adult_net", "late_b_adult_net", "early_b_newborn_net", "late_b_newborn_net"]
                .map(|k| ratio(k, "people")),
        })
    }

    fn second_nature(&self) -> f64 {
        self.late_a.iter().sum()
    }

    fn other_four_hold(&self) -> bool {
        self.shock >= 2.0
            && self.early_b.iter().sum::<f64>() < self.second_nature()
            && self.net[1] > self.net[0]
            && self.net[2] > self.net[0]
    }
}

fn print_migration(r: &Records) {
    let Some(m) = Migration::read(r) else { return };
    println!(
        "  second nature in old world: habits {:.1}% + skills {:.1}% -> just after moving: {:.1}% + {:.1}% | surprise x{:.2}",
        100.0 * m.late_a[0],
        100.0 * m.late_a[1],
        100.0 * m.early_b[0],
        100.0 * m.early_b[1],
        m.shock
    );
    println!(
        "  good minus bad meals: adults {:+.2} -> {:+.2} | newborns {:+.2} -> {:+.2}",
        m.net[0], m.net[1], m.net[2], m.net[3]
    );
}

/// Pass marks fixed in `HISTORY.md` before Phase 3.2 was written. Gate 1 (tests) is checked by cargo,
/// and the second half of gate 2 (at most 5% slower) by running the older program alongside.
fn print_gates(report: &V2Report) {
    let r = &report.records;
    let life = |bench: &str, c: &str| r.ratio(bench, c, "ticks_lived", "lives");
    let has = |bench: &str, c: &str| r.of(bench, c).next().is_some();
    let wild = "wilderness_multigen";
    println!("\n=== PHASE 3.3 GATES ===");
    if !report.speed.is_empty() {
        let ok = report.speed.iter().all(|(_, us)| *us < SPEED_LIMIT);
        println!("2. Limits (< {SPEED_LIMIT:.1} us in every wilderness run): {}", pass(ok, "FAIL"));
    }
    if has(wild, "full") {
        let n = r.of(wild, "full").count();
        let lasting = r.of(wild, "full").filter(|x| x.get("end_living") > 0.0).count();
        println!(
            "3. People last ({lasting} of {n} worlds, bar 20%): {}",
            pass(lasting * 5 >= n, "FAIL")
        );
    }
    if let Some(cmp) = Comparison::paired(r.of(wild, "full"), r.of(wild, "no_eyes")) {
        let share = |r: &Record| r.get("empty_plant_strikes") / r.get("plant_strikes").max(1.0);
        let (mean, ci) = paired_difference(r.of(wild, "full"), r.of(wild, "no_eyes"), &share);
        println!(
            "4. Eyes matter (strikes that hit an empty plant {:+.1}% [{:+.1}, {:+.1}], births {:+.1} [{:+.1}, {:+.1}]): {}",
            100.0 * mean,
            100.0 * ci.0,
            100.0 * ci.1,
            cmp.births.0,
            cmp.births.1 .0,
            cmp.births.1 .1,
            pass(ci.1 < 0.0 && cmp.births.1 .0 > 0.0, "FAIL")
        );
    }
    println!("5. Nothing we built does harm (skills are switched off, with_skills shows why):");
    for bench in [wild, "crisis"] {
        for other in ["no_social_obs", "with_skills"] {
            if let Some(cmp) = Comparison::paired(r.of(bench, "full"), r.of(bench, other)) {
                let verdict = pass(!cmp.worse_at_lasting(), "FAIL");
                println!("   {bench}: full vs {other} ({}): {verdict}", cmp.describe());
            }
        }
    }
    println!("6. Nothing lost (earlier gates at unchanged bars):");
    if let Some(m) = Migration::read(r) {
        println!("   four parts of the migration test: {}", pass(m.other_four_hold(), "FAIL"));
    }
    if has("crisis", "full") && has("crisis", "random") {
        let times = life("crisis", "full") / life("crisis", "random").max(1.0);
        println!("   crisis ({times:.2}x random, bar 1.50x): {}", pass(times >= 1.5, "FAIL"));
    }
    if has("alien", "full") && has("alien", "random") {
        let times = life("alien", "full") / life("alien", "random").max(1.0);
        let s = |k: &str| r.ratio("alien", "full", k, "lives");
        let found = s("salience_f4").min(s("salience_f11")) > s("salience_rest");
        println!("   old 2, alien world ({times:.2}x, bar 2.0x): {}", pass(times >= 2.0 && found, "FAIL"));
    }
    if has("wilderness", "full") && has("wilderness", "random") {
        let times = life("wilderness", "full") / life("wilderness", "random").max(1.0);
        println!("   old 4, wilderness ({times:.2}x, bar 1.50x): {}", pass(times >= 1.5, "FAIL"));
    }
    if has("arena", "full") && has("arena", "random") && has("arena", "no_face_models") {
        let times = life("arena", "full") / life("arena", "random").max(1.0);
        let coop = |c: &str| r.sum("arena", c, "coop");
        let ok = times > 1.25
            && (coop("full") > coop("random") || life("arena", "full") > life("arena", "no_face_models"));
        println!("   old 5, arena ({times:.2}x, bar 1.25x): {}", pass(ok, "NULL"));
    }
    if has("arena_multigen", "full") && has("arena_multigen", "random") {
        let m = |c: &str, k: &str| r.sum("arena_multigen", c, k);
        let ok = m("full", "births") > 0.0
            && r.max("arena_multigen", "full", "max_generation") >= 2.0
            && m("full", "social_priors") > 0.0
            && m("no_social_obs", "social_priors") == 0.0
            && m("full", "coop_born") > 0.0
            && m("full", "births") >= 2.0 * m("random", "births");
        println!("   old 6, arena over generations: {}", pass(ok, "NULL"));
    }
}
