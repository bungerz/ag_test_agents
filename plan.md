# plan.md — Living Master Roadmap & Honest Ledger

> See [BIBLE.md](BIBLE.md) for the non-negotiable First Rule, Mill Principle, architecture boundaries, and scientific honesty contract.
> **Repository:** `https://github.com/bungerz/ag_test_agents.git` (`origin/main`) — Phase 1 (Layers 0–5, `2e92c7d`), Phase 2 (Macro-Human v2: 2.0–2.4, `ba1e66b`), Phase 3.1 (`04d0b20`), Phase 3.2 (`26510ed`), Phase 3.3 (`a0cc22c`), Phase 3.4 (`f0ba705`), and Phase 4 (4A Optic-Flow Search Persistence, 4B World 5 `CoopFrontierEnv` Gate 9A, 4C Isolated-Biome Cultural Divergence Gate 9B & 2,400t Replay) complete.

---

## 1. Completed Layers (Honest Ledger)

### Layer 0 + Layer 1 — Pure Physics, Speed Gate & Blank-Slate Learner (`7366654`)
- **Built:** 10-attribute continuous matter, seasons, fire/drying/rot/germination, shelter buffering, path wear, shaping/binding, deterministic replay, `AutonomousMind` contract, and blank-at-birth `GrowingIdeaMind` (causal memory, 1–4 hop backward chaining, delayed credit, rest chunking) vs `SimpleReflexMind` and `RandomMind`.
- **Status:** Complete & verified. (Original baseline passed all 4/4 Layer 1 gates: `> 2× Random`, `> SimpleReflex`, winter Y2 improvement, `10/10` depth ≥ 2 chunk worlds.)

### Layer 2 — Generations, DNA/Plasticity, Lifecycle & Natural Forgetting (`4874bfc`)
- **Built:** biological reproduction, inherited DNA baselines (4 body + 8 feeling sensitivities), childhood malnutrition stunting, mammalian infancy clinging/nursing, old-age senescence, slot recycling (`MAX_LIVING_BODIES = 256`), natural plant senescence, organic decomposition, bounded memory (`MAX_IDEAS = 192`), freshness decay, orphan-chunk pruning, and Mill Principle suite.
- **Status:** Complete & verified. `GrowingIdeaMind` persisted **4/10** worlds (`4,145` births, gen `50`) vs `SimpleReflex` `0/10` and `Random` `0/10`. Behavioral Mill Principle cycle verified (`shape 1.56 → 0.22 → 0.21`, `fire 0.74 → 0.06 → 0.99`).

### Layer 3 — Copying, Artifact Reverse-Engineering & Cooperative Physics (`7b342f0`, `fa7c907`, `90e79c9`)
- **Built:** coarse `4×4` spatial body grid, natural fauna reproduction, large-fauna resistance/retaliation + 3-meat/2-sinew cooperative yield, `enable_combined_force` toggle, observable posture/effect cues, comfort-gated `closeness`, observational copying (10% copy errors, 2-step sequence chunks), curiosity-gated artifact reverse-engineering, strictly separated `AuditProvenance`, two-pass perception ring scan, 90-run 3-seed ablation, top-12 surviving skill audit, and `Mill3` (`with_ruins` vs `no_ruins`).
- **Verified Snapshot (`90e79c9`):**
  - `23/23` tests PASS, zero warnings, Speed Gate **`2.79 µs/at` (`33.4 s`)**.
  - **3/3 Layer 3 pre-committed gates PASS:** `coop = 597` vs `0`; `anc_chunks = 1,529`, `max_hops = 8`, `no_copying = 0`; `slots = 247`, `ratio = 1.38×`, `late = 5.32 µs/at`.
  - Real craft chains survived across generations (`ApplyForcePlant -> EatLocalNutritious`, `meanR = 0.157`).
  - `Mill3`: `fire` showed clean forget-and-rediscover (`84.6% → 44.3% → 90.1%`), and `p3_reverse_eng` cleanly separated `with_ruins` (`14,887`) vs `no_ruins` (`10,576`, +41%; paired end-pop `4W/4L`).
- **Honest Caveat:** across 3 seeds, `full` (`9/30`, end `20.5`, births `12,518`) still trailed `no_copying` (`13/30`, `37.4`, `15,204`), and Layer 1 dipped slightly to `1.95×` vs Random after harvest conservation. Solo learners already rediscover basic foraging quickly in mild worlds.

### Layer 4 — Faces, Voices & Surface Marks (`ba6ac53`)
- **Built (zero social rules):**
  - **Faces:** `Body.last_harmed_by` contact attribution, 16-slot associative face memory (`FACE_CAP = 16`) tracking lived valence near each individual, `social_comfort`, `NEAR_FAMILIAR_GOOD/BAD` cues, decay in `consolidate(tick)`, and read-only `audit_face_valence`.
  - **Voices:** 1-tick transient meaningless sound tokens (`EmitSignalA/B`), `HEAR_RADIUS = 6` (50% wider than `VIEW_RADIUS = 4`), `0.015` stamina cost, listener approach/retreat schemas.
  - **Marks:** inanimate durable surface marking (`0.025` stamina, weathering over time) + `MoveTowardMarked`.
  - **Painful-outcome learning fix:** caught and fixed a real bug from the first Layer 4 run (`task-751`, `0/30` persisted, `I=254–316` from uncontrolled `ApplyForceAgent` fighting) — `observe_outcome` now records negative outcomes (`net_gain < -0.03`), `pick_curious_template` penalizes proven-painful actions (`reality_score < 0`), and `action_force_agent` has realistic damage/recoil (`0.03–0.24`, `0.025` clash recoil vs non-infants).
- **Verified Snapshot (`ba6ac53`, 120 runs = 10 worlds × 3 seeds × 4 conditions):**
  - **Tests & First Rule Audit:** **`29/29 PASS`**, zero compiler warnings.
  - **Speed Gate:** **`4.95 µs/at` (`59.4 s` extrapolated for 50 gen; limit `180 s`) — PASS.**
  - **Layer 1:** `604.0t`, **`I = 0`** (eliminated from `69`!). **2/4** gates PASS (`> SimpleReflex` `527.3t`, `10/10` chunks; `1.72×` vs `Random` and winter warmth `0.457 → 0.456` dipped with 10 extra exploration actions).
  - **Pre-Committed Layer 4 Gates:**
    1. No regressions (`slots = 149 ≤ 256`, `ratio = 1.22×`, `coop = 74`, `anc_ck = 1,015`, `hops = 6`): **PASS**
    2. Face-based behavior (`post_harm_d5` `1.235` vs `1.223`, `pair_repeat` `58.6%` vs `63.7%`): **NULL**
    3. Emergent signaling (`I(Context; Token) = 0.00011 bits`, `|appA - appB| = 0.07%`): **NULL** — pure random babbling (`25.7%` vs `25.6%` approach)
    4. Surface mark clustering (`85.0%` [5,176/6,090] vs `80.5%` [26,934/33,445]): **NULL** (+4.5% vs +5.0% bar)
  - **Survival comparison:** `full` `8/30` (`6,797` births) vs `no_signals` `11/30` (`9,735`), `no_face_memory` `10/30` (`6,471`), `no_marks` `12/30` (`10,556`).

