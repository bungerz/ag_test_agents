# plan.md — Living Master Roadmap & Honest Ledger

> See [BIBLE.md](BIBLE.md) for the non-negotiable First Rule, Mill Principle, architecture boundaries, and scientific honesty contract.
> **Repository:** `https://github.com/bungerz/ag_test_agents.git` (`origin/main`) — Phase 1 (Layers 0–5, `2e92c7d`) and Phase 2 (Macro-Human v2: 2.0 + 2.1 + 2.2) complete.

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

---

## 2. Honest Diagnosis: What Phase 2.1 + 2.2 Proved

1. **Same zero-domain mind solved 3 wildly different worlds in a single run:** Alien Chemistry jumped **`0.93× → 10.01×`** (`231.2t` vs `66.9t` `no_salience` vs `23.1t` Random), Wilderness zero-domain hit **`525.6t` (`1.79×`) at `14.70 µs/at`**, and Macro Arena reached **`898.2t` (`14.0×`) with `4,367` coop (`124.8×` Random)** — all from one blank-at-birth mind with zero domain predicates or macro-action names.
2. **System 1 "Second Nature" habits produce a massive multi-generational survival advantage:** In World 3 multi-gen (`2,400t`), turning habits on vs `no_habits` nearly **tripled births (`52 → 143`)**, **more than doubled end population (`2.8 → 6.0`)**, raised persistence (`7/10 → 9/10`), raised gen1+ survival (`546.1t → 689.0t`), and boosted gen1+ cooperative quarry extractions by **`8.6×` (`409 → 3,520`)**.
3. **Three honest open frontiers:**
   - **Social observation (`no_social_obs` vs `full`):** Tightening social priors closed the Arena multi-gen persistence gap from `6/10 vs 10/10` to `9/10 vs 9/10` and lifted Wilderness births (`86 → 106`, +23%), yet `no_social_obs` still slightly led Arena births (`161` vs `143`) and gen1+ coop (`4,112` vs `3,520`). Pure action-mimicking without observing the *actor's actual homeostatic payoff* (or distinguishing teaching/demonstration from arbitrary idle/walking) still injects noise (`19k–21k` priors).
   - **Wilderness multi-gen persistence (`0/10` at `3,600t`):** Zero-domain `MacroHumanMind` sustains itself for `525.6t` and produces `106` births (2.3× Random), but hasn't yet crossed the winter/multi-gen persistence threshold (`persisted >= 2/10`) that Phase 1's hand-engineered 5-layer predicates reached (`10/30`), and `full` runs at `16.16 µs/at` in multi-gen (vs `14.34 µs/at` `no_social_obs`).
   - **Emergent signaling (`MI = 0.00013 bits`):** Still near zero — no asymmetric ecological payoff yet forces distinct vocal calls to carry meaning.

---

## 3. Forward Roadmap (Macro-Human v2 Path)

> Every future step obeys [BIBLE.md](BIBLE.md): zero social rules, zero domain hacks in `mind_core/src/v2/`, pre-committed gates, matched-seed ablations, honest reporting.

### Phase 2.3 — Outcome-Grounded Social Learning & Long-Horizon Persistence
- Replace blind "thriving peer performed verb" prior seeding with **delta-grounded observation** (`apparent_state` rising during/after the peer's visible verb) so social priors focus on genuinely beneficial behaviors instead of idle/noise verbs.
- Explore why Wilderness multi-gen fades across winters (e.g., thermal/shelter multi-step planning or richer continuous self-state prototypes) without adding any domain predicates.

### Phase 2.4 — Live Visual Viewer & Civilization Horizon
- Lightweight replay viewer reading deterministic snapshots (world state, concept clusters, salience heatmaps, habit vs deliberative firing rate, face-expectation graphs, lineage trees).
- Asymmetric ecological/institutional stress-test worlds (predators/storms, scarcity vs abundance, durable multi-token surface marks) running the exact same `MacroHumanMind`.

---

## 4. Quick-Start Resume Checklist

When picking this project back up in a new session:
1. Read `BIBLE.md` and `plan.md` first.
2. Run `cargo test --workspace` (expect **46/46 PASS**, zero warnings, First Rule audit & zero-domain-import audit clean).
3. Run `cargo run --release -p sim_runner -- --suite v2 --seeds 10` (or `--suite v2-multigen --seeds 10` for Gates 6 & 7 only).
4. Phase 1 baseline commands (`--bench-speed`, `--suite layer1`, `--suite layer5`) remain intact as untouched controls.
5. Remember to stay honest: never add social rules or domain hacks to `mind_core/src/v2/`, and always report `PASS`/`NULL`/`FAIL` plainly.