### Layer 5 — Mutual Dependency, Physical Transfer & Longer Social Credit (working tree on `d48829c`)
- **Built (zero social rules, zero tinkering):**
  - **Physical transfer (`GiveCarried`):** `WorldAction::GiveCarried` / `ActionTemplate::GiveCarried` hand-to-hand transfer to adjacent free-handed bodies within lifting capacity (`0.015` stamina, `last_received_from`/`last_received_nutr` symmetric to `last_harmed_by`, `enable_give` toggle, positive face valence on receipt).
  - **Natural interdependence (`world_core`):** mammalian huddling warmth (`+0.045` per adjacent warm body up to `3` when `tile_temp < 0.50`), gentle injury movement/force impairment below `integrity < 0.70`, sheltered resting heal boost (`1.0 + shelter * 0.5`), multi-tick large-fauna flanking stagger (`recent_force`, `recent_force_actor`, `recent_force_ttl = 2` for *distinct* bodies only), higher large-fauna ratio (`1/2`, cap `area / 55`) and perishable meat moisture (`0.78`), and zero-exploit `nearby_distressed_relief` care affect.
  - **Auditory working memory, longer credit & hygiene (`mind_core`):** 6-tick `HeardEcho` working memory (fixing the Layer 4 bug where `begin_tick` wiped signals before listeners could react), `context_key_for` priority fix (`NEAR_LARGE_FAUNA > NEAR_FAMILIAR_BAD > INJURED > COLD > NEAR_NUTR`), `TAG_ONLY_EFFECTS` freshness hygiene, unrewarded tag-only curiosity attenuation (`*= 0.20`), crisis `eps *= 0.50`, and single-credit 14-tick delayed credit assignment (positive `4..=14` / negative `4..=10` gated on `had_near_agent` for `SIGNAL_EMITTED | GAVE_ITEM`, with `pe.idea_id == 0` continuing across neutral waiting steps).
- **Verified Snapshot (150 runs = 10 worlds × 3 seeds × 5 conditions, single run, zero knob tinkering):**
  - **Tests & First Rule Audit:** **`35/35 PASS`** (29 existing + 6 new Layer 5 invariants), zero compiler warnings.
  - **Speed Gate:** **`8.49 µs/at` (`101.9 s` extrapolated for 50 gen; limit `180 s`) — PASS.** *(Up from `4.95 µs/at` / `59.4 s` at Layer 4.)*
  - **Layer 1:** **`600.1t`**, **`I = 0`**, **`O = 35`**, **`A = 7`**, `2.54` chunks. **3/4** gates PASS (`> SimpleReflex` `533.0t`, winter Y2 warmth `0.452 → 0.453` / dmg `0.00041 → 0.00021`, `10/10` chunk worlds; `1.80×` vs `Random` `332.8t` vs Layer 4's `1.72×`). *(Initial Layer 5 draft regressed to `438.5t` due to 3 bugs — `CLOSENESS_ROSE` superstitious delayed credit, uncalibrated single-credit `1..=3` rate, and `all_unrewarded` penalizing physical enablers — which were fixed before running Layer 5.)*
  - **Pre-Committed Layer 5 Gates:**
    1. No regressions (`slots = 84 ≤ 256`, `ratio = 1.06×`, `late = 12.40 µs/at`, `coop = 58 [17/41]`, `anc_ck = 794`, `hops = 6`): **PASS**
    2. Transfer & survival (`food_gives = 6,612`, `ate5 = 38.0% [2,514/6,612] >= 20%`, persisted `10/30` vs `no_give` `10/30`, `no_cf` `11/30`): **NULL**
    3. Emergent signaling (`I(Context; Token) = 0.00001 bits`, `|appA - appB| = 0.33%`; 1-tick `27.5%/31.6%` vs `27.8%/31.7%`; 5-tick `d(t+5)-d(t)` `+0.567` vs `+0.553`): **NULL**
    4. Reciprocity & face grouping (`pair_repeat = 64.98%` vs `no_face_memory = 60.27%` **[+4.71%]**, `recip = 5,847` vs `5,786`, `ph5 = 1.208` vs `1.265`): **PASS**
  - **Survival comparison (`10 worlds × 3 seeds`):** `full` `10/30` (end `11.8`, births `6,220`, `I=10`) vs `no_give` `10/30` (`15.8`, `7,461`, paired `6W/7L`), `no_signals` `11/30` (`17.7`, `8,605`, paired `4W/8L`), `no_face_memory` `8/30` (`12.4`, `6,464`, paired `5W/6L` / births `17W/12L`), `no_combined_force` `11/30` (`20.4`, `8,909`, paired `2W/9L`).
  - **Surface mark clustering (tick 12,000):** `79.7%` (`4,644/5,827`) vs unmarked `79.4%` (`25,225/31,758`) — pure chance (+0.3%).
  - **Face audit nuance (`full`):** surviving mean faces `known = 10.47` (`pos = 0.91`, `neg = 0.43`), visible mean dist `pos_face = 1.687` (`n=31,947`) vs `neg_face = 1.256` (`n=21,866`), `strikes = 21,594` vs `no_face_memory = 22,976` — dyad persistence jumped cleanly (+4.71%), but bully-avoidance (`ph5` / `neg_face` distance) has not emerged yet.

### Phase 2 — Macro-Human v2 Paradigm: Domain-Agnostic Two-Speed Mind & Multi-World Suite (Phase 2.0 baseline)
- **Why we pivoted:** Phase 1 Layers 0–5 hit a structural ceiling — adding hand-coded `sit::*` bits (44) and `ActionTemplate`s (36) diluted tabular exploration, slowed execution (`2.79 → 8.49 µs/at`), caused `full` to trail ablations with fewer actions, and prevented inventions or habits from becoming "second nature" across generations or unseen worlds.
- **Built (zero Phase 1 domain imports in `mind_core/src/v2/`, zero social rules, zero knob tinkering):**
  - **Universal Sensorimotor Protocol (`crates/mind_core/src/v2/protocol.rs`):** `UniversalObservation`, `PerceivedEntity` (16 unnamed continuous features), `ActionOption` (opaque `verb: u8`, `target_slot`, `param`), `UniversalMind`, and `UniversalRandomMind`.
  - **Learned Salience & Self-Growing Continuous Concepts (`crates/mind_core/src/v2/concepts.rs`):** covariance-driven `FeatureSalience` (`w_entity[16]`, `w_self[12]` updated from bodily homeostatic deltas) + bounded online `ConceptSpace` (`MAX_CONCEPTS = 64`, `MAX_SELF_PROTOS = 24`, Mill-principle freshness decay).
  - **Two-Speed `MacroHumanMind` (`crates/mind_core/src/v2/macro_mind.rs`):**
    - *DNA / Hardcoded Human Substrate:* homeostasis (`energy`, `warmth`, `integrity`, `stamina`), `FeelingSignals`, and lifespan plasticity curve `0.18 + 0.82 * exp(-4.0 * age_ratio)`.
    - *System 2 (Deliberative World Model):* entity-relational 1–2 step mental rollout (`pred_next_self_proto` + `lookup_contact_twin` for approach/avoidance), separate `delayed_bonus` eligibility trace (preserving calibrated 1-step forward prediction), epistemic curiosity, individual `FaceModel` expectation models, and observational prior seeding from thriving peers.
    - *System 1 ("Second Nature" Habits):* age-plastic crystallized habits (`strength`, `rigidity`, `freshness`) that fire automatically when surprise is low (`surprise_ema < 0.18`) and comfort is stable, and yield to System 2 whenever expectations break.
  - **Multi-World Crate (`crates/env_v2`):**
    - *World 1 (`WildernessAdapter`):* wraps existing `world_core::World` into 13 opaque primitive verbs and 16 continuous features (zero `sit::*` predicates or `ActionTemplate`s).
    - *World 2 (`AlienChemistryEnv`):* 16 unnamed continuous dimensions (12 random distractors + 4 hidden nonlinear causal axes) with invertible `RegimeA` / `RegimeB`.
    - *World 3 (`MacroArenaEnv`):* fast 4-location macro social/power/interdependence arena (physical strength asymmetry, 2-tick cooperative-only rich quarry, cold waves + huddling, item transfer, force/recoil, 4 opaque signals).
  - **Validation Suite (`crates/sim_runner/src/v2_suite.rs`, `--suite v2 --seeds 10`):** single-run, zero-tinkering evaluation of all 5 pre-committed gates.
- **Verified Snapshot (`--suite v2 --seeds 10`, single run, zero knob tinkering):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS**
    - **`43/43 PASS`** (`35` Phase 1 untouched + `4` `v2_invariants` + `3` `env_v2_invariants` + `1` `v2_mind_zero_phase1_domain_imports`), **0 compiler warnings**.
    - Extended `first_rule_static_audit_zero_social_code` clean across `world_core`, `mind_core`, and `env_v2`.
  - **Gate 2 — World 2 Alien Chemistry Generalization: FAIL** (`0.93× < 2.0×`, *salience sub-criterion PASSED*)
    - `MacroHumanMind`: `surv = 21.5t` (`energy = 0.80`, `toxic = 4.7`, `detox = 3.2`) vs `no_salience` `19.4t` vs `Random` `23.1t` (`toxic = 4.8`).
    - **Learned salience:** `f[4] = 1.27`, `f[11] = 1.27`, `f[9] = 1.32`, `f[14] = 1.05` vs `12-distractor mean = 0.92` — all 4 hidden causal dimensions were discovered cleanly amid 12 distractors.
    - *Root cause:* In `AlienChemistryEnv`, 3 of 6 entity archetypes deal `-0.22` to `-0.26` integrity damage, so blank-at-birth curiosity exploration hits ~4.7 toxic objects and dies around tick 21 *before* salience/concepts have enough samples (~40–80 ticks) to converge.
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`RegimeA -> RegimeB`): NULL** (*4 of 5 sub-criteria PASSED; late-A habit rate `20.2%` missed `>= 30%` bar*)
    - Late Regime A habit rate: `20.2%` | pre-migration `surprise_ema = 0.138`.
    - Post-migration adult shock: peak surprise `0.573` (**`4.14×`** pre-migration, bar `>= 2.0×`) | early-B habit rate dropped `20.2% → 8.5%`.
    - Regime B net hits (`nourish - toxic`): **Adults** `early = -34.32 → late = +3.64` (genuine culture shock from rigid Regime A habits, then surprise-driven recovery) vs **Newborns** `early = +1.93 → late = +23.03` (immediate plasticity advantage — Regime B becomes their natural world).
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: FAIL** (*survival PASSED at `1.85× >= 1.50×`; speed FAILED at `24.10 µs/at` vs `< 15.0 µs/at`*)
    - `MacroHumanMind`: **`surv = 518.1t`** (`eats = 4,250`, `concepts = 29.0`, `habits = 19.7`, `habit_rate = 13.6%`) vs `Random` `280.8t` (`eats = 1,037`) = **`1.85×`**.
    - Achieved ~86% of Phase 1's 5-layer hand-coded tabular survival (`~600t`) with **zero** domain predicates or templates.
    - Speed bottleneck (`24.10 µs/at`): linear scans over `models` (`MAX_MODELS = 256`) and `concepts` (`MAX_CONCEPTS = 64`) inside every option evaluation and 2-step `lookup_contact_twin` rollout.
  - **Gate 5 — World 3 Macro Social / Power / Interdependence Arena (Exploratory): PASS**
    - `full`: `surv = 350.8t` | `coop = 1,092` | `solo = 3,310` | `give = 1,876` | `recip = 307` | `strikes = 2,875` | `signal_MI = 0.00010 bits` (**`5.46×`** Random survival, **`31.2×`** Random coop extractions).
    - `no_face_models`: `surv = 420.0t` | `coop = 1,457` | `give = 2,662` | `recip = 383` | `strikes = 3,637` (avoiding harmful faces in `full` lowered strikes by 21%, but also reduced peer proximity/coop in a small 4-location arena).
    - `no_habits`: `surv = 408.8t` | `coop = 1,485` | `give = 2,503` | `recip = 331` | `strikes = 3,292` (pure System 2 reacted faster to volatile cold waves than crystallized habits).
    - `random`: `surv = 64.2t` | `coop = 35` | `solo = 569` | `give = 230` | `recip = 31` | `strikes = 1,332`.

### Phase 2.1 & 2.2 — Fast Indexing, Episodic Caution, Concept Re-Clustering & Multi-Gen Turnover (Phase 2 complete)
- **Built (zero domain hacks, zero social rules, zero knob tinkering after final run):**
  - **O(1) Model Indexing & Single-Pass Perception (`crates/mind_core/src/v2/macro_mind.rs`, `concepts.rs`, `crates/env_v2/src/wilderness.rs`):** open-addressed `model_exact_idx` / `model_fallback_idx` (`512` slots), generation-tagged per-tick rollout caches (`concept_val_cache`, `self_val_cache`), precomputed squared-distance salience lookups (`entity_dist_sq`, `self_dist_sq`), single-pass `classify_entity_and_twin`, inverted strong-habit loop, zero-alloc stack arrays in `WildernessAdapter`, and `fill_outcome_observation` (skipping option rebuild after `finish_tick`).
  - **Sharper Salience, Concept Re-Clustering & Episodic Caution (`concepts.rs`, `macro_mind.rs`):** variance-contrasting salience (`0.15 + s^1.5`, clamped `[0.15, 4.5]`), outcome-driven concept splitting, causal-consistency-gated `merge_redundant_entities` (`d_sq < 0.028`, never merging concepts with verified outcome divergence `> 0.10`), bounded 24-slot hippocampal `Episode` buffer with kernel-weighted one-shot hazard avoidance, and injury-modulated curiosity caution.
  - **Selective Social Observation & Multi-Gen Turnover (`protocol.rs`, `macro_mind.rs`, `macro_arena.rs`, `v2_suite.rs`):** opaque `last_param` cue, `social_priors_seeded` telemetry, youth-only non-evicting social prior seeding (`apparent_state >= 0.68`, `plasticity >= 0.38`, `models < 75%` cap, `prior_boost <= 0.04`), mammalian infancy nursing + biological reproduction + slot recycling in `MacroArenaEnv` (`enable_reproduction`, `MAX_ARENA_POP = 32`, `coop_gen1_plus`), and new Gates 6 & 7 (`--suite v2-multigen`).
- **Verified Snapshot (`--suite v2 --seeds 10`, single zero-tinkering run after Phase 2.1b structural fixes):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS**
    - **`46/46 PASS`** (`19` `world_core` + `15` Phase 1 `mind_core` + `6` `v2_invariants` + `4` `env_v2_invariants` + `2` `sim_runner` static audits = **`46/46`**), **0 compiler warnings**.
  - **Gate 2 — World 2 Alien Chemistry Generalization: PASS** *(jumped from `0.93×` → **`10.01×`**!)*
    - `MacroHumanMind`: **`surv = 231.2t`** (`energy = 17.17`, `toxic = 8.6`, `detox = 19.9`) vs `no_salience` `66.9t` vs `Random` `23.1t` (`10.01× >= 2.0×`).
    - **Learned salience:** `f[4] = 2.90`, `f[11] = 1.29`, `f[9] = 1.17`, `f[14] = 2.91` vs `12-distractor mean = 0.64`.
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`RegimeA -> RegimeB`): NULL** *(4/5 sub-criteria PASS; late-A habit rate `23.7%` missed `>= 30%` bar)*
    - Late Regime A habit rate: `23.7%` | pre-migration `surprise_ema = 0.121`.
    - Post-migration adult shock: peak surprise `0.598` (**`4.94×`**) | early-B habit rate dropped `23.7% → 17.7%`.
    - Regime B net hits (`nourish - toxic`): **Adults** `early = -3.95 → late = +7.09` vs **Newborns** `early = +18.43 → late = +39.13`. *(Note: earlier Phase 2.1 pre-2.1b run with `s^2` salience hit `35.8%` habit rate and passed Gate 3, but collapsed Wilderness concepts `29.0 → 20.3`; moderating to `s^1.5` restored Wilderness while bringing late-A habits to `23.7%`.)*
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS** *(flipped from FAIL → PASS!)*
    - `MacroHumanMind`: **`surv = 525.6t`** (`eats = 4,314`, `concepts = 24.5`, `habits = 18.2`, `habit_rate = 14.1%`) vs `Random` `293.6t` (`eats = 1,129`) = **`1.79× >= 1.50×`**.
    - Speed: **`14.70 µs/at < 15.0 µs/at`** *(down 39% from `24.10 µs/at`!)*.
  - **Gate 5 — World 3 Macro Social / Power / Interdependence Arena (Exploratory): PASS**
    - `full`: **`surv = 898.2t`** (`14.0×` Random `64.2t`) | **`coop = 4,367`** (`124.8×` Random `35`) | `solo = 3,402` | `give = 7,242` | `recip = 873` | `strikes = 5,865` | `MI = 0.00013 bits`.
    - `no_face_models`: `900.5t` | `coop = 4,276` | `give = 7,333` | `recip = 940` | `strikes = 6,134` | `MI = 0.00004 bits`.
    - `no_habits`: `893.5t` | `coop = 4,141` | `give = 8,910` | `recip = 916` | `strikes = 5,747` | `MI = 0.00011 bits`.
    - `random`: `64.2t` | `coop = 35` | `solo = 569` | `give = 230` | `recip = 31` | `strikes = 1,332`.
  - **Gate 6 — World 3 Multi-Gen Culture & Habit Transmission (`2,400t`, `10` seeds): PASS**
    - `full`: `persisted = 9/10`, `end_pop = 6.0`, `births = 143`, `max_gen = 4`, `coop = 7,375 (gen1+ = 3,520)`, `gen1_surv = 689.0t`, `priors = 20,859`, `habit_rate = 9.2%`.
    - `no_social_obs`: `persisted = 9/10`, `end_pop = 6.4`, `births = 161`, `max_gen = 4`, `coop = 7,568 (gen1+ = 4,112)`, `gen1_surv = 753.1t`, `priors = 0`, `habit_rate = 9.9%`.
    - `no_habits`: `persisted = 7/10`, `end_pop = 2.8`, `births = 52`, `max_gen = 4`, `coop = 5,288 (gen1+ = 409)`, `gen1_surv = 546.1t`, `priors = 14,214`, `habit_rate = 0.0%`.
    - `random`: `persisted = 0/10`, `end_pop = 0.0`, `births = 4`, `max_gen = 2`, `coop = 46 (gen1+ = 1)`, `gen1_surv = 339.2t`.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL**
    - `full`: `persisted = 0/10`, `births = 106`, `max_gen = 2`, `priors = 19,280`, `habits = 16.5`, `habit_rate = 10.6%`, `speed = 16.16 µs/at`.
    - `no_social_obs`: `persisted = 0/10`, `births = 86`, `max_gen = 2`, `priors = 0`, `habits = 17.6`, `habit_rate = 11.2%`, `speed = 14.34 µs/at`.
    - `random`: `persisted = 0/10`, `births = 47`, `max_gen = 3`, `priors = 0`, `speed = 5.61 µs/at`.

### Phase 2.3 & 2.4 — Delta-Grounded Social Learning, Asymmetric Crisis World & Live Visual Replay Viewer (COMPLETE)
- **Built (zero domain hacks, zero social rules, zero knob tinkering):**
  - **Concentric Zero-Blindness Scan (`crates/env_v2/src/wilderness.rs`):** two-pass scan checking `(bx, by)` first (up to 4 objects), adjacent ring `d == 1` (up to 2/tile), and outer rings `d = 2..=VIEW_RADIUS`, fixing the row-major `n_mat >= 32` truncation bug.
  - **Delayed-Bonus Rollout, Need-Aware System 1 & Delta-Grounded Social Learning (`crates/mind_core/src/v2/macro_mind.rs`, `protocol.rs`):** `delayed_bonus * 0.55` inside `populate_rollout_caches`; acute-deficit gating (`min_vital < 0.40` allows autopilot habits only when predicting `> 0.02` need-aligned relief); `peer_prev_state` ring buffer requiring visible peer improvement (`peer_delta >= 0.025`) before seeding a social prior; read-only `audit_faces` export helper.
  - **World 4 — Asymmetric Crisis Frontier (`crates/env_v2/src/crisis_world.rs`):** 4-location partial-observability world with rotating hazard front (group defense at `>= 3` bodies), windfall blooms, cross-location acoustic signals, durable weathered Shelter Cave surface mark, transfer, optional reproduction (`MAX_CRISIS_POP = 32`), and bit-identical replay.
  - **Deterministic Replay Exporter & Interactive Viewer (`crates/sim_runner/src/replay_export.rs`, `--export-replay`, `v2_replay_viewer.html`):** exports real `World`, `MacroArenaEnv`, and `AlienChemistryEnv` trajectories to JSON (zero simulation logic duplicated in JS) for a 3-tab viewer (Wilderness 48×48 map, Macro Arena 4-location graph & lineage tree, Migration A→B shock curves & 8-gate scorecard, click-an-agent cognitive inspector, and file picker).
- **Final Verified Phase 2 Scorecard (`--suite v2 --seeds 10`, single zero-tinkering release run):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS** — **`48/48 PASS`**, **0 compiler warnings**, both static audits clean.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — **`10.38×`** (`239.7t` vs `66.3t` `no_salience` vs `23.1t` Random); salience `f[4]=2.91, f[11]=1.34, f[9]=1.10, f[14]=2.84` vs `0.65` distractors.
  - **Gate 3 — Test 4 Cross-World Migration (`A -> B`): NULL** *(4/5 sub-criteria PASS)* — late-A habit `25.7%` (bar `>= 30%`), peak surprise **`4.56×`** (`0.128 → 0.584`), early-B habit plunged **`25.7% → 4.1%`**, Adults `-6.20 → +6.19`, Newborns **`+16.89 → +36.78`**.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS** — **`567.9t`** (`4,851` eats, `24.6` concepts, `19.5` habits) vs `318.0t` Random (`1,320` eats) = **`1.79× >= 1.50×`**, speed **`13.40 µs/at < 15.0`** *(44% faster than Phase 2.0's `24.10 µs/at` and 95% of Phase 1's 5-layer hand-coded `600.1t`!)*.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` `884.0t` (`13.8×` Random), `coop=4,241` (`121×` Random), `give=7,483`, `recip=862`, `strikes=5,969`, `MI=0.00003 bits` (vs `no_face_models` `887.7t`, `no_habits` `881.3t`, `random` `64.2t`).
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS** —
    - `full`: `9/10` persisted, `5.5` pop, `140` births, `max_gen=4`, `coop=6,877 (gen1+=3,083)`, `gen1_surv=677.4t`, **`priors=3,665`** *(down 82% from `20,859`!)*.
    - `no_social_obs`: `9/10` persisted, `5.6` pop, `152` births, `max_gen=5`, `coop=6,623 (gen1+=3,319)`, `gen1_surv=660.2t`, `priors=0`.
    - `no_habits`: `7/10` persisted, `3.6` pop, `63` births, `max_gen=4`, `coop=5,169 (gen1+=777)`, `gen1_surv=598.3t`, `priors=2,708`.
    - `random`: `0/10` persisted, `4` births, `coop=46 (gen1+=1)`.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL** — `full` `0/10` persisted, `83` births (`max_gen=3`), **`priors=1,914`** *(down 90% from `19,280`!)*, **`speed=13.48 µs/at < 15.0`**; `no_social_obs` `0/10`, `97` births, `14.05 µs/at`; `random` `0/10`, `39` births.
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): FAIL (`1.22× < 1.50×`)** —
    - `full`: `56.2t` | `births=1` | `windfalls=615` | `marks=494` | `MI=0.00030 bits` | `habit_rate=5.3%`.
    - **`no_signals`: `141.2t` (`3.06×` Random!) | `births=63` | `windfalls=3,999` | `marks=1,654` | `habit_rate=30.6%`!**
    - `no_marks`: `54.9t` (`births=3`) | `no_habits`: `54.0t` (`births=0`) | `random`: `46.1t` (`births=0`).

---

### Phase 3.1 — Decoupled Communication Stream & Multi-Step Routine Chunks (COMPLETE)
- **Built (zero domain hacks, zero social rules, zero behavioral knob tinkering):**
  - **Decoupled Ambient Cue Channel (`crates/mind_core/src/v2/protocol.rs`, `crates/env_v2/src/*.rs`):** added `CUE_DIM = 8` and `UniversalObservation::ambient_cues` cleanly separating transient acoustic signals (`heard_a`, `heard_b`) and durable weathered surface marks out of bodily `self_features` (and transient vocalizations out of agent `features`) across `CrisisFrontierEnv`, `MacroArenaEnv`, `WildernessAdapter`, and `AlienChemistryEnv` (zero physics or RNG changes).
  - **Gated `CueStream` Learner & Self-Loop Attenuation (`crates/mind_core/src/v2/macro_mind.rs`):** 3-tick working-memory `cue_echo` (fixing the 1-tick `begin_tick()` signal wipe), bounded `CueActionStat` (`MAX_CUE_ASSOC = 64`) tracking ON-vs-OFF contrast (`on_mean` vs `off_mean` consistency gated above `0.55` after `on_uses >= 3 && off_uses >= 2`), bitmask-indexed `cue_verb_mask` / `open_cue_verb_mask` for O(1) idle skipping, and direct-indexed `[[u8; 16]; 16]` `self_loop_counts` attenuating repeated zero-effect targetless self-loops (`enable_cue_stream` ablation toggle).
  - **Multi-Step System 1 Routine Chunks (`crates/mind_core/src/v2/macro_mind.rs`):** bounded `RoutineChunk` (`MAX_ROUTINES = 32`, `2..=4` steps) with progressive `2 -> 3 -> 4` trace compression on `realized_val >= 0.14`, O(1) active-routine continuation in System 1 with immediate abort on surprise (`>= 0.22`), acute deficit without terminal relief, cue warning, or missing step, cumulative net-outcome reinforcement/erosion, adult rigidity resistance, concept-merge remapping, and Mill Principle decay (`enable_routines` ablation toggle).
  - **Matched-Seed Ablations & Unit Invariants (`crates/mind_core/tests/v2_invariants.rs`, `crates/sim_runner/src/v2_suite.rs`):** 3 new invariant tests (`51/51` total) + `no_routines` (Wilderness Multi-Gen) and `no_cue_stream` (Crisis Frontier) ablations.
- **Verified Phase 3.1 Scorecard (`--bench-speed --suite v2 --seeds 10`, after O(1) indexing cleanup, zero behavioral knob tuning):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS** — **`51/51 PASS`**, **0 compiler warnings**, both static audits clean; Phase 1 Speed Gate **`9.59 µs/at` (`115.1 s < 180 s`) — PASS**.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — **`11.80×`** *(up from `10.38×`!)* (`272.4t`, `energy=27.34`, `toxic=8.1` vs `69.9t` `no_salience` vs `23.1t` Random); salience `f[4]=3.10, f[11]=1.17, f[9]=0.93, f[14]=3.09` vs `0.64` distractors.
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`A -> B`): PASS (5/5 sub-criteria — flipped from `NULL`!)** — late-A habit soared `25.7% →` **`61.9%`** (`>= 30%`), peak surprise **`5.37×`** (`0.110 → 0.589`), early-B habit plunged **`61.9% → 8.5%`**, Adults `-11.50 → +1.86`, Newborns **`+18.19 → +49.99`**.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: FAIL (speed only)** — survival **PASS** at `521.1t` (`4,154` eats) vs `318.0t` Random = **`1.64× >= 1.50×`**; speed **`15.30 µs/at`** vs `< 15.0` *(down from `16.33 µs/at` pre-O(1) indexing; note Phase 1 `--bench-speed` also measured `9.59` vs earlier `8.49 µs/at` on this VM)*.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` `772.7t` (`12.0×` Random), `coop=3,844` (`110×` Random), `give=4,838`, `recip=658`, `strikes=6,281`, `MI=0.00014 bits` (vs `no_face_models` `872.3t`, `no_habits` `900.4t`, `random` `64.2t`).
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS (major surge!)** —
    - `full`: **`10/10` persisted**, **`end_pop=22.0`** *(4.0× Phase 2.4!)*, **`births=796`** *(5.7× Phase 2.4!)*, **`max_gen=7`**, **`coop=16,322 (gen1+=14,216)`** *(4.6× gen1+ coop!)*, `gen1_surv=541.8t`, `priors=13,061`, `habit_rate=22.4%`.
    - `no_social_obs`: `10/10` persisted, `end_pop=18.5`, `births=690`, `max_gen=6`, `coop=14,477 (gen1+=12,324)`, `gen1_surv=535.4t`, `priors=0` — **`full` now decisively outperforms `no_social_obs` across births (+15%), end_pop (+19%), and gen1+ coop (+15%)!**
    - `no_habits`: `7/10` persisted, `end_pop=3.8`, `births=64`, `max_gen=4`, `coop=5,204 (gen1+=784)`.
    - `random`: `0/10` persisted, `4` births, `coop=46 (gen1+=1)`.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL** — `full` `0/10` persisted, `81` births (`max_gen=2`, `rout=3,896`, `16.11 µs/at`) vs `no_routines` `0/10`, `91` births (`max_gen=4`, `rout=0`, `16.41 µs/at`) vs `no_social_obs` `0/10`, `94` births (`rout=4,873`, `15.34 µs/at`) vs `random` `0/10`, `39` births.
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): PASS (`1.76× >= 1.50×` — flipped from `FAIL`!)** —
    - `full`: **`81.2t`** *(up from `56.2t`!)* | `births=10` *(up from `1`)* | `windfalls=1,030` | `marks=800` | `MI=0.00012 bits` *(still `NULL`)* | `habit_rate=14.6%` | `rout=12` | `cues=99`.
    - `no_cue_stream`: `76.5t` | `births=7` | `windfalls=888` | `cues=0`.
    - `no_signals`: `123.2t` | `births=38` | `windfalls=2,850` | `marks=1,725` | `habit_rate=27.4%` | `rout=263`.
    - `no_marks`: `90.9t` | `births=15` | `windfalls=1,475` | `rout=115`.
    - `no_habits`: `76.9t` | `births=6` | `windfalls=818`.
    - `random`: `46.1t` | `births=0` | `windfalls=233`.

### Phase 3.2 — Competence & Reliability in Face Models, Multi-Step Youth Imitation & Hot-Path Tightening (COMPLETE)
- **Built (zero domain hacks, zero social rules, single zero-tinkering release evaluation):**
  - **Richer Individual `FaceModel` (`crates/mind_core/src/v2/protocol.rs`, `macro_mind.rs`):** extended `FaceModel` with `observed_competence: f32`, `signal_reliability: f32`, `signal_obs: u16` (decayed gently at `*= 0.985` in `periodic_decay`), `recent_speakers: [(u64, u64); 4]` speaker-to-outcome attribution (`|realized_val| >= 0.06` within 3 ticks), youth `observed_competence` pull and `signal_reliability` (`signal_obs >= 3`) in System 2 `face_adj`, plus read-only `audit_face_competence` / `audit_face_signal_reliability` and `social_routines_seeded` telemetry.
  - **Multi-Step Youth Imitation & Competence Gating (`crates/mind_core/src/v2/macro_mind.rs`):** replaced `peer_prev_state` with `peer_obs: [PeerObsSlot; 8]` preserving prior inferred `RoutineStep` across `begin_tick()` wipes; discounts visibly declining peers (`observed_competence < -0.10`) and seeds tentative unverified 2-step `RoutineChunk` scaffolds (`uses = 1`, `strength <= 0.44` — strictly below System 1 autopilot bar so youth must self-verify) plus a gentle step-0 delayed-bonus curiosity prior.
  - **Hot-Path Tightening & Routine Tiebreaker Fix (`crates/mind_core/src/v2/concepts.rs`, `macro_mind.rs`):** pre-normalized salience weights (`w_entity_norm`, `w_self_norm`), hardware `s * s.sqrt()` replacing libm `powf(1.5)`, `episode_verb_mask` & `strong_habit_verb_mask` bitmasks, and removed the arbitrary `+ 0.06` System 1B bias favoring multi-step routines over 1-step habits (`rscore > hscore + 0.02`).
  - **Tests & Telemetry (`crates/mind_core/tests/v2_invariants.rs`, `crates/sim_runner/src/v2_suite.rs`):** 3 new Phase 3.2 invariant tests (`54/54` total) + `social_routines_seeded` (`s_rout`) reporting in multi-gen summaries.
- **Verified Phase 3.2 Scorecard (`--bench-speed --suite v2 --seeds 10`, single zero-tinkering release run):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS** — **`54/54 PASS`**, **0 compiler warnings**, both static audits clean; Phase 1 Speed Gate **`9.98 µs/at` (`119.7 s < 180.0 s`) — PASS**.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — **`12.00×`** *(up from `11.80×`!)* (`277.0t`, `energy=25.54`, `toxic=8.6` vs `67.9t` `no_salience` vs `23.1t` Random); salience `f[4]=3.08, f[11]=1.19, f[9]=0.94, f[14]=3.05` vs `0.64` distractors.
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`A -> B`): PASS (5/5 sub-criteria)** — late-A habit **`63.3% → 8.8%`** early-B, peak surprise **`5.45×`** (`0.112 → 0.610`), Adults `-12.81 → -1.34`, Newborns **`+17.93 → +54.10`**.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS (flipped from `FAIL`!)** — survival **`549.5t`** (`4,660` eats, up from `521.1t`) vs `318.0t` Random = **`1.73× >= 1.50×`**; speed **`14.99 µs/at < 15.0`** *(tight margin; down from `15.30 µs/at`)*.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` **`783.9t`** (`12.2×` Random), **`coop=3,936`** (`112×` Random), `give=5,000`, `recip=678`, `strikes=6,358`, `MI=0.00018 bits` *(honestly still trails `no_face_models` `829.1t` & `no_habits` `858.7t` in single-gen Arena)*.
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS** —
    - `full`: **`10/10` persisted**, `end_pop=21.7`, **`births=794`**, `max_gen=6`, **`coop=15,928 (gen1+=13,846)`**, `gen1_surv=533.2t`, `priors=12,281`, **`s_rout=9,603`**, `habit_rate=22.1%`.
    - `no_social_obs`: `10/10` persisted, `end_pop=21.8`, `births=696`, `max_gen=8`, `coop=14,483 (gen1+=12,494)`, `priors=0`, `s_rout=0` (`full` beats `no_social_obs` by +14% births & +11% gen1+ coop).
    - `no_habits`: `5/10` persisted, `end_pop=3.2`, `births=63`, `coop=5,145 (gen1+=640)`, `s_rout=0`.
    - `random`: `0/10` persisted, `4` births, `coop=46 (gen1+=1)`.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL** — `full` `0/10` persisted, **`86` births** (`max_gen=2`, `priors=1,761`, `s_rout=1,305`, `rout=3,240`, `15.79 µs/at`) — *routine tiebreaker fix flipped `full` back above `no_routines` (`84` births, `16.46 µs/at`), while `no_social_obs` got `87` births (`15.47 µs/at`) and `random` `39` births*.
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): PASS (`1.74× >= 1.50×`)** —
    - `full`: **`80.2t`** | **`births=12`** | **`windfalls=1,254`** | `marks=764` | `MI=0.00149 bits` *(still `NULL` < 0.01)* | `habit_rate=18.0%` | `rout=102` | `cues=77`.
    - Beats `no_cue_stream` (`72.8t`, `6` births, `1,103` windfalls), `no_marks` (`77.7t`, `7` births), and `no_habits` (`73.0t`, `3` births); still trails `no_signals` (`141.8t`, `60` births, `3,602` windfalls).

### Phase 3.3 — Object-Transformation Causality, Cycle-Free Multi-Hop Rollout & Bucketed/Ring-Ordered Speedups (COMPLETE)
- **Built (zero domain hacks, zero social rules, zero behavioral knob tinkering):**
  - **Stack-Allocated Bucketed Concept Lookup (`crates/mind_core/src/v2/concepts.rs`):** 6-bucket `(is_agent, dist_band)` fixed stack index arrays inside `ConceptSpace` (`entity_buckets: [[u8; MAX_CONCEPTS]; 6]`, `entity_bucket_lens: [u8; 6]`), eliminating cross-band and agent/inanimate scans with bit-exact nearest-prototype equivalence.
  - **Object-Transformation Causality & Cycle-Free Multi-Hop Rollout (`crates/mind_core/src/v2/macro_mind.rs`, `protocol.rs`):** added `pred_spawned_concept: u16` and `spawn_conf: f32` on `CausalEntry`, `MacroMindConfig::enable_spawn_causality`, read-only `spawn_links_active` telemetry, stationary object-transformation detection (`closer_delta.abs() < 0.05` on novel handles or `d_sq > 0.04` same-handle shifts), concept-merge remapping, sparse object-transformation rollout propagation (`Approach(A) -> Act(A) -> Use(B)`), and cycle-free 2-hop uphill `self_proto` relaxation (excluding edges looping back through `cur_self_proto`).
  - **Ring-Ordered Zero-Sort Wilderness Perception (`crates/env_v2/src/wilderness.rs`):** perimeter ring-by-ring scan (`d = 0, 1, 2..=VIEW_RADIUS`) stopping immediately at `10` objects (zero sort, 27% faster adapter: `random` dropped `5.53 → 4.04 µs/at`), and removed fast-churning `day_phase`/`season_phase` from `self_features[9..11]` while keeping felt `tile.temp` & `tile.shelter`.
  - **Tests & Ablations (`crates/mind_core/tests/v2_invariants.rs`, `crates/sim_runner/src/v2_suite.rs`):** 3 new Phase 3.3 invariant tests (`57/57` total) + `no_spawn_caus` ablation and `spawns={:.1}` telemetry in Wilderness Multi-Gen.
  - *(Transparent note on initial draft run: first Phase 3.3 run hit `6/8` [`Gate 4: 16.13 µs/at`, `Arena` births `519`] and caught 3 structural bugs — cyclic `Good -> Bad -> Good` 2-hop leakage + 3 full 192-model scans/tick, continuous `0..1` clocks in `ambient_cues[4..6]` triggering `CueStream` on 94% of ticks, and slow linear `eval_cache` scan + noisy same-handle spawn links. Fixing only those 3 structural bugs yielded the verified scorecard below.)*
- **Verified Phase 3.3 Scorecard (`--bench-speed --suite v2 --seeds 10`, single clean release run):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS** — **`57/57 PASS`**, **0 compiler warnings**, both static audits clean; Phase 1 Speed Gate **`10.06 µs/at` (`120.7 s < 180.0 s`) — PASS**.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — `9.29×` (`214.6t`, `energy=19.60`, `toxic=7.7` vs `77.2t` `no_salience` vs `23.1t` Random; salience `f[4]=2.79, f[11]=1.23, f[9]=1.10, f[14]=2.88` vs `0.67` distractors — honestly dipped from 3.2's `12.00×`).
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`A -> B`): PASS (5/5 sub-criteria)** — late-A habit `58.3% → 8.9%` early-B, peak surprise **`5.50×`** (`0.108 → 0.593`), Adults **`-9.21 → +3.92`**, Newborns `+18.11 → +52.62`.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS** — `548.2t` (**`4,818` eats**, `14.1%` habits, `1.73× >= 1.50×`), speed **`13.50 µs/at < 15.0`** *(down `-1.49 µs/at` from Phase 3.2's `14.99`!)*.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` `757.8t` (`11.8×` Random), **`coop=4,227`** *(up from `3,936`)*, **`give=5,340`**, `recip=678`, `strikes=5,755` *(down from `6,358`)*, `MI=0.00017 bits`.
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS** — `10/10` persisted, `18.0` pop, `637` births, `max_gen=6`, `coop=13,996 (gen1+=11,520)`, `s_rout=8,200` *(honestly trailed `no_social_obs` `737` births / `13,833` gen1+ coop in this run)*.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL (persistence only; speed NOW PASSES!)** — `full` `0/10` persisted, `83` births (`max_gen=2`, `spawns=21.5`, `rout=3,868`, `habit_rate=13.2%`, **`speed=14.81 µs/at < 15.0`**) vs `no_spawn_caus` `0/10`, `82` births (`spawns=0.0`, `rout=3,415`, `13.61 µs/at`) vs `no_routines` `80` births vs `no_social_obs` `91` births (`12.97 µs/at`) vs `random` `55` births (`4.04 µs/at`).
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): PASS (`1.59× >= 1.50×`)** — `full` `73.2t` (`4` births, `993` windfalls, `MI=0.00081` `NULL`, beats `no_cue_stream` `71.3t` & `no_habits` `71.3t`; still trails `no_signals` `121.0t` & `no_marks` `91.6t`).

### Phase 3.4 — Two-Ear Directional Acoustics, Delayed Cue Conditioning, Self-Loop Hygiene & Mortality Diagnostics (COMPLETE)
- **Built (zero domain hacks, zero social rules, single zero-tinkering release evaluation):**
  - **Two-Ear Directional Acoustics (`crates/env_v2/src/crisis_world.rs`, `wilderness.rs`):** encoded heard tokens by source ridge (`ambient_cues[0..6]` = 2 tokens × 3 exposed ridges, `[6..8]` = Shelter Cave weathered marks) in `CrisisFrontierEnv` (physics & `random` `46.1t` bit-identical) and 4 cardinal hearing sectors (`+x/-x/+y/-y`) in `WildernessAdapter` `ambient_cues[4..8]`, plus two-pass `WildernessAdapter` option ordering (Pass A locomotion/`Eat` before Pass B contact manipulations so dense tiles never truncate `Approach` to `d = 2..=4`).
  - **2-Step Delayed Cue Conditioning & Survival-Deficit Hygiene (`crates/mind_core/src/v2/macro_mind.rs`):** added `TraceStep::active_cue_mask: u8` and `update_cue_delayed` propagating 1–2 step delayed outcomes back to near-neutral preparatory/movement steps (`|step.realized_val| < 0.08`) for both ON and OFF cue contrast means; strengthened targetless self-loop attenuation (`sl_cnt >= 2` without positive direct/rollout credit floors at `0.02` comfortable / `0.0` under bodily deficit `min_vital < 0.50`).
  - **Tests & Mortality Telemetry (`v2_invariants.rs`, `env_v2_invariants.rs`, `v2_suite.rs`):** 3 new Phase 3.4 invariant tests (`60/60` total) + `deaths=S/H/I/O` (`DeathCause`) mortality telemetry in Wilderness Multi-Gen.
- **Verified Phase 3.4 Scorecard (`--bench-speed --suite v2 --seeds 10`, single zero-tinkering release run):**
  - **Gate 1 — Architecture, Tests & First Rule Audit: PASS** — **`60/60 PASS`**, **0 compiler warnings**, both static audits clean; Phase 1 Speed Gate **`10.22 µs/at` (`122.6 s < 180.0 s`) — PASS**.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — `9.29×` (`214.6t` vs `77.1t` `no_salience` vs `23.1t` Random; salience `f[4]=2.79, f[11]=1.24, f[9]=1.11, f[14]=2.87` vs `0.67`).
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`A -> B`): PASS (5/5 sub-criteria)** — late-A habit **`60.3% → 8.8%`** early-B, peak surprise `5.35×` (`0.111 → 0.595`), Adults `-10.21 → +3.39`, Newborns `+18.49 → +50.47`.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS** — **`558.2t`** *(+10t over 3.3!)* (**`4,883` eats**, `14.5%` habits, **`1.74× >= 1.50×`**), speed **`13.58 µs/at < 15.0`**.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` **`775.8t`** (`12.1×` Random), `coop=4,160`, `give=5,311`, **`recip=699`**, `strikes=6,067`, `MI=0.00015 bits`.
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS** — `10/10` persisted, **`end_pop=20.6`** *(beats `no_social_obs` `19.5`)*, `births=682`, `max_gen=6`, **`coop=15,763 (gen1+=13,476)`**, **`gen1_surv=567.9t`** *(beats `no_social_obs` `543.6t`)*, `s_rout=8,291`.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL** — `full` `0/10` persisted, **`births=93`** *(now beats ALL ablations: `no_spawn_caus` `87`, `no_routines` `90`, `no_social_obs` `85`, `random` `45`!)*, **`deaths=274/0/9/10` (`S/H/I/O` — 93.5% Starvation, 0% Hypothermia, 3% Injury, 10 Old Age!)**, `rout=4,266`, `speed=15.05 µs/at`.
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): PASS (`1.51× >= 1.50×`, `MI` `NULL`)** — `full` `69.7t` (`4` births, `877` windfalls, **`cues=229`** up 3.8×, `MI=0.00119` `NULL`; trails `no_cue_stream` `74.3t`, `no_marks` `94.1t`, `no_signals` `115.7t`).

### Phase 4 (4A + 4B + 4C) — Optic-Flow Search Persistence, Cooperative Frontier (World 5) & Isolated-Biome Cultural Divergence (COMPLETE)
- **Built (zero domain hacks, zero social rules, zero post-benchmark behavioral knob tinkering):**
  - **4A — Optic-Flow Scene-Shift Detection & Inertial Search Persistence (`crates/mind_core/src/v2/macro_mind.rs`, `v2_invariants.rs`, `v2_suite.rs`):** added domain-agnostic inanimate scene tracking (`prev_scene: [(usize, u32); 8]`, `pack_scene_rel`, `scene_shifted_from_prev` checking strict majority `moved > same`, immune to a single wandering creature while distinguishing real locomotion from wall bumps or dead signals); fixed targetless `self_loop_counts` misclassification; added `MacroMindConfig::enable_search_momentum` (`+0.09` gentle inertial bonus for `5..=10` ticks when `scene_shifted && next_self_proto == prev_self_proto && |realized_val| <= 0.04`), `no_search_mom` ablation in Wilderness Multi-Gen, and 2 unit invariants (`62/62`).
  - **4B — World 5 Cooperative Partial-Observability Frontier (`crates/env_v2/src/coop_frontier.rs`, `env_v2_invariants.rs`, `v2_suite.rs`, `--suite v2-comm`):** built `CoopFrontierEnv` combining rotating heavy cooperative-only quarry physics (`>= 2` distinct bodies extracting within 2 ticks -> `+0.42` energy + `1` food each; solo yields `0`), roaming hazards, scant Base Camp emergency forage (`+0.014` vs `-0.020` burn), symmetric next-tick two-ear directional acoustics (`ambient_cues[0..6]`), optional reproduction (`MAX_COOP_POP = 32`), deterministic `state_hash()`, and **Gate 9A**.
  - **4C — Isolated-Biome Cultural Divergence & Long-Horizon Replay (`crates/sim_runner/src/v2_culture.rs`, `replay_export.rs`, `main.rs`, `--suite v2-culture`):** built **Gate 9B** comparing isolated cohorts with identical DNA and blank-at-birth `MacroHumanMind` across `ColdSteppe` vs `LushRiver` plus an independent `LushRiver #2` matched-biome control (measuring strictly isolated 14-verb Jensen-Shannon Divergence, learned salience cosine distance, and 360-tick cross-biome adult contact shock & drift), added 2 unit invariants (`65/65` total), and extended `--export-replay` to 2,400 ticks (5 seasonal years) + cultural divergence JSON (`1.25 MB`, `91` Wilderness frames, `150` Arena frames, `85` Migration points).
- **Verified Phase 4 Scorecard (`--bench-speed --suite v2 --seeds 10` & `--suite v2-culture --seeds 5`, zero knob tinkering):**
  - **Gate 1 — Architecture, Tests, Audits & Phase 1 Speed: PASS** — **`65/65 PASS`**, **0 compiler warnings**, both static audits clean; Phase 1 Speed Gate **`9.71 µs/at` (`116.5 s < 180.0 s`) — PASS**.
  - **Gate 2 — World 2 Alien Chemistry: PASS** — **`10.70×`** *(up from `9.29×`!)* (`247.1t` vs `78.7t` `no_salience` vs `23.1t` Random; salience `f[4]=2.91, f[11]=1.15, f[9]=1.09, f[14]=2.94` vs `0.66`).
  - **Gate 3 — Test 4 Cross-World "Second Nature" Migration (`A -> B`): PASS (5/5)** — late-A habit **`59.9% → 8.3%`** early-B, peak surprise `5.31×` (`0.112 → 0.592`), Adults `-9.30 → +4.22`, Newborns `+17.52 → +49.82`.
  - **Gate 4 — World 1 Wilderness Zero-Domain Transfer: PASS** — **`563.9t`** (**`5,037` eats** — all-time high!, `14.4%` habits, **`1.76× >= 1.50×`**), speed **`13.19 µs/at < 15.0`**.
  - **Gate 5 — World 3 Macro Social Arena (Exploratory): PASS** — `full` **`779.8t`** (`12.1×` Random), **`coop=4,228`**, `give=5,413`, **`recip=702`**, `strikes=6,071`, `MI=0.00010 bits`.
  - **Gate 6 — World 3 Multi-Gen Culture & Turnover (`2,400t`, `10` seeds): PASS** — `10/10` persisted, `16.5` pop, `641` births, `max_gen=6`, `coop=15,274 (gen1+=12,913)`, **`gen1_surv=585.2t`** *(beats `no_social_obs` `532.6t` by +52.6t)*.
  - **Gate 7 — World 1 Multi-Gen Wilderness (`10` presets, `3,600t`): FAIL** — `full` `0/10` persisted, `92` births (`max_gen=3`, beats `no_search_mom` `85` / `max_gen=2`, trails `no_routines` `103` & `no_social_obs` `99`), `deaths=272/0/7/13`, `rout=5,820`, `speed=15.76 µs/at`.
  - **Gate 8 — World 4 Asymmetric Crisis Frontier (`1,200t`, `10` seeds): FAIL (`1.43× < 1.50×`, `MI` `NULL`)** — `full` `65.8t` (`3` births, `774` windfalls, `cues=215`, `MI=0.00145` `NULL`; trails `no_cue_stream` `75.4t`, `no_marks` `94.1t`, `no_signals` `115.7t`).
  - **Gate 9A — World 5 Cooperative Frontier Communication (`1,200t`, `10` seeds): Survival `FAIL` (`1.44× < 1.50×`), Emergent Signaling `NULL` (`MI = 0.00181 bits`)** — `full` `60.1t` (`215` coop vs Random `41.6t` / `74` coop, `1,499` sigs, `203` cues) trails `no_signals` (`76.9t`, `1` birth, `291` coop) and `no_cue_stream` (`63.1t`, `220` coop).
  - **Gate 9B — Isolated-Biome Cultural Divergence & Contact (`--suite v2-culture --seeds 5`): PASS** — `ColdSteppe` (`87` births) vs `LushRiver` (`99` births), identical DNA & blank mind:
    - **Between-biome Verb JSD:** **`0.01865 bits`** vs within-biome control **`0.00973 bits`** (**`1.92×`**).
    - **Between-biome Learned Salience Cosine Distance:** **`0.01301`** vs within-biome control **`0.00494`** (**`2.63×`**).
    - **Contact Surprise Shock:** migrant pre-migration `0.051` → peak `0.140` (**`2.74× >= 1.50×`**; *honest caveat: native adults entering fresh contact terrain also peaked at `0.140`, and migrant-vs-native JSD widened `0.07284 → 0.12755` while natives outlived migrants `315.9t` vs `303.7t`*).

---

## 2. Honest Diagnosis: What Phases 2–4 Proved

1. **Emergent Cultural Divergence Is Verified (`Gate 9B PASS`):** Identical blank-slate `MacroHumanMind` cohorts with identical DNA, raised in isolation in contrasting `world_core` ecologies (`ColdSteppe` vs `LushRiver`), spontaneously diverge **`1.92×`** in behavior (`JSD`) and **`2.63×`** in learned perceptual salience, and retain persistent adult habits on cross-biome contact.
2. **Wilderness Multi-Gen (`Gate 7`) Falsified the "ExploreMove-Only" Hypothesis (`0/10`, `deaths = 272/0/7/13`):** Optic-flow search persistence lifted Alien Chemistry (`9.29× → 10.70×`), set an all-time Wilderness 3-Yr eating record (`5,037` eats, `13.19 µs/at`), and beat `no_search_mom` (`92` vs `85` births), yet starvation (`272`) still prevented multi-year persistence while `no_routines` hit `103` births (`15` Old Age) and `no_social_obs` hit `99` births. In sparse 48×48 grids, nearby inanimate `Approach(rock/tree)` options outbid neutral `ExploreMove`, and premature routines (`5,820` fires) linger after local food depletes.
3. **Emergent Language Remains `NULL` Even Under Mandatory Cooperation (`Gate 9A: MI = 0.00181 bits`):** Both `CrisisFrontier` (`Gate 8`) and `CoopFrontier` (`Gate 9A`) show the same honest structural result: `no_signals` (`115.7t` / `76.9t`) cleanly beats `full` (`65.8t` / `60.1t`) because short-lived (`~60t`) blank-slate speakers cannot close the 2-tick speaker→listener→mover→lifter co-evolution loop amid `1,499` ungrounded vocalizations.
4. **Core Generalization & Constitutional Integrity:** One blank-at-birth, zero-domain mind passes **7/10** pre-committed gates (`1, 2, 3, 4, 5, 6, 9B`) across **`65/65`** unit & invariant tests with zero social rules and zero domain imports in `mind_core/src/v2/`.

---

## 3. Forward Roadmap — Phase 5 Candidates (Pre-Commit Gates Before Editing)

> Phases 2, 3.1–3.4, and 4 (4A–4C) are **complete & verified**; Phase 5 remains **roadmap only**. Every step obeys [BIBLE.md](BIBLE.md): zero social rules, zero domain hacks in `mind_core/src/v2/`, pre-committed gates, matched-seed ablations, honest reporting.

- **Phase 5A — Breaking the Wilderness Multi-Gen Starvation Ceiling (`Gate 7`):** Investigate why `no_routines` (`103` births) & `no_social_obs` (`99` births) out-reproduce `full` (`92`) and why hungry agents approach neutral rocks/trees instead of migrating out of depleted clearings (e.g., general boredom/habituation on repeatedly approached zero-yield inanimate concepts + stricter routine yield/freshness pruning + hot-path trim to keep Multi-Gen `< 14.5 µs/at`).
- **Phase 5B — Solving the Vocalization Co-Evolution Chicken-and-Egg (`Gates 8 & 9A`):** Diagnose why `no_signals` beats `full` by +28% to +76% in both partial-observability worlds — e.g., **parallel vocalization channel** (speaking doesn't forfeit your entire physical action tick, just like real human speech while walking/lifting!) + longer cooperative survival windows so speaker→listener reinforcement actually has time to bootstrap `I(Context; Token) >= 0.01 bits`.
- **Phase 5C — Multi-Generation Cultural Contact (`Gate 9B` Extended):** Keep reproduction enabled during contact so `gen1+` children born into a mixed migrant+native society can test whether youth blend or select between adult traditions (`BIBLE.md` §7).

---

## 4. Quick-Start Resume Checklist

When picking this project back up in a new session:
1. Read `BIBLE.md` and `plan.md` first.
2. Run `cargo test --workspace` (expect **65/65 PASS**, zero warnings, First Rule audit & zero-domain-import audit clean).
3. Run `cargo run --release -p sim_runner -- --bench-speed --suite v2 --seeds 10` and `--suite v2-culture --seeds 5` (or `--export-replay path.json` to load fresh 2,400-tick runs in `v2_replay_viewer.html`).
4. Pick up at **Phase 5** above — pre-commit exact success gates before editing any code.
5. Phase 1 baseline commands (`--bench-speed`, `--suite layer1`, `--suite layer5`) remain intact as untouched controls.
6. Remember to stay honest: never add social rules or domain hacks to `mind_core/src/v2/`, and always report `PASS`/`NULL`/`FAIL` plainly.

