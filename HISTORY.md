# plan.md — Living Master Roadmap & Honest Ledger

> See [BIBLE.md](BIBLE.md) for the non-negotiable First Rule, Mill Principle, architecture boundaries, and scientific honesty contract.
> **Repository:** `https://github.com/bungerz/ag_test_agents.git`. Phase 1 (Layers 0-5) and Phase 2 (2.0-2.4) are complete. After Phase 2 two lines of work went on side by side, and on 2027-01-01 they were joined: the mind comes from `claude/inspiring-franklin-8vq4gs` (its Phases 3.1-3.3, told below), and World 5, the culture test and the long replay come from `main` (see [The other line](#the-other-line-mains-phases-31-to-4-joined-2027-01-01)). The phase numbers 3.1 to 3.3 exist twice; below they mean the first line unless it says otherwise.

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

## 2. Honest Diagnosis: What Phase 2 (Complete) Proved

1. **One blank-at-birth, zero-domain mind solved 4 radically different worlds (3/4 with major survival margins):** Alien Chemistry **`10.38×`**, Wilderness **`567.9t` (`1.79×`, `13.40 µs/at`)**, Macro Arena **`884.0t` (`13.8×`, `121×` coop)**, and Crisis Frontier `no_signals` **`141.2t` (`3.06×`)**.
2. **Delta-grounded social observation eliminated noise priors (`-82%` Arena, `-90%` Wilderness):** `full` now matches `no_social_obs` in Arena multi-gen (`9/10` persisted, higher total `coop = 6,877` vs `6,623` and higher `gen1_surv = 677.4t` vs `660.2t`), and System 1 habits drive a huge multi-gen advantage (`140` vs `63` births, `3,083` vs `777` gen1+ coop).
3. **Need-aware System 1 dramatically sharpened shock response:** Early-B migration habit rate dropped **`25.7% → 4.1%`** while Wilderness jumped from `525.6t → 567.9t` and sped up to **`13.40 µs/at`** (multi-gen **`13.48 µs/at`**).
4. **Gate 8 revealed the exact bottleneck behind signaling (`no_signals = 141.2t` vs `full = 56.2t`):** Unrewarded acoustic signals cost stamina + ticks *and* pollute `self_features` (`heard_a`, `heard_b`), fragmenting `self_proto` states so agents learn 4× slower under lethal pressure. Next paradigm leap (Phase 3): **decouple auditory/communication channels from bodily `self_proto` state discovery** (separate attentional stream / gated cue salience) so meaningless babbling cannot sabotage basic survival learning, and give signals real asymmetric survival leverage.

---

## 3. Forward Roadmap — Phase 3: Temporal Skills, Grounded Communication & Cultural Divergence

> Every step obeys [BIBLE.md](BIBLE.md): zero social rules, zero domain hacks in `mind_core/src/v2/`, pre-committed gates, matched-seed ablations, honest reporting.

### Phase 3.1 — Sounds That Don't Confuse, and Skills Made of Several Steps (FINISHED: 4 PASS, 1 NULL, 2 FAIL)
> Everything down to "May look worse" was written and committed **before** any change in behaviour, so the pass marks can be checked against the results.

**What the code showed first (matched worlds, seeds `0-19`):**
- **Phase 2's explanation of the sound problem is half right.** Crisis world, mean life: `55.6t` with sounds, `91.1t` when sounds can be made but nobody hears them, `151.9t` without sounds. Hearing confuses people, but wasted turns or false credit do more than half of the harm.
- **Hearing is broken.** Sounds are erased at the start of each tick, so people only hear those who acted earlier in the same tick.
- **Two hand-written rules are in the v2 mind.** `face_adj` tells people to approach who they like and avoid who they dislike, and a copied action promises energy nobody saw. Test for anything built in: *if it is like DNA, keep it; if it is tinkering, remove it.*
- **False credit.** Whatever happened before a meal gets credit for the meal.
- **More than 9 in 10 wilderness deaths are starvation.** 0 of 200 worlds last `3,600t`.

**Steps, one at a time, each with a failing test first:**
1. **Repairs:** (a) everyone hears a sound at exactly one decision; (b) `face_adj` goes, what to do about a person must be learned; (c) a copied action only says "it looked good for them"; (d) an earlier action earns only what it brings above the person's average.
2. **A separate sense for cues:** sounds and place marks leave the bodily state. A cue changes a choice only once its effect is clearly beyond luck. "This person hurt or helped me" is a cue like any other.
3. **Skills of 2-4 steps,** judged by their whole result, failures included, given up when surprised or in acute need, bounded (`MAX_ROUTINES = 32`) and forgotten when unused.

**Pass marks (fresh seeds `100-119`, run once):**

| # | Gate | Pass when |
|---|---|---|
| 1 | Correct | All tests pass, no warnings, replay identical, Phase 1 results unchanged |
| 2 | Limits | `< 15.0 µs` per person per tick in both wilderness runs; memory bounds hold |
| 3 | Sounds no longer harm | Crisis `full` lives `>= 1.50×` Random **and** is not significantly worse than `no_signals` |
| 4 | People last | `>= 20%` of 200 wilderness worlds persist (the old "2 of 10") |
| 5 | Second nature | `>= 30%` of late actions are habits or skills, and the other four parts of old Gate 3 hold |
| 6 | Skills matter | `full` significantly better than `no_routines` in wilderness births or persistence |
| 7 | Nothing lost | Old Gates 2, 4, 5, 6 still pass at unchanged bars |

Gates 1 and 2 are required, the rest are reported as PASS, NULL or FAIL. "Significantly" means a 95% range of matched-world differences that excludes zero, or exact McNemar `p < 0.05` on persisting worlds. Whether sounds gain meaning is reported, not promised: in the crisis world a listener cannot tell where a sound comes from.

**May look worse, said in advance:** survival can drop after 1b and 1c, and people may strike each other more until they learn better.

#### Result (fresh seeds `100-119`, run once on `6eb5376`)

| # | Gate | Verdict | Measured |
|---|---|---|---|
| 1 | Correct | **PASS** | `78/78` tests, no warnings, replay identical, Phase 1 `layer1` and `layer5` unchanged |
| 2 | Limits | **PASS** | `7.86` and `8.27 µs` per person per tick, **on a faster machine, see below** |
| 3 | Sounds no longer harm | **FAIL** | `4.00×` Random (bar `1.50×`), but still worse than `no_signals`: `181.6t` against `244.2t`, 3 against 17 of 20 worlds last |
| 4 | People last | **FAIL** | 0 of 200 wilderness worlds |
| 5 | Second nature | **PASS** | `56.8%` of late actions: `7.9%` habits + `48.9%` skills; the other four parts hold |
| 6 | Skills matter | **NULL** | Wilderness births `+0.2` [-0.1, +0.4], 0 against 0 worlds last. **Life is clearly shorter with skills: `-15.0t`** [-23.5, -6.7] |
| 7 | Nothing lost | **PASS** | Alien `11.43×`, wilderness `1.82×`, arena `15.46×`, arena over generations holds |

**Before and after, same fresh worlds (mean difference, 95% range):**

| World | Life | Births per world | Worlds that last | |
|---|---|---|---|---|
| Crisis | `+115.8t` [+103, +129] | `+10.2` [+7.1, +14.0] | 0 → 3 of 20 | better |
| Alien | `+42.2t` [+3, +82] | none possible | 20 → 20 of 20 | better |
| Arena over generations | `-107.3t` [-160, -53] | `+58.0` [+53, +63] | 16 → 20 of 20 | mixed: many more, younger people |
| Arena | `-21.4t` [-61, +19] | none possible | 20 → 20 of 20 | no clear change |
| Wilderness | `-15.0t` [-26, -4] | none possible | 7 → 6 of 200 | **worse** |
| Wilderness over generations | `+5.5t` [-3, +14] | `-1.8` [-2.2, -1.4] | 0 → 0 of 200 | **worse** |

**Read the results with this in mind:**
- **Gate 2 may not hold on the other machine.** The unchanged "before" version needs `5.92 µs` here, and Phase 2 reported `13.40 µs` for it. This phase made people about a third slower to compute (`5.92 → 7.86`, `6.35 → 8.27`). On the Phase 2 machine that would be about `18 µs`, above the bar. Measure it there.
- **Gate 5 passes because of skills, not habits.** Single habits fell from `24.2%` to `7.9%`. The skills do real work in the alien world: `35.0` meals and `0.1` poisonings per 100 skill steps, against `23.6` and `7.2` per 100 thought-out steps (development probe). But only 1% of skill steps treat food before eating it, so the hardest chain is rarely a skill.
- **Skills help in the arena over generations (`+104.8t`), and hurt in the crisis world (`-28.7t`, `-6.0` births) and the wilderness.** Why they hurt is not known; in the crisis world three quarters of all skill steps are waiting.
- **Habits no longer make a clear difference** in any world where this was tested (arena, arena over generations, crisis). Before this phase they brought `+6.8` births per world in the arena over generations (same fresh seeds).
- **People became rougher in the arena,** as said in advance: gifts `14,469 → 8,711`, strikes `11,948 → 15,193`.

#### What was built, and what each step did (development seeds `0-19`)

| Step | Effect |
|---|---|
| 1a. Everyone hears a sound once | Arena over generations `-12.4` births, 17 → 4 of 20 worlds last: hearing more confused people more |
| 1b. `face_adj` removed | Wilderness `-39.9t`, and `-2.4` births over generations; arena `+63.8t`. The rule did help people, but it was ours, not theirs |
| 1c. Copied action promises nothing unseen | Wilderness over generations `+11.3t`, nothing else clear |
| 1d. Fair credit | Alien `+34t`; arena over generations `-1.6` births; late habits `25.4% → 18.3%`, so part of them rested on false credit |
| 2. `cues.rs`, a separate sense | Arena over generations 2 → 20 of 20 worlds last, `+70.9` births, and `-436t` mean life because there are now many more young people; crisis `+30.3t` |
| 2b. What an action did anywhere counts in a new situation (**added to the plan**) | Crisis `+80.9t`, `+8.4` births; wilderness `+19.8t`, over generations `+19.5t` |
| 3. `routines.rs`, skills of 2-4 steps | Alien `+66.7t`; arena over generations `+55t`, `+11.9` births; **wilderness `-12.7t`**; no clear change in crisis or wilderness over generations |
| 3b. Imagination counts only what is possible (**added to the plan**, also repairs a bug of 2b) | Crisis `+40.1t`, `+7.7` births; wilderness `+12.8t`, and `+0.8` births over generations |

- **Tried and dropped, because they did not clearly help:** room for 1,500 memories of actions instead of 192, less doubt about an action that went as expected, giving up a stuck skill sooner, letting skills grow one step at a time.
- **Guarding tests:** 15 new ones in `v2_invariants.rs`, 2 in `env_v2_invariants.rs`, and the unit tests in `cues.rs`, `routines.rs` and `stats.rs`. One bar changed after step 3: `v2_a_sequence_that_keeps_paying_becomes_one_skill` asked for 100 meals and `1.5×` those without skills, and now asks for 83 and `5×` (measured: 95 against 9), because 3b values longer skills less.

#### Honest diagnosis
1. **Sounds no longer confuse anyone, but nobody uses them either.** `full` and `no_hearing` are now identical in every crisis world: no sound ever proved useful enough to change a choice. What remains is the cost of making sounds, about 8% of all turns (development seeds) in a world where turns are life.
2. **The wilderness can feed people.** A hand-written test player (for measuring only, not in the code) lives `1,211t` in the same lands where people lived `564t`.
3. **Correction: the bottleneck is not searching, it is effort.** This ledger first said that hungry people die because they don't go and look for food. That was a guess, and a test showed it wrong. In a scratch copy, one sensible behaviour at a time was forced (100 worlds of wilderness over generations, development seeds):

| Forced, for measuring only | Worlds that last | Births |
|---|---|---|
| Nothing (as now) | 0 | 722 |
| Search when hungry with no food in view | 0 | 893 |
| Rest when nothing is lacking | **40** | **9,576** |
| Both, and go to food and eat it when hungry | 62 | 12,681 |

   When activity costs no more energy than rest, people live `935t` instead of `541t`. They wear themselves out while they lack nothing. Resting must be nearly complete to help: with 50, 80, 90 and 95% rest in such moments, 1, 5, 8 and 11 of 50 worlds last.
4. **Why they don't rest.** When nothing is lacking, 97% of their thought-out choices are something else. They do know that rest is slightly better (`0.014` against `0.006`), but curiosity (`+0.07`) and random noise in the choice (`+0.02`) drown that out. In the body, comfort *raises* curiosity (`feelings.rs`), and effort is not felt at all at full stamina (`need_weights`). **But even without curiosity and noise they rest only 16% of the time,** because small imagined gains still win: in 53% of the other cases they go to something or eat. The mind counts a meal as a full gain even when the body is already full.
5. **No single change fixes it.** Tried in scratch copies, none made a world last: feeling tiredness more strongly (births `448 → 1,005` at best, shorter lives), no curiosity after childhood, no curiosity or noise while nothing is lacking.

---

### What comes next (agreed 2027-01-01, replaces the old 3.2 and 3.3)

**The test for every part:** it is either something a body is born with (DNA), or how the mind learns in general. Anything else is tinkering and stays out. No forced behaviour, and no trying numbers until one works.

**The wilderness is the main world.** The other worlds only check that nothing is harmed. Phase 3.1 improved the crisis world a lot while the wilderness got slightly worse.

### Phase 3.2 — People Who Last (FINISHED: 5 PASS, 1 FAIL)
> Everything down to "Said in advance" was written and approved **before** any code.

**Goal:** people spare themselves when nothing is lacking and act when something is, without anyone telling them to. Nowhere may the code say "rest".

**Three parts, in this order, one commit each, each with a failing test first:**

| Part | DNA or model | Today | Change |
|---|---|---|---|
| A. A full body gains nothing more | Model | A meal is imagined as the same gain for a full and an empty body | An imagined gain can never be more than what the body still lacks |
| B. Doubt decides how much one tries | Model | A fixed random wobble (`0.06`), and a curiosity bonus for every untried combination of place, thing and action, which never run out | The wobble shrinks as one gets to know an action. Curiosity follows how much was really learned lately, and fades where trying teaches nothing new. This **removes** hand-set numbers |
| C. Effort is felt | DNA | At full strength, effort costs nothing in the mind, and comfort raises curiosity | The body feels effort at all times, and a pressing need drowns that feeling, as pain drowns tiredness. Comfort no longer feeds curiosity; newness does |

**Pass marks (fresh seeds `200-219`, run once):**

| # | Gate | Pass when |
|---|---|---|
| 1 | Correct | All tests pass, no warnings, replay identical, Phase 1 results unchanged |
| 2 | Limits | `< 15.0 µs` per person per tick, and at most 5% slower than before on the same machine |
| 3 | People last | `>= 20%` of 200 wilderness worlds last `3,600t` |
| 4 | Nobody grows dull | After moving to the changed world, people still learn the new food (the other four parts of old Gate 3 hold) |
| 5 | Nothing lost | Old Gates 2, 4, 5, 6 pass at unchanged bars, and crisis `full` lives `>= 1.50×` Random |
| 6 | Every part earns its place | Without it, clearly fewer worlds last or fewer are born in the wilderness. A part that fails this is taken out again |

Gates 1 and 2 are required, the rest are reported as PASS, NULL or FAIL. How often people rest is reported, not a pass mark, so that nobody is tempted to aim at it.

**Against tinkering:** each part is built once from its principle, not tuned on survival. If worlds still die after A, B and C, that is the result: it is reported, and no fourth part is added in this phase.

**Said in advance:** this may fail, because resting has to be nearly complete before worlds last. The body change in C also reaches the Phase 1 minds, so it gets its own field and the old value stays for them. If worlds do last, they get more crowded and may starve together later.

#### Result (fresh seeds `200-219`, run once on `a46a106`)

| # | Gate | Verdict | Measured |
|---|---|---|---|
| 1 | Correct | **PASS** | `86/86` tests, no warnings, replay identical, Phase 1 `layer1` and `layer5` unchanged |
| 2 | Limits | **PASS** | `7.22` and `8.06 µs` per person per tick; before, alternating on the same machine: `7.78` and `8.11` (middle of three runs each) |
| 3 | People last | **FAIL** | 0 of 200 wilderness worlds over generations, as before |
| 4 | Nobody grows dull | **PASS** | All four parts hold |
| 5 | Nothing lost | **PASS** | Alien `20.18×`, wilderness `1.89×`, arena `15.10×`, arena over generations holds, crisis `4.59×` Random |
| 6 | Every part earns its place | **PASS** | Births per wilderness world: A `+0.9` [+0.0, +1.7], B `+12.4` [+11.5, +13.4], C `+1.0` [+0.3, +1.8]. A and C only just, B clearly |

**Before and after, same fresh worlds (mean difference, 95% range):**

| World | Life | Births per world | Worlds that last | |
|---|---|---|---|---|
| Wilderness over generations | `-68.2t` [-76, -60] | `+13.3` [+12.3, +14.3] (`1,475 → 4,135` in all) | 0 → 0 of 200 | mixed: 2.8× the births, longest line 3 → 7 generations, shorter lives |
| Wilderness | `+12.2t` [+2, +23] | none possible | 6 → 9 of 200 | slightly better |
| Alien | `+161.9t` [+112, +211] | none possible | 20 → 20 of 20 | better |
| Crisis | `+23.2t` [+3, +43] | `+8.2` [+2.6, +14.1] | 5 → 9 of 20 | better |
| Arena over generations | `+28.5t` [+2, +58] | `-3.1` [-5.8, -0.6] | 20 → 20 of 20 | mixed |
| Arena | `-60.9t` [-105, -16] | none possible | 20 → 20 of 20 | **worse** |

People also became gentler in the arena over generations (strikes `69,154 → 44,659`), but gifts fell too (`44,700 → 26,413`).

#### What was built
- **A. A full body gains nothing more** (`Body::lacks`). Someone who often ate when full used to unlearn the meal, and did not choose it when hungry again (0 of 200 in the test, now over 170).
- **B. Doubt decides how much one tries.** A new thing is interesting only as far as getting to know such things makes one less wrong. Where nothing comes of it, or where all is luck, interest fades; it returns when there is something to learn. The wobble shrinks with doubt.
- **C. Effort is felt.** Losing strength always counts, at the usual inborn weight, and a pressing need drowns it. Curiosity follows the new feeling `newness`, no longer comfort. The Phase 1 minds keep their old `curiosity`.

**Said plainly:**
- **B was corrected twice before its commit.** The first version followed how *wrong* one is instead of how much one *learns*, so pure luck stayed interesting for ever. It also counted repeated tries as first tries. Tests showed both. The effect in the wilderness was similar before and after the correction (births `+11.7` and `+12.7` per world against part A, development seeds).
- **B removed fewer hand-set numbers than planned.** The fixed pull of untried things and the fixed wobble are gone for known actions. How strongly curiosity counts at all is still set by hand, and so is what a newborn expects of new things.
- **Two older tests were rewritten.** The caution test now counts 600 choices instead of 12, at the same bar (83%). The full-body meal test now offers something useful next to the meal, because the mind no longer wobbles between equal options.

#### Honest diagnosis
1. **People still wear themselves out.** When nothing is lacking they rest `6%` of the time (after part A `4%`, development seeds). The mind now knows more clearly that resting is better, and it does so more often with age: 5% in childhood, 11-19% in the second half of life. But 80% of all calm moments are in the first third of life, and there the pull of curiosity is several times stronger (`0.02` to `0.04`, against `0.003` to `0.006` for resting, development seeds). As the plan demands, nothing was added or tuned after this.
2. **More births do not make a world last.** There are 2.8× as many, but the newborn die young: 99% of all deaths are still starvation.
3. **Copying and skills do harm in the wilderness.** Neither was part of this phase. On these same worlds, the mind from before this phase lost nothing clear by copying (`-0.5t` life), nor by skills in the crisis world (`-19.1t` [-43, +5]). Both harms became clear in this phase. A guess, not tested: a copied action looks good until one tries it, and that promise now wins more often.

| Compared with the full mind | Wilderness over generations | Crisis |
|---|---|---|
| Without copying (fresh seeds) | births `+3.0`, life `+35.6t` | not tested |
| Without skills (fresh seeds) | births `+2.2`, life `+14.0t` | births `+26.8`, life `+87.7t`, 19 instead of 9 of 20 worlds last |
| Without both (development seeds) | births `+5.8`, life `+64.2t`, still 0 worlds last | births `+27.1`, life `+81.0t`, 19 instead of 9 of 20 worlds last |

   Without both, the arena over generations has `+10.6` births but `-86.4t` life. Skills lengthen life there, so the ability is not useless. Why it harms elsewhere is **not known yet**.

---

### Step back: the whole project against `BIBLE.md` (2027-01-01)

**In one sentence:** we kept building upper floors (sounds, marks, faces, skills, test worlds) on a ground floor that does not hold.

| The BIBLE asks for | Where we are | Verdict |
|---|---|---|
| A rich nature | The wilderness is rich and can carry people. On today's code the Phase 1 mind lasts 25 years (44 generations) in 3 of 10 lands; on the older branch `claude/epic-brahmagupta-x54h68` in 136 of 200 worlds | Good: nature is not the problem |
| A body | Hunger, cold, pain, fatigue and ageing work. **v2 eyes cannot tell a full plant from a stripped one** (`matter_features`) | **Gap** |
| Seven feelings | v2 uses closeness, fear and curiosity. **Anger, pride and minding bad treatment reach the mind and are never used.** Care counts a little, through closeness | **Gap** |
| A mind that can learn anything | Notices, remembers, tries, forgets. Imagines 1-2 steps ahead (Phase 1: up to 4). Copying does harm. Nothing is learned from leftover things | Partly |
| The Mill Principle | Never tested with v2. In the v2 wilderness nobody counts what people build, shape, burn or mark | **We are not looking** |
| People living together early, no polishing of one piece | With v2, people last only in small test rooms with 4 places | Not met |
| Things one person cannot do alone | In the test rooms we placed them ourselves (a quarry for 2, a defence by 3), so they do not count as something people made | Honest, but answers nothing |
| Honesty | Fixed pass marks, fresh seeds, failures reported | Good |
| No knob turning | The v2 mind holds about 170 numbers set by hand | New parts should remove numbers |

- **A mistake in how we planned:** the older branch had already measured that seeing how full a plant is brought `+342` births per world and took lasting worlds from 76 to 110 of 200, by far its largest gain. It was approved there as part of the body. Phases 3.1 and 3.2 were planned without looking at that branch.
- **v2 stays.** The Phase 1 mind rests on senses and actions written by hand (what is food, what is a tool). Its lessons are taken over, not its code, and it serves as a measuring stick.

### Phase 3.3 — The Ground First (DONE 2027-01-01: 5 gates PASS, 1 FAIL)
> Everything down to "Said in advance" was written and committed **before** any code.

**Steps, one commit each, every change with a failing test first (development seeds `0-19`):**

| Step | What |
|---|---|
| 0. Look | No change in behaviour. Count strikes on empty plants, what people shape, bind, burn and place, animals brought down together, gifts, children who grow up, and time spent with the same people. Run the v2 and the Phase 1 mind for 25 years in the same worlds |
| 1. Eyes (body) | How full a plant is becomes one more unnamed thing to see. Nothing says what it is good for. Arm `no_eyes` |
| 2. Watching (how the mind learns) | A watched action counts only as far as people do better after it than they usually do. Failures count too, and one's own experience weighs more. Removes hand-set numbers |
| 3. Skills | Trace first why they harm. One repair if a general flaw in learning shows up. If not, or if they still do harm, they are switched off in every world |
| 4. Final run | Once, on fresh seeds `300-319` |

**Pass marks:**

| # | Gate | Pass when |
|---|---|---|
| 1 | Correct | All tests pass, no warnings, replay identical, Phase 1 results unchanged |
| 2 | Limits | `< 15.0 µs` per person per tick, and at most 5% slower than before on the same machine |
| 3 | People last | `>= 20%` of 200 wilderness worlds last `3,600t` (same bar as before) |
| 4 | Eyes matter | Clearly fewer strikes on empty plants and clearly more births than `no_eyes` |
| 5 | Nothing we built does harm | In the wilderness over generations and the crisis world, births and lasting worlds are not clearly worse than without copying, or without skills |
| 6 | Nothing lost | Old Gates 2, 4, 5, 6, the four migration parts, and crisis `>= 1.50×` Random |

Gates 1 and 2 are required, the rest are reported as PASS, NULL or FAIL. "Clearly" means a 95% range that excludes zero, or McNemar `p < 0.05` for lasting worlds. Reported but not pass marks: the 25-year comparison, and what people make. **No tuning:** each part is built once from its principle.

**Said in advance:** eyes may help v2 less than Phase 1, because v2 must first learn what a full plant means. The harshest lands may stay empty. If skills go, the alien world and the arena get worse.

#### Result (fresh seeds `300-319`, run once on `5bd1858`)

| # | Gate | Verdict | Measured |
|---|---|---|---|
| 1 | Correct | **PASS** | `109/109` tests, no warnings, replay identical, Phase 1 `layer1` and `layer5` unchanged |
| 2 | Limits | **PASS** | `7.09` and `8.38 µs` per person per tick in the final run, before `7.41` and `8.35`. In turn on the same machine: 2-3% faster with founders only, 3% slower over generations |
| 3 | People last | **FAIL** | **28 of 200** wilderness worlds last, the bar is 40. Before 3.3 it was 0 on these same worlds (`p < 0.001`) |
| 4 | Eyes matter | **PASS** | Strikes on empty plants 35% instead of 54% (`-19.0` points [-19.8, -18.3]), births `+17.9` [+11.8, +24.5] against `no_eyes` |
| 5 | Nothing we built does harm | **PASS** | Copying: births `+12.8` [+7.6, +19.0], 28 against 20 worlds last (`p = 0.13`); no clear change in the crisis world. Skills: switched off, so this half passes by taking them away, not by making them good |
| 6 | Nothing lost | **PASS** | Alien `21.27×`, wilderness `2.09×`, arena `16.26×`, arena over generations and all four migration parts hold, crisis `7.00×` Random |

**Before and after, same fresh worlds (mean difference, 95% range):**

| World | Life | Births per world | Worlds that last | |
|---|---|---|---|---|
| Wilderness over generations | `+127.5t` [+122, +133] | `+44.6` [+37.0, +52.8] (`4,376 → 13,292` in all) | 0 → 28 of 200 | better; longest line 7 → 18 generations |
| Wilderness | `+128.3t` [+115, +141] | none possible | 0 → 18 of 200 | better |
| Crisis | `+94.0t` [+60, +132] | `+28.4` [+20.8, +35.7] | 8 → 20 of 20 | better |
| Arena | `+100.3t` [+59, +142] | none possible | 20 → 20 of 20 | better |
| Alien | `+31.4t` [-3, +69] | none possible | 20 → 20 of 20 | no clear change |
| Arena over generations | `+1.9t` [-24, +26] | `+0.1` [-2.4, +2.8] | 20 → 20 of 20 | no clear change |

**Said plainly:**
- **Not all of the gain is learning.** Random people live `+31t` longer in the wilderness too, since the bias in what people see was repaired in step 1. They get `+0.7` births per world from it, against `+44.6` for the full mind.
- **Lasting worlds are easy worlds.** The river land keeps its people in 14 of 20 cases, the dense woods in 8, the temperate valley in 4, the windy coast and the mixed frontier in 1 each. The other five lands are empty every time.
- **Lasting here means 7.5 years (3,600 ticks). In the 25-year run nobody is left at the end** (see below).
- **Copying lengthens the line, not the life:** people live `-14.7t` [-21, -8] shorter with it, and have more children.
- **Sounds, marks and habits still cost life in the crisis world:** `-225t` [-265, -182], `-98t` [-140, -53] and `-41t` [-79, -0.3]. Births and lasting worlds are not worse. Gate 5 did not ask about them. Still no sound or mark has gained any meaning.

**25 years, both minds in the same 30 lands (not a pass mark):**

| | v2 before 3.3 | v2 now | Phase 1 mind |
|---|---|---|---|
| Lands where people last | 0 | **0** | **7** (`p = 0.016` against v2 now) |
| Years with people, of 25 | 2.6 | 5.4 | 9.9 |
| Births per land | 27 | 69 | 184 |
| Longest line in generations | 5 | 14 | 47 |
| Average life | `395t` | `544t` | `491t` |
| Births per 1,000 ticks lived | | 1.37 | 1.80 |

People with the v2 mind now live longer than those with the Phase 1 mind, but have a quarter fewer children for the time they live. That is a clue, not an explanation.

**What people make** (per 1,000 ticks lived, not a pass mark): 7.1 things bound, 1.4 shaped, 2.3 fires, 16 shelters, 15 gifts (1.9 of them food). Random people do as much or more of everything but shelters and gifts. So there is no sign yet that anyone builds *for* something. People near each other are still near a season later in 18% of cases (any two people 4%), which Random people reach as well (26%).

**Where this leads:** the bar was missed, so the right-hand column of "After That" holds. No more small repairs. Next, both minds go into the same lands, to find the general ability v2 lacks.

#### Ledger of the steps (development seeds)

- **Step 0, looking.** No world changed by a single bit; `89/89` tests. New file `crates/sim_runner/src/doings.rs` only watches. New experiment `--bench long_run` (25 years, 24 founders of mixed ages, both minds in the same lands; left out of the default run).
  - **Half of all strikes on plants hit an empty one:** 52% over generations (55% with founders only), 24% for Random. **Without skills it is 28%**, a first clue to why skills harm.
  - 25 years, 30 worlds: the Phase 1 mind lasts in 8, v2 in 0 (`p = 0.008`), with 222 against 26 births per world. People are there for 11.4 against 2.8 years.
  - **Correction to the step back above:** children do not die young in v2. 86-87% grow up (95% in Phase 1). It is young adults who starve.
  - People who are near each other are still near a season later more often than any two people are (16% against 4%), but Random people are too (24% against 9%), so that is no sign of groups yet.
- **Step 1, eyes.** `96/96` tests. Births over generations went from about 21 to 34 per world (`+12.7 [+10.9, +14.8]`), and with founders only 20 of 200 worlds last instead of 2.
  - How full a plant is became trait 16 (nothing says what it is good for). **On its own this did nothing** (`-0.3` births `[-1.1, +0.5]` against `no_eyes`): people saw the difference and could not learn what it meant.
  - **An addition to the approved plan, and the biggest gain of the three.** The reason was a general gap: v2 noticed only what a deed does to its own body, never what it does to the things around. Fruit that falls off a plant feeds nobody until it is picked up and eaten, so a full and an empty plant felt the same to strike. New `results.rs`: people notice which kinds of thing come within reach after a deed, more often than usual, and which trait of the thing went with that, as far as it is beyond luck. They count on it when they choose, one more step ahead each time. It knows no kinds of thing and no traits, only numbers. Without it: `-11.4` births `[-13.4, -9.6]`. With it, the eyes matter too: `+5.8 [+4.0, +7.6]` against `no_eyes`. Newborns still favour nothing (test).
  - **A bias in the eyes, found on the way and repaired:** with more things around than people can take in, they saw a third more of what lay to the north than to the south. They now look outwards evenly on every side, which is also faster.
  - **A test bar was corrected:** the test that one bad experience makes careful asked for 83% of 600 choices and had passed by luck. Over 48,000 choices the old code reaches 81.8%, the new 81.4%. It now counts 12,000 choices with a bar of 80%.
  - Speed: 3 to 5% slower than before, right at the limit, after making the scan of the surroundings and the look ahead cheaper.
  - **What the eyes did not do:** 64% of all strikes still hit an empty plant, as many as without eyes. **Without skills it is 31%.** More than half of all strikes come from a skill that runs on, a quarter of them although the same mind knows that nothing will come of it. That is for step 3.
- **Step 2, watching others.** `106/106` tests. Births over generations `34 → 49` per world (`+14.7 [+11.5, +18.0]` against step 1), lasting worlds 10 instead of 2 of 200. **For the first time copying helps on this line:** `+6.9` births `[+3.8, +10.3]` and 10 against 3 lasting worlds (`p = 0.039`) against `no_social_obs`, where it used to cost births (`-5.2`). Lives are a little shorter with it (`-8.7t [-15.2, -2.1]`), and in the crisis world it makes no clear difference.
  - New `watching.rs`: a deed seen in others counts only as far as people then look better than they usually do at the time, and only as far as that is more than luck. Failures count. What follows over the next ten moments counts too, as for one's own deeds, because hard work tires people before it feeds them. The more often one has done it oneself, the less it counts.
  - **The old copying had never worked at all.** Besides the false credit, it filed what others did under how far the thing was from the *watcher*, so nobody ever found it again: in a clean test the useful deed was copied by 192 of 400, a coin toss.
  - **An addition to the eyes:** people now see *what* someone has their hands on, not only which action it is. When the mind had to guess that from what was nearby, it became superstitious: eating things that are no food turned into the most common action and births halved.
  - **A flaw in the worlds, found on the way:** everyone newborn looked completely unwell for one moment, because feelings were worked out only at the end of a tick. Whatever they did first seemed to have healed them (`0 → 0.92`), and everybody copied it. People now look as well as they are from the first moment (test). This was most of the harm.
  - **A test was replaced:** the old one wanted the first own try to wipe out what was seen. The approved plan says own experience *weighs more*, and the new test asks for that.
  - Speed: about 20% slower at first. Comparing things four traits at a time and a cheaper way to weigh things up brought that to 6-7% slower than before 3.3, **still over the limit of 5%**. None of this changed a single result (`200/200` worlds the same).
  - **What is left is skills:** without them births are `+17.0 [+11.5, +23.0]` higher and 27 instead of 10 worlds last (`p = 0.001`).
- **Step 3, skills: repaired once, and then switched off,** as the plan said for this case. `109/109` tests.
  - **The flaw.** A skill promised `+0.18` on average and brought `-0.03`, and practice never corrected that: whenever its steps happened to follow each other by chance and ended well, that counted as proof. Such cases were picked because they ended well. Nobody noticed how often the steps began and led nowhere. "Strike, then eat" on an empty plant paid off in 1% of its runs.
  - **The repair,** from the same principle as for single deeds (3.1) and for copying (step 2): a skill promises what comes of *setting out* to do it. In the failing test someone set out 399 of 400 times on a skill that cost them every time. It helped (`+3.4` births `[-0.1, +6.9]`, 19 instead of 10 of 200 worlds last) but **skills still did harm:** `-13.7` births `[-19.4, -8.2]` and, in the crisis world, `-17.9 [-25.2, -11.1]` against having none.
  - **So they are off in every world.** The code and its tests stay, and the experiment `with_skills` keeps showing what they would do. Without them 35% of strikes hit an empty plant; with skills it was 67% before the repair and 52% after it. A loss was expected in the alien world and the arena: compared with before 3.3 neither is worse, but in the arena over generations people live shorter without skills (`-96t`) and have more children (`+10`).
  - **A test was made stricter:** "newborns favour neither bush" counted the first 12 moments, when they have already begun to learn (67% from the 5th moment on). It now counts the first 4 over 2,000 lives (49.6%) with less than half the margin.
  - Speed: **back inside the limit of 5%.** With founders only it is about 2% faster than before 3.3 (`7.20` against `7.36 µs`), over generations about 3% slower (`8.40` against `8.13 µs`). Switching skills off had first made it 13% slower, because people then think about every step instead of letting a skill run on. Now all known deeds are weighed side by side (`scales.rs`), and a full memory forgets one deed without making its whole index anew. Not a single result changed.
  - **Where that leaves us on the development seeds:** births `21 → 66` per world and 27 of 200 worlds last (none before 3.3). Gates 4, 5 and 6 pass there, gate 3 (20%) does not yet.

### After That

Replaced by Phase 5 below. **On hold until people last:** new sounds, marks, more test rooms, separate groups.

---

### The other line: `main`'s Phases 3.1 to 4 (joined 2027-01-01)

`main` went its own way from `a0ddd6b` (`04d0b20` to `500f186`). Its full ledger is in `plan.md` at `500f186`.

**What it built:** a gated cue stream with two-ear hearing, routines of 2-4 steps, competence and reliability in the face models, links from a deed to what it turns into, a push to keep walking while searching, World 5 (`CoopFrontierEnv`), a culture test (`v2_culture.rs`) and a replay of five years. By its own count 7 of 10 gates passed; worlds over generations, the crisis world and World 5 did not.

**Why the mind comes from the first line:** both minds in the same 200 wilderness worlds over generations, `3,600t`, development seeds `0-19`. The test run gives exactly the numbers `main` reported for its Gate 7 (92 births, 272 starved).

| Mind | Worlds that last | Births per world | Life |
|---|---|---|---|
| `main` | 0 | 9.0 | `468t` |
| `main` without routines, copying, cue stream and face models | 0 | 7.6 | `521t` |
| First line | **27** | **65.9** | `563t` |

`main`'s mind also kept `face_adj`, the rule that liking someone makes one walk up to them, and added to it. That is ours and not theirs, so it breaks the First Rule.

**Kept from `main`:** World 5 (now one more world in the suite, with `no_signals` and `no_hearing`), the culture test (now with matched sets and 95% ranges), the five-year replay. **Left behind, in the git history:** its mind and that mind's tests. Hearing where a sound comes from is used in World 5 only; elsewhere it waits with all other work on sounds.

**Check of the join:** every result of the first line is the same to the last digit, in 200 wilderness worlds over generations and 300 others. `112/112` tests.

**What `main`'s two tests say about the joined mind** (20 seeds each):
- **World 5:** life `161t` against Random `42t`, nobody lasts. Sounds cost life (`-18.3t` [-28.7, -8.5] against `no_signals`), and nobody uses them: hearing them or not makes no difference at all. Same answer as in the crisis world.
- **Groups that grow up apart do differ:** in how they act, `+0.0045` bits [+0.0031, +0.0058] beyond two groups in the same land, and in what they look at, `+0.0056` [+0.0043, +0.0069]. Small, but real. It shows that different lands teach different things, not yet that a group hands anything on.
- **Correction: there is no culture shock.** On meeting in a new land, migrants are no more surprised than natives (`+0.001` [-0.011, +0.014]). `main` counted this as passed because it compared migrants only with their own past.

---

### Top Down: The Whole Idea First (IN PROGRESS, 2027-01-01)

Repairing one piece of the mind after the other is what `BIBLE.md` warns of ("polishing one piece for days is a trap"). From here on it goes the other way: a rough model of the whole idea first, in [SKETCH.md](SKETCH.md), then down level by level. **First result:** know-how snowballs over 1,000 years in 50 of 60 worlds, as long as people can copy, put things together and imagine. People are often together, but not *for* anything yet (29% of work in groups, but just as much where nothing takes several people). **Second round:** when they can see what others are doing, 18% of work goes into things that take several people (the mark was 20%), because they need each other and it pays. Groups with ways of their own do not appear. **Next:** find out whether the nature in `world_core` has no end of things to find, which everything rests on, and then design the mind around what `SKETCH.md` found it to need. Phase 5 below was stopped before anything was built, because it was one more such repair.

### Phase 5 — Seeing What Is Good (STOPPED after step 1: too specific)
> Everything down to "Said in advance" was written and committed **before** any change in behaviour. Step 0, joining the two lines, is told above.

**What was found first** (scratch copies of today's mind, development seeds, for measuring only):
- A starving person next to a full plant strikes it only 3-4% of the time, at every age.
- **Four out of five bites are of something useless** (138,000 of 174,000).
- The mind keeps one average per *kind* of thing, and food and non-food land in the same kind. After 34 real meals, eating is still worth only `+0.03`. Walking up to a thing promises the best its kind has to give, whatever this one looks like.

| Given to people, for measuring only | Worlds that last | Births, against nothing |
|---|---|---|
| Nothing | 2 of 20 | |
| A. Knowing what eating this very thing brings | 0 of 20 | `-17` |
| B. Walking up to a thing promises only what this thing can give | 6 of 20 | `+35` |
| **A and B together** | **16 of 20** | `+153` |
| Going for food in plain view when hungry | 20 of 20 | `+278` |
| Resting when nothing is lacking | 27 of 30 | `+467` |
| Remembering where food was | 3 of 30 (4 without) | no clear change |

**What the first tests of step 2 showed** (before building; 20 wilderness worlds and clean test rooms, for measuring only). In a simple room today's mind already picks the better of two things. Two things go wrong in the wilderness:
1. **Habits don't look.** A habit takes any thing of its kind. In the simplest room people pick right 97% of the time without habits and 51% with them. In the wilderness at least half of the useless bites of hungry people come from habit, and such a habit never fades, because a useless bite does not hurt.
2. **People learn how food differs from everything around, not how it differs from other things they bit.** A bite that does nothing is skipped when the mind learns which traits matter, and a good bite is compared with all that is in view. So real food is filed under kinds where only 35% of the bites were food, and the trait that tells food ranks 5th or 6th of 17. Compared with other bites instead, useless ones included, it ranks 2nd, and rich food is valued three times as high (`+0.08` instead of `+0.03`).
   - My first guess, that the *other deeds* drown the right trait, was **wrong**: letting only eating teach changes nothing (rank and value stay the same).
   - The first version of the test room did not show the fault. With surroundings that look different, and food that shows as little of its trait as in the wild, today's mind picks by pure chance (48-53% in 8 settings), with and without habits.
   - Comparing bites alone is no cure: 40 births per world against 57, 1 world lasting against 2. This fits the table above, where A alone did no good either.

**Goal:** people learn for themselves, from how things look, what a deed will do to them, and count on that when they think ahead. Nobody tells them what food is.

**DNA or tinkering?** A general way of learning: it works for any deed and any trait and knows neither. The mind already learns this way what comes *within reach* after a deed (`results.rs`); it is missing for what a deed does to *one's own body*.

**Steps, one commit each:**

| Step | What |
|---|---|
| 1. Look | Count bites and useless bites. No change in behaviour |
| 2. Judging by looks | New `looks.rs`: for each deed, which trait of a thing went with which change in one's own body, as far as that is beyond luck, and counted on only as far as it has been less wrong than the kind alone. It counts both when choosing a deed and when thinking of walking up to a thing. One ability, built as a whole, because half of it does harm. Failing tests first. Arm `no_looks` |
| 3. Final run | Once, on fresh seeds `400-419` |

**Pass marks:**

| # | Gate | Pass when |
|---|---|---|
| 1 | Correct | All tests pass, no warnings, replay identical, Phase 1 results unchanged |
| 2 | Limits | `< 15.0 µs` per person per tick, and at most 5% slower than before on the same machine |
| 3 | People last | `>= 20%` of 200 wilderness worlds last `3,600t` (same bar as before) |
| 4 | Looks matter | Against `no_looks`: clearly fewer useless bites and clearly more births |
| 5 | Nothing lost | Earlier gates hold at unchanged bars (Phase 3.3 gates 4, 5 and 6), and births and lasting worlds are not clearly worse than `no_looks` in the crisis world and the arena over generations |

Gates 1 and 2 are required, the rest are reported as PASS, NULL or FAIL. "Clearly" means a 95% range that excludes zero, or McNemar `p < 0.05` for lasting worlds. Reported, not pass marks: the 25-year run against the Phase 1 mind, rest when nothing is lacking, World 5, the culture test. **No tuning:** built once from its principle.

**Said in advance:** the gain will be smaller than in the table, because there people knew everything from birth, and here they must learn it and may starve first. Gate 2 is tight. More people also means more crowding, and maybe famine later.

**What comes after:** if worlds last, whole feelings (anger, pride, care, minding bad treatment), felt and never as an instruction, and then watching for many generations. If not, the next clue is rest (see the table).

---

## 4. Quick-Start Resume Checklist

When picking this project back up in a new session:
1. Read `BIBLE.md` and `plan.md` first.
2. Run `cargo test --workspace` (expect **118/118 PASS**, zero warnings, First Rule audit & zero-domain-import audit clean).
3. Run `cargo run --release -p sim_runner -- --suite v2 --seeds 20 --json-out before.json`, and after a change compare with `-- --compare before.json after.json`. Use seeds `0-19` for development and keep `--seed-offset` for the final run (`100-119`, `200-219` and `300-319` are used up). `--export-replay path.json` writes a replay; the viewer `v2_replay_viewer.html` is **not in the repository** yet.
4. Pick up at **Top Down** above and in `SKETCH.md`.
5. Phase 1 baseline commands (`--bench-speed`, `--suite layer1`, `--suite layer5`) remain intact as untouched controls.
6. Remember to stay honest: never add social rules or domain hacks to `mind_core/src/v2/`, and always report `PASS`/`NULL`/`FAIL` plainly.

---

# People first: one real mind in simple worlds (from 2027-01-01)

One new mind with one memory (`crates/mind_core/src/one.rs`), born empty, in simple worlds that are all different (`crates/env_v2/src/simple_land.rs`). What was given is listed in `GIVEN.md`.

## Question A: do the simple steps work in any world? (round 1 of 2)

**What building it showed (worlds 0-23):**

| Found | So |
|---|---|
| At first everybody starved, though somebody who is told what nature holds lives in all 24 lands | It was the mind, not the land |
| Nearly everything was new to them all the time, so they ran after new things until they starved | At first things count as more alike, and people are people until one knows better |
| Everything held together with everything, and the land filled up with junk | How often two things hold together is now drawn per world |
| Being exhausted cost nothing, so nobody rested | Who goes on without strength wears out the body |
| They kept showing each other things, only because there were so many people it could be done to | A whim is for a deed first, then for what it is done to |
| They judged a deed by the very next moment, and opening something pays later | A deed is judged by the next four moments and how life looks from there |

How strong curiosity is, how alike things must be and how far one looks ahead was tried on these worlds too. People last in 16 to 22 of 24 worlds with nearly all of it, but not when they look 16 moments ahead (2 to 4 worlds).

**Claims, written down before the run.** Fresh worlds 5000-5059, 3000 moments (about ten generations), run once.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | They get by anywhere | They live clearly longer (beyond 1.96 standard errors) than random minds in at least 48 of 60 worlds | Holds |
| 2 | They find the food that takes two steps | In at least 30 of 60 worlds it is at least a tenth of what they eat in the last third, and more per person than random minds ever get | Holds |
| 3 | It outlives those who found it | The same in the last third, when all who came first are long dead, in at least 30 worlds with people still alive, and clearly more of it is eaten than where nobody sees or tells (the 95% range excludes zero) | Holds |

```bash
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 5000 --moments 3000 --out people_a.csv
```

**Result (run once on `2ab9784`; everything measured is in `crates/sim_runner/results/people_a_5000-5059.csv`): all three hold.**

**In one sentence:** people with one simple mind and nothing ready-made learn to live in any of these worlds, and pass on how.

| # | Result | |
|---|---|---|
| 1 | **HOLDS** | They live clearly longer than random minds in **60 of 60** worlds (245 moments against 86). People are still there after 3000 moments in 52 worlds; with the v2 mind in 17, with random minds in none |
| 2 | **HOLDS** | In **44 of 60** worlds |
| 3 | **HOLDS** | In **42** worlds, against 22 where nobody sees or tells. Clearly more of it is eaten (`+16.3` [+10.9, +22.9] a moment in hundredths), by more people and by each of them |

**What matters most is each other.** People last in 52 worlds; if they cannot copy, in 45; if they cannot tell, in 46; if neither, in 23. Seeing and telling can stand in for each other. Going over memories again helps a little (49 without). Telling people apart does not help yet (55 without).

**What they hardly do:** open big things together (0.04 of 2.14 food), and put things together (2% of what they do). The first is question B, the second belongs to question C.

## Question B: do they organise themselves? (round 1 of 2)

**What building it showed (worlds 0-23):**

| Found | So |
|---|---|
| Working together pays: where people are told how, a land carries 101 people, against 81 if everybody works alone | If it does not come about, it is the mind and not the land |
| With the mind of question A, enough people are at a big thing together hardly more often than by chance (9% of the times against 7%) | Something is missing |
| Five small causes were looked into: how strong whims are, how finely moments are told apart, how much fits in a head, judging a deed by what is usual, food being snatched. None of them was it | Moments are now told apart more finely the more one remembers, which is the only one that stayed |
| The rough model had what was missing: people there pick up habits by seeing them. Without that it had no customs at all | New, and **given by us**: what one sees somebody begin with, or has mostly seen people do in such moments, draws one a little, whatever comes of it (`following`). How strongly differs by world and is inherited |
| With it, 75 people live where 32 did, and five times as many big things are opened | It works |
| **But** they join in just as often where nothing ever comes of it (24%) as at big things (23%) | It is the pull we gave them, not something they learned. So claim 1 now also asks whether they learn when it is worth it |

**Claims, written down before the run.** Fresh worlds 6000-6059, 3000 moments, run once.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | They do together what nobody can do alone, and it is theirs | In at least 30 of 60 worlds both: clearly more often enough people at a big thing in the same moment than if each had come up to five moments earlier or later (beyond two spreads, and at least ten opened in the last third); **and** when somebody begins at something, they join in at least 1.5 times as often at a big thing with food inside as where nothing comes of it | **Fails:** the first part holds, the second does not |
| 2 | It matters who it is | They open big things with people they did so with before, more than if it were just anybody who is around (95% range above zero), and clearly more so than people who cannot tell others apart | **Fails:** the first part holds, the second does not |
| 3 | They have ways of their own | Customs by all checks of the rough model, in at least 15 of 60 worlds | **Fails:** rare |

The mind has changed since question A, so its three measures are looked at again here, as a check and not as new claims.

```bash
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 6000 --only Full,Random,Alone,NoCopying,NoTelling,NoKnowingWho,NoFollowing --out people_b1.csv
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 6000 --only Full,NoFollowing --customs
```

**Result (run once on `6cb567c`; `crates/sim_runner/results/people_b1_6000-6059.csv`): all three fail, as expected.**

**In one sentence:** they work together in nearly every world and live far better for it, but because they are born to go along with others, not because they learned that it is worth it.

| # | Result | |
|---|---|---|
| 1 | **FAILS** | Together beyond chance in **58** of 60 worlds (60% of the times enough people are there, 18% by chance), but in **0** have they learned when it is worth it: they join in 26% of the times at a big thing and 28% where nothing ever comes of it |
| 2 | **FAILS** | With the same people again more than by chance (`+8.5` points [+7.3, +9.8]), but just as much if they cannot tell people apart (`+0.2` [-0.9, +1.3]). So it is who happens to live there |
| 3 | **FAILS** | Customs by all checks in **2** of 60 worlds, while false alarms turn up in 5. That is nothing |

**Question A looked at again with this mind:** longer lives than random minds in 60 of 60 worlds, two-step food in 59, still eaten when all who found it are dead in 58, against 33 where nobody sees, tells or goes along. 78 people live in a land, against 31 without the pull.

**Why they do not learn it (worlds 0-23, afterwards).** When one more person would open a big thing, a hungry one who joins gets less out of it (+0.009) than one who stands by and lets others do it (+0.025): what is inside falls on the ground, and whoever is near has as much of it. Helping pays for all and never for the one who helps. Nobody can learn from their own life what their own life does not show. It is the oldest difficulty of living together, and we did not put it there on purpose.

**Seen on the way, not claimed:** in most of these worlds the pull to go along gets stronger over the generations.

## Question B, round 2 of 2

**Two changes, each for a reason found in round 1:**

| Found | So |
|---|---|
| Who helps gets no more than who stands by | Nature: who has free hands on a thing when it opens has some of it in them. Helping now brings a hungry person +0.083 against +0.028 for standing by. Nobody is told |
| They sensed that, but about 20 times too faintly: one memory of opening something together drowned among dozens of useless tries | Mind: only the five memories most like this moment come to mind, and no longer all of them |

**On worlds 0-23:** they join less where nothing comes of it (14% instead of 23%), and have learned when it is worth it in 4 of 24 worlds instead of none. Without any inborn pull, enough people are at a big thing together beyond chance in 15 of 24 worlds (7 before): that is learned.

**Claims: the same three with the same measures,** on fresh worlds 6100-6159. We expect all three to fail again: the first because it is learned in too few worlds, the second because whoever lives nearby is who one works with, the third because customs are rare. After this run we stop with this question, whatever it shows.

```bash
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 6100 --only Full,Random,Alone,NoKnowingWho,NoFollowing --out people_b2.csv
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 6100 --only Full --customs
```

**Result (run once on `5d50fc4`; `crates/sim_runner/results/people_b2_6100-6159.csv`): one holds by the letter, two fail. Question B is closed.**

**In one sentence:** people do work together and live far better for it, but mostly because they are born to go along with others; only in some worlds do they learn when it is worth it, and they have no customs.

| # | Result | |
|---|---|---|
| 1 | **FAILS** | Together beyond chance in **57** of 60 worlds, but they have learned when it is worth it in only **12** (the mark was 30; random minds reach 3, and in round 1 it was none) |
| 2 | **HOLDS by the letter, but says little** | With the same people again more than by chance (`+14.4` points [+12.9, +15.9]). Of that, only `+1.9` [+0.3, +3.5] is gone if they cannot tell people apart. Nearly all of it is who happens to live there |
| 3 | **FAILS** | Customs by all checks in **2** of 60 worlds, false alarms in 3. That is nothing |

**Without any inborn pull** (`NoFollowing`), people are at big things together beyond chance in 31 of 60 worlds (15 if they make nothing of others at all). In round 1 it was 17, on other worlds.

**Question A looked at again:** longer lives than random minds in 60 of 60, two-step food in 59, still eaten when all who found it are dead in 59, against 42 where nobody makes anything of others. 86 people live in a land, 52 without the pull, 26 alone.

**What is missing, as far as we can say:** what people know moves them too little. They sense that helping pays, but faintly.

**Question C is prepared and not asked yet:** `--snowball` measures it. There are no claims and no run on fresh worlds.

## Question B2: does a mind that acts on what it knows organise itself? (round 1 of 2)

Re-opened honestly after the user pointed out that closing self-organisation with the core diagnosis unfixed goes against `BIBLE.md` (people first, rich nature later). Previous B rounds (`6000-6059`, `6100-6159`) remain recorded above as they were.

**What changed (no social rules, general learning + one world-drawn nature parameter):**

| Defect found | Fix |
|---|---|
| `SEEN` and `TOLD` sat inside `parts`, adding a `+2.0 * likeness` penalty and dropping watched memories out of top-5 recall | Stored `Source` (`Lived`, `Seen`, `Told`) separately from `parts`; partitioned bounded memory per deed (`32` lived + `32` seen/told); recalled top 5 from each pool (`OTHER_WEIGHT = 0.5`), keeping `g.seen` alive |
| Watching others pushed 3–8 memories/tick into the same pool as lived memories and copied the observer's own `homeostasis[2..4]` | Separated pools; `watch()` uses the watched person's `apparent_state` (keeping ambient `homeostasis[1]`) and matches same-verb `last_target` |
| One global error variance `self.off` and `times.sqrt()` kernel weight let repeated failures drown close successes | Per-deed `d.off` and unbiased `like = (-off).exp()` kernel weighting |
| Unconditional `following` overwhelmed small useless costs (`-0.0045`) and could grow up to `8.0` | Saturating `following` scaled down by lived certainty (`1 - 0.75 * lived_known`) for immediate mimicry; gentle `0.004 * follow * g.seen / most_seen` local habit pull |
| `with_target()` set `m.who = 0` for all inanimate targets | Records the identity of another person acting on the same inanimate target when `knowing_who` is on |
| `imagine()` could dilute known memories with unvisited next states | Samples both pools, skips empty `next`, backs up only when `best.known > 0.1` weighted by `0.3 * best.known` |
| Fixed `GO` stamina cost `0.02` mixed places quickly | World-drawn `travel` in `0.04..0.15` (same idea as `macro_sketch` round 3) |

**On dev worlds `0-23` (3000 moments):**
- Speed: **`61 us`** per person-moment (faster than ~`104 us` before).
- Question A non-regression: `Full` lasts **`24/24`** (94 people, `Alone` 10/24 with 13 people), longer than `Random` in `24/24`, 2-step food in `24/24`, outlives founders in `24/24` (`+144.7 [+116.5, +174.0]`).
- Organising: `Full` together beyond chance in **`24/24`**, learned when joining is worth it in **`8/24`** (was `4/24`), join rate **`11.0%` big vs `7.7%` useless (`1.43x`)**. `NoFollowing` together beyond chance in **`17/24`** (`2,309` opened vs `264` in `Alone`), join rate **`6.5%` big vs `4.6%` useless (`1.41x`)**.
- Repeat partners: `+18.2 [+15.6, +20.7]` beyond chance; `+1.0 [-1.3, +3.3]` over `NoKnowingWho`.
- Customs (`--only Full --customs`, `0-23`): `20/24` lasting, **`3/24`** theirs by all checks (`2` false alarms, `1` by shuffling).
- Snowball check (`0-5`, unchanged physics kept for Phase 2): `Full` population `104` vs `23` `Alone`, still `+3.5% [+0.1, +7.4]` when made things vanish.

**Claims, written down before the run.** Fresh worlds `6200-6259`, 3000 moments, run once.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | They do together what nobody can do alone, and learn when it is worth it | In at least 30 of 60 worlds both: together beyond chance (`>= 10` opened) **and** join at least 1.5x as often when someone begins a big thing as a useless thing (`NoFollowing` reported alongside `Full`) | **Borderline / Fails** (dev rate was 8/24 ≈ 20/60) |
| 2 | It matters who it is | Open big things with previous partners beyond chance (95% CI > 0) **and** clearly more than `NoKnowingWho` (95% CI > 0) | **Fails** (dev diff was `+1.0 [-1.3, +3.3]`) |
| 3 | They have customs of their own | Customs passing all checks (`--customs`) in at least 10 of 60 worlds and clearly more worlds than false alarms | **Fails** (dev rate was 3/24 ≈ 7-8/60) |

```bash
cargo run --release -p sim_runner -- --suite people --worlds 60 --first 6200 --moments 3000 --only Full,Random,Alone,NoKnowingWho,NoFollowing --out crates/sim_runner/results/people_b3_6200-6259.csv
cargo run --release -p sim_runner -- --suite people --worlds 30 --first 6200 --moments 3000 --only Full --customs
cargo run --release -p sim_runner -- --suite people --worlds 30 --first 6230 --moments 3000 --only Full --customs
```

*(Run in two 30-world batches for the main suite and three 20-world batches for `--customs` to stay below the 10-minute command timeout; merged CSV at `crates/sim_runner/results/people_b3_6200-6259.csv`.)*

**Result (run once on `71db562`; `crates/sim_runner/results/people_b3_6200-6259.csv`): all three claims fail for `Full`, with two clear scientific discoveries.**

**In one sentence:** fixing memory isolation and recall jumped survival to `60/60` and made `NoFollowing` learn *when* to join in twice as many worlds as `Full` (`18/59` vs `9/60`), while putting partner identity onto inanimate targets hurt generalization.

| # | Result | |
|---|---|---|
| 1 | **FAILS** | `Full`: together beyond chance in **53** of 60 worlds (`8,627` opened vs `210` in `Alone`), learned when joining is worth it in **9** of 60 (`10.9%` big vs `8.6%` useless). **`NoFollowing`:** `58/60` survive (`64.2` people vs `10.2` in `Alone`), together beyond chance in **44** of 60 (`4,966` opened), learned when joining is worth it in **18** of 59 (`6.7%` big vs `5.0%` useless) — **double `Full`** |
| 2 | **FAILS** | `Full`: repeat partners beyond chance `+15.5 [+13.7, +17.2]` (`n=53`), **below** `NoKnowingWho` (`-4.3 [-6.9, -1.8]`, `n=49`). Putting `who = o.identity` onto inanimate targets split memories of the same big thing across different bystanders, hurting both learning (`9/60` vs `12/60`) and repeat partners |
| 3 | **FAILS** | Customs (`--only Full --customs`): `60` seen, `51` lasting, **3** theirs by all checks (`6215`, `6221`, `6253`), against **5** false alarms and **3** by shuffling — indistinguishable from chance |

**Question A looked at again:** all three hold in **60 of 60** worlds (`Full` lasts `60/60` with `80.2` people vs `Alone` `27/60` with `10.2`; longer than `Random` `60/60`; 2-step food `60/60`; outlives founders `60/60` vs `Alone` `25/60`, `+111.4 [+96.6, +127.0]`).

**What Round 1 clearly showed for Round 2:**
1. **`who = o.identity` on inanimate targets hurts:** removing it immediately recovers learning (`9/60` → `12/60`) and partner consistency (`+4.3` pts).
2. **Inborn `following` now hurts *learned* cooperation:** `NoFollowing` learned when joining pays in twice as many worlds (`18/59` vs `9/60`) while still opening `4,966` big things (`44/60` worlds beyond chance).
3. **`SHOW` still consumes ~30% of all actions** and `PUT_TOGETHER` only ~2%, crowding out learning and snowballing.

## Question B2, round 2 of 2

Based directly on what Round 1 exposed (`who` on inanimate targets hurt generalization; unconditional `following` hurt learned joining; accidental physics traps hid cooperation and crafting payoff) and the user's request to test an **ideal simple environment** first (still blank-slate, shuffled verb IDs, feature indices, looks, and combination tables per seed; zero social rules).

**What changed:**

| Finding from Round 1 / earlier | Fix |
|---|---|
| `who = o.identity` on inanimate targets fragmented memories across bystanders | Reverted inanimate `who` back to `0` (`who` kept for people and places; `HARMED_ME`/`HELPED_ME` still checked for agents acting on the target) |
| `following` still canceled small useless costs | Immediate mimicry fades all the way to `0.0` (`0.015 * follow * (1.0 - lived_known)`); stronger gentle local habit tie-breaker (`0.008 * follow * g.seen / most_seen`) |
| `SHOW` drew endless curiosity on unseen people | Variance-gated curiosity (`(d.off / (d.off + 0.0005)).sqrt()` once `d.lived.len() >= 4`) and smaller per-option tie-break noise (`0.15` vs `0.5`) |
| Single-pass turn hid what others were beginning | Read-only `UniversalMind::intend()` + two-beat `LookingAgain` in `Living::moment()` |
| Accidental physics traps hid crafting/tool payoffs | Denser food yields larger mouthfuls; tool-holders take an immediate bite when opening food; durable `firm` crafted items stay visible (up to 6 of 18 seen) |
| Hard random worlds drowned out whether `OneMind` itself can organise | Added `--ideal` mode (`hands` 2–4, `bigger` 1.8–2.8, `fits` 0.45–0.70, `drag` 0.0–0.05, `surprise` 0.30–0.50, `firm` 0.25–0.45, `telling` 0.75–0.95, `travel` 0.10–0.22, `feeds_people = [8, 14, 60, 4, 0, 0]`, `firm_with` boost `0.65` with zero `drag`), still randomly shuffled per world |

**On dev worlds (`0-23` ideal, `0-11` ideal customs, `0-5` ideal snowball, `0-11` varied; 3000 moments):**
- Ideal `0-23` (`112 us`/moment): `Full` **`24/24`** survive (`86` people, `1.36` big food = `53%` of all food, deepest `28.7` vs `10.4` `Alone`), together beyond chance **`20/24`** (`7,784` opened vs `406`), learned joining **`18/24`** (`13.6%` big vs `6.6%` useless = `2.06x`), both **`17/24`**, repeat partners `+15.8 [+14.0, +17.6]` beyond chance and **`+1.1 [+0.1, +2.1]` above `NoKnowingWho`**. `NoFollowing`: `19/24` survive, `18/24` beyond chance (`5,933` opened), learned joining **`17/24`** (`11.3%` vs `4.5%` = `2.51x`). Question A: `24/24` on all 3.
- Ideal customs `0-11` (solo, `406 s`): `12` seen, `7` lasting, **`1`** theirs by all checks (world `7`: `SHOW a person`, `41%` vs `30%`), `1` false alarm, `0` by shuffling.
- Ideal snowball `0-5`: `Full` deepest `11.7 -> 17.3` (`5/6` deeper, `64%` inheritance), `NoLastingThings` flat at `2.7 -> 2.5` (`0/6`, `1%` inheritance), vanish pop `+12.1% [-1.6, +30.1]`.
- Standard varied `0-11`: `Full` `12/12` survive (`96` people), `12/12` beyond chance, **`6/12`** learned joining (`13.4%` vs `7.7%` = `1.74x`); `NoFollowing` `12/12` survive, `9/12` beyond chance, **`6/12`** learned joining (`9.2%` vs `4.4%` = `2.09x`).

**Claims, written down before the run.** Fresh **ideal** worlds `6300-6359`, 3000 moments, run once. A matched generalization check on standard **varied** worlds `6300-6359` (`Full,Alone,NoFollowing`) is reported alongside.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | They do together what nobody can do alone, and learn when it is worth it | In at least 30 of 60 worlds both: together beyond chance (`>= 10` opened) **and** join at least 1.5x as often when someone begins a big thing as a useless thing (`NoFollowing` reported alongside `Full`) | **Holds** (dev `17/24` both, `NoFollowing` `17/24`) |
| 2 | It matters who it is | Open big things with previous partners beyond chance (95% CI > 0) **and** clearly more than `NoKnowingWho` (95% CI > 0) | **Borderline** (dev `+1.1 [+0.1, +2.1]`) |
| 3 | They have customs of their own | Customs passing all checks (`--customs`) in at least 10 of 60 worlds and clearly more worlds than false alarms | **Fails** (dev `1/12` vs `1` false alarm) |

```bash
target/release/sim_runner --suite people --ideal --worlds 30 --first 6300 --moments 3000 --only Full,Random,Alone,NoKnowingWho,NoFollowing --out crates/sim_runner/results/people_b4_ideal_6300-6329.csv
target/release/sim_runner --suite people --ideal --worlds 30 --first 6330 --moments 3000 --only Full,Random,Alone,NoKnowingWho,NoFollowing --out crates/sim_runner/results/people_b4_ideal_6330-6359.csv
target/release/sim_runner --suite people --ideal --worlds 12 --first {6300,6312,6324,6336,6348} --moments 3000 --only Full --customs
target/release/sim_runner --suite people --worlds 30 --first {6300,6330} --moments 3000 --only Full,Alone,NoFollowing --out crates/sim_runner/results/people_b4_varied_*.csv
```

*(Run sequentially in 20-world batches for the ideal suite, 12/10/8/6-world batches for `--ideal --customs`, and two 30-world batches for the varied check to stay below the 10-minute timeout; merged CSVs at `crates/sim_runner/results/people_b4_ideal_6300-6359.csv` and `crates/sim_runner/results/people_b4_varied_6300-6359.csv`.)*

**Result (run once on `eb6ed3a`): Claim 1 HOLDS for the first time with real blank-slate minds (even without any inborn pull to follow); Claims 2 and 3 fail. Question B2 is closed after two rounds.**

**In one sentence:** with two-beat looking again, reverted inanimate `who`, and cleaner world physics, real blank-slate minds genuinely learn when cooperation pays (`35/60` both in ideal worlds, **`32/60` even with `NoFollowing`**, and `28/60` in standard varied worlds), while repeat-partner preference from knowing individuals and local customs remain absent.

| # | Result (`--ideal`, `6300-6359`) | |
|---|---|---|
| 1 | **HOLDS** | `Full`: `57/60` survive (`86.0` people, `56.9%` of food from big things, `25.3` depth), together beyond chance in **54** of 60 (`19,374` opened vs `1,231` in `Alone`), learned when joining pays in **37** of 60 (`13.4%` big vs `6.9%` useless = `1.94x`), **both in 35 of 60**. **`NoFollowing` (zero inborn pull):** `50/60` survive (`57.1` people), `39/60` beyond chance (`11,310` opened), learned joining in **34** of 60 (`10.9%` vs `4.8%` = `2.27x`), **both in 32 of 60**. `NoKnowingWho`: `56/60` survive (`89.3` people, `28.2` depth), `41/60` both |
| 2 | **FAILS** | `Full`: repeat partners beyond chance `+14.6 [+12.9, +16.2]` (`n=54`), **vs `NoKnowingWho`: `-1.1 [-2.7, +0.3]`** (`n=50`) |
| 3 | **FAILS** | Customs (`--ideal --only Full --customs`): `56` seen, `42` lasting, **4** theirs by all checks (`6301`, `6309`, `6344`, `6359`), against **5** false alarms and **0** by shuffling |

**Question A looked at again (`--ideal`, `6300-6359`):** longer than `Random` in **60/60**, 2-step food in **58/60**, outlives founders in **57/60** (vs `Alone` `18/60`, **`+170.3 [+141.9, +199.4]`**).

**Matched generalization check on standard varied worlds (`6300-6359`, `Full,Alone,NoFollowing`):**
- `Full`: **`58/60`** survive (`97.1` people vs `24.7` in `Alone`), `33.0%` of food from big things (vs `9.1%`), **`57/60`** beyond chance (`12,771` opened vs `2,434`), **`28/60`** learned joining (`11.8%` big vs `7.3%` useless = `1.62x`), **`28/60` both** (up from `0/60` in B1, `12/60` in B2, `9/60` in B2-r1).
- `NoFollowing`: `55/60` survive (`76.4` people), **`50/60`** beyond chance (`9,409` opened), **`26/60`** learned joining (`7.8%` vs `4.6%` = `1.70x`), **`24/60` both**.
- Repeat partners beyond chance: `+16.3 [+14.9, +17.9]` (`n=57`). Question A outlives: `57/60` (vs `Alone` `36/60`, `+124.7 [+107.5, +143.1]`).

**Next:** Question C (**does it snowball?**) on untouched fresh seeds **`7000-7059`**.

## Question C: does it snowball? (round 1 of 2)

**What changed since B2 Round 2 (`crates/env_v2/src/simple_land.rs` + `GIVEN.md`):**

| Issue | Fix |
|---|---|
| Random crafted clutter could evict natural food/big things when a place reached 90 items | `is_made_kind()` + `lay_down()`: cap made kinds at `6` per place (natural at `12`); evict oldest made item before any natural item |
| Made clutter could push natural food/big things out of sight | `things_seen()`: 3 zero-leak recency passes — natural kinds first, up to `6` durable `firm` made kinds next, then remaining recency up to `SEES_THINGS = 18` |
| Ideal crafting could not easily lift carrying capacity (raw materials stayed negative food; stations lost `help`; little headroom below `MOST_PEOPLE = 120`) | `--ideal` `feeds_people = [6, 10, 44, 4, 0, 0]`; ideal `firm_with` with `y.help > 0.0` computes `x.food.max(0.0) + 0.85 * y.help`, `help` floor `0.7 * x.help.max(y.help)`, `drag = 0.0` |

**On dev worlds (`0-5` ideal snowball, `0-11` ideal organising, ideal world `0`):**
- Ideal snowball (`0-5`, `189 s`): `Full` `64` people, deepest `12.8 -> 14.5` (`3/6` deeper), `30%` inheritance (`2/6 > 50%`), vanish `+4.7% [-4.0, +17.2]` pop, `+0.6% [-0.4, +1.8]` well. `NoLastingThings`: `66` people (gap vs `Full` shrank from `-28` to `-2`), deepest `2.3 -> 2.5` (`1/6`), `1%` inheritance, vanish `-1.4% [-4.3, +0.0]`. `NoImagining`: `65` people, `16.7 -> 22.8` (`4/6`), `47%` inheritance, vanish `-1.5% [-7.7, +5.6]` pop, **`-0.9% [-1.7, -0.2]`** well. `Alone`: `2` people, `5.5 -> 2.5` (`0/6`).
- Ideal organising non-regression (`0-11`, `134 s`, `110 us`/moment): `Full` `9/12` survive (`56` people vs `1` `Alone`), crafted food `more` `0.21`, big food `1.26` (`52%`), deepest `25.7`, `8/12` beyond chance, `8/12` learned joining (`17.3%` vs `7.4%` = `2.34x`), `7/12` both; `NoFollowing` `9/12` survive, `10/12` learned joining (`12.4%` vs `5.2%` = `2.38x`).
- Ideal world `0`: depth `8 -> 13 -> 17 -> 23`, `74-83%` big food, `5-9%` made, `40-67` of `64-113` crafts reused items left by the dead.

**Claims, written down before the run.** Fresh **ideal** worlds `7000-7059`, 3000 moments, run once.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | What they make still goes deeper at the end | `Full`'s `deep_end - deep_middle` has 95% CI > 0, `deep_end > deep_middle` in `>= 30/60` worlds, **and** `Full`'s `deep_end` is clearly deeper than `NoLastingThings` (95% CI > 0) | **Borderline / Holds** (dev `12.8 -> 14.5`, `3/6`, vs `2.3 -> 2.5`) |
| 2 | Most use things they never saw being made | `inherit > 0.5` in `>= 30/60` worlds, **and** mean `inherit` clearly above `NoLastingThings` (95% CI > 0) | **Borderline / Fails** (dev `2/6 > 50%`, `30%` avg, vs `1%`) |
| 3 | They fall back if all made things vanish | `fall_people` **or** `fall_well` has 95% CI strictly below zero | **Fails / NULL** (dev `+4.7% [-4.0, +17.2]` pop, `+0.6% [-0.4, +1.8]` well) |

```bash
target/release/sim_runner --suite people --ideal --worlds 10 --first {7000,7010,7020,7030,7040,7050} --moments 3000 --only Full,Alone,NoImagining,NoLastingThings,Random --snowball --out crates/sim_runner/results/people_c1_ideal_*.csv
```

*(Run sequentially in six 10-world batches on `23842de` to stay below the 10-minute timeout; merged CSV at `crates/sim_runner/results/people_c1_ideal_7000-7059.csv`.)*

**Result (run once on `23842de`): Claims 1 and 2 HOLD; Claim 3 fails narrowly (NULL). Question C round 1 of 2 is complete.**

**In one sentence:** on 60 fresh ideal worlds, blank-slate minds genuinely build deeper chains over time (`15.3 -> 20.1`, `39/60` deeper) and inherit made things they never saw crafted (`35/60` > 50%, mean `49.5%`), far above `NoLastingThings` and `Alone`, while vanishing all made things causes only a borderline dip (`-2.09% [-5.30, +1.16]` people, `-0.73% [-1.47, +0.01]` comfort).

| # | Result (`--ideal --snowball`, `7000-7059`) | |
|---|---|---|
| 1 | **HOLDS** | `Full`: `deep_middle = 15.3 -> deep_end = 20.1`, **`39/60`** deeper (`>= 30/60`), `diff = +4.78 [+2.68, +6.82]`; **`Full vs NoLastingThings` `deep_end = +17.95 [+13.82, +22.18]`** |
| 2 | **HOLDS** | `Full`: **`35/60`** worlds (`>= 30/60`) with `inherit > 0.5`, mean **`49.5%`** (vs `NoLastingThings` `0/60`, `1.4%`); **`Full vs NoLastingThings` `inherit = +48.0pts [+40.2, +54.9]`** |
| 3 | **FAILS (narrowly / NULL)** | `Full` when all made things vanish (`n=54`): `fall_people = -2.09% [-5.30, +1.16]`, `fall_well = -0.73% [-1.47, +0.01]` — both 95% CIs just cross zero |

| Arm | Survive | People | Deep (mid → end) | Deeper | Inherit > 50% (mean) | Vanish people (n) | Vanish comfort |
|---|---|---|---|---|---|---|---|
| `Full` | `48/60` | `59.5` | `15.3 → 20.1` | `39/60` (`+4.78 [+2.68, +6.82]`) | `35/60` (`49.5%`) | `-2.09% [-5.30, +1.16]` (`54`) | `-0.73% [-1.47, +0.01]` |
| `Random` | `0/60` | `0.0` | `0.0 → 0.0` | `0/60` (`+0.00`) | `0/60` (`0.0%`) | n/a (`0`) | n/a |
| `Alone` | `11/60` | `4.3` | `3.9 → 3.3` | `7/60` (`-0.62 [-1.73, +0.43]`) | `10/60` (`16.3%`) | `+9.97% [+2.54, +17.91]` (`21`) | `+0.76% [-0.83, +2.73]` |
| `NoImagining` | `47/60` | `54.6` | `13.7 → 19.2` | `37/60` (`+5.53 [+3.33, +7.83]`) | `38/60` (`52.0%`) | `+2.54% [-0.94, +6.56]` (`51`) | `-0.20% [-0.93, +0.57]` |
| `NoLastingThings` | `57/60` | `67.7` | `2.3 → 2.1` | `4/60` (`-0.15 [-0.32, +0.00]`) | `0/60` (`1.4%`) | `+0.96% [-0.52, +2.75]` (`58`) | `+0.22% [-0.02, +0.49]` |

**Paired comparisons (`Full - other`, 4000 bootstrap resamples, `seed=1`):**
- `Full vs NoLastingThings`: `deep_end = +17.95 [+13.82, +22.18]`, `inherit = +48.0pts [+40.2, +54.9]`, **`people = -8.2 [-17.2, +0.3]`**
- `Full vs Alone`: `deep_end = +16.78 [+12.90, +20.77]`, `inherit = +33.2pts [+22.6, +43.4]`, `people = +55.2 [+43.0, +66.8]`
- `Full vs NoImagining`: `deep_end = +0.85 [-2.63, +4.27]`, `inherit = -2.5pts [-11.6, +6.3]`, `people = +4.9 [-4.0, +13.9]`

**Honest takeaways for Round 2:**
1. **Cumulative depth and inheritance are real:** `Full` far outstrips `NoLastingThings` and `Alone` on both depth and inheriting unseen craft products.
2. **Lasting made things still slightly cost survival/population:** `NoLastingThings` survives in more worlds (`57/60` vs `48/60`) and averages slightly more people (`67.7` vs `59.5`, CI `[-17.2, +0.3]`). Removing made things in `Alone` actually *raises* population (`+9.97% [+2.54, +17.91]`). Meanwhile `Full`'s vanish CI flipped strongly negative compared to before the clutter fix (`+12.1%` → `-2.09%`), showing the clutter fix helped substantially.
3. **`NoImagining` matches `Full`:** unlike in the rough model, removing imagining (`19.2` depth, `52.0%` inherit, `47/60` survive) makes no clear difference here (`deep_end = +0.85 [-2.63, +4.27]`).

## Question C: does it snowball? (round 2 of 2)

**What changed since Round 1 (`crates/mind_core/src/one.rs`, `crates/mind_core/tests/one_mind.rs`, `crates/env_v2/src/simple_land.rs`, `GIVEN.md`):**

| Finding from Round 1 | Fix |
|---|---|
| `SHOW` hijacked ~35% of deeds via 4 random `ITS_DEED` bits initialized at `matters = 2.0` and `0.008` passive popularity tie-breaker | Initialized `ITS_DEED..ITS_DEED+4` weights to `0.3` like `WHO`; softened passive popularity tie-breaker from `0.008` to `0.003` |
| Multi-target neutral deeds crowded out actual follow-up deeds in `m.next`, preventing `imagine()` from backing up newly learned craft payoffs | Bumped `NEXT` from `3` to `4` and stored up to `4` **distinct deeds** in `m.next` (added unit test `multi_target_neutral_deed_does_not_crowd_out_followup_imagination`). *(Tried `imagine()` sweeps `3 -> 6`, reverted back to `3` because `6` accelerated drift of lived `worth` toward neutral watched memories in `watched_experience_transfers_and_is_not_evicted_by_watching`.)* |
| `--ideal` stations could expire in 200 ticks, raw materials `k >= 4` were scarce (`0.25`/tick) with mean-zero `help`, and untouched nature left little headroom for crafted food | In `--ideal`: `things_last = 1500..3000`, raw materials `k >= 4` have `help = 0.25..0.65` and `1.2`/tick supply (still negative raw food), `feeds_people = [5, 8, 32, 3, 0, 0]`, `firm_with` yields `x.food.max(0.1) + 0.9 * y.help` and `help` floor `0.8 * x.help.max(y.help)`. Fixed `GIVEN.md` `SEES_THINGS` doc (`18 -> 14`) |

**On dev worlds (`0-11`, 3000 moments):**
- Ideal snowball (`0-11`, `297 s`): `Full` **`64`** people (vs `NoLastingThings` **`43`**), `21.5 -> 28.1` (`9/12` deeper), `10/12` inherit > 50% (mean **`67%`**), vanish **`-11.0% [-17.4, -3.8]`** people and **`-3.0% [-4.9, -1.0]`** comfort. `NoImagining`: `60` people, `21.8 -> 25.2` (`9/12`), `9/12` inherit (`60%`), vanish `-3.1% [-10.7, +6.5]` / `-1.4% [-3.1, +0.3]`. `NoLastingThings`: `43` people, `2.8 -> 2.5` (`3/12`), `0/12` inherit (`2%`), vanish `-2.0% [-8.0, +2.3]` / `+0.0% [-0.8, +0.8]`. `Alone`: `4` people, `8.6 -> 3.8` (`1/12`), `3/12` inherit (`22%`). `Random`: `0`.
- Ideal organising non-regression (`0-11`, `145 s`): `SHOW` dropped **`35% -> 29%`** (`NoFollowing` `26%`, `Alone` `20%`); `PUT_TOGETHER` `2% -> 3%`; crafted food (`more`) **`0.21 -> 0.45`** (vs `NoLastingThings` `0.06`). `Full` `10/12` survive (`64` people), `8/12` beyond chance, `9/12` learned joining, **`8/12` both** (up from `7/12`); `NoFollowing` `8/12` learned joining; repeat partners `+17.3 [+14.7, +20.8]`.
- Varied organising non-regression (`0-11`, `219 s`): `Full` `12/12` survive (`101` people), `12/12` beyond chance, **`7/12` both** (up from `6/12`), `SHOW` `28%`; `NoFollowing` `12/12` survive, `12/12` beyond chance, `7/12` learned joining (up from `6/12`).

**Claims, written down before the run.** Fresh **ideal** worlds `7100-7159`, 3000 moments, run once. A matched 60-world **varied** snowball check (`7100-7159`, `Full,Alone,NoLastingThings`) is reported alongside.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | What they make still goes deeper at the end | `Full`'s `deep_end - deep_middle` has 95% CI > 0, `deep_end > deep_middle` in `>= 30/60` worlds, **and** `Full`'s `deep_end` is clearly deeper than `NoLastingThings` (95% CI > 0) | **Holds** (dev `21.5 -> 28.1`, `9/12` deeper, vs `2.8 -> 2.5`) |
| 2 | Most use things they never saw being made | `inherit > 0.5` in `>= 30/60` worlds, **and** mean `inherit` clearly above `NoLastingThings` (95% CI > 0) | **Holds** (dev `10/12 > 50%`, `67%` avg, vs `2%`) |
| 3 | They fall back if all made things vanish | `fall_people` **or** `fall_well` has 95% CI strictly below zero | **Holds** (dev `-11.0% [-17.4, -3.8]` pop, `-3.0% [-4.9, -1.0]` well) |

```bash
target/release/sim_runner --suite people --ideal --worlds 10 --first {7100,7110,7120,7130,7140,7150} --moments 3000 --only Full,Alone,NoImagining,NoLastingThings,Random --snowball --out crates/sim_runner/results/people_c2_ideal_*.csv
target/release/sim_runner --suite people --worlds 20 --first {7100,7120,7140} --moments 3000 --only Full,Alone,NoLastingThings --snowball --out crates/sim_runner/results/people_c2_varied_*.csv
```

*(Run sequentially on `e3037a8`: six 10-world ideal batches merged into `crates/sim_runner/results/people_c2_ideal_7100-7159.csv` [301 lines], and six 10-world varied batches — split from 20-world after `7100-7119` hit the 600 s limit — merged into `crates/sim_runner/results/people_c2_varied_7100-7159.csv` [181 lines].)*

**Result (run once on `e3037a8`): ALL 3 pre-committed claims HOLD on the 60 fresh ideal worlds (`7100-7159`). In the matched standard varied worlds (`7100-7159`), Claim 1 holds while Claims 2 and 3 fail. Question C is closed after two rounds (`BIBLE.md` Rule of Two).**

**In one sentence:** on 60 untouched ideal worlds, blank-slate minds build steadily deeper chains (`20.7 -> 27.9`, `41/60` deeper), inherit unseen made things (`47/60` > 50%, mean `63.7%`), outgrow `NoLastingThings` (`58.6` vs `47.6` people, `+10.9 [+2.3, +19.8]`), and **fall back when made things vanish** (`-6.44% [-11.15, -1.35]` people, `-1.85% [-2.99, -0.62]` comfort); in standard varied worlds where crafting drags down food and raw materials are scarce, chains still deepen (`10.2 -> 13.2`, `40/60`) but made things still slightly cost population (`+2.85% [+1.47, +4.40]` when removed).

| # | Result (`--ideal --snowball`, `7100-7159`) | |
|---|---|---|
| 1 | **HOLDS** | `Full`: `deep_middle = 20.7 -> deep_end = 27.9`, **`41/60`** deeper (`>= 30/60`), `diff = +7.13 [+4.40, +9.98]`; **`Full vs NoLastingThings` `deep_end = +25.93 [+19.90, +32.35]`** |
| 2 | **HOLDS** | `Full`: **`47/60`** worlds (`>= 30/60`) with `inherit > 0.5`, mean **`63.7%`** (vs `NoLastingThings` `0/60`, `1.3%`); **`Full vs NoLastingThings` `inherit = +62.4pts [+53.4, +70.6]`** |
| 3 | **HOLDS** | `Full` when all made things vanish (`n=50`): **`fall_people = -6.44% [-11.15, -1.35]`**, **`fall_well = -1.85% [-2.99, -0.62]`** — both 95% CIs strictly below zero |

| Arm (`--ideal`, `7100-7159`) | Survive | People | Deep (mid → end) | Deeper | Inherit > 50% (mean) | Vanish people (n) | Vanish comfort |
|---|---|---|---|---|---|---|---|
| `Full` | `48/60` | `58.6` | `20.7 → 27.9` | `41/60` (`+7.13 [+4.40, +9.98]`) | `47/60` (`63.7%`) | `-6.44% [-11.15, -1.35]` (`50`) | `-1.85% [-2.99, -0.62]` |
| `Random` | `0/60` | `0.0` | `0.0 → 0.0` | `0/60` (`+0.00`) | `0/60` (`0.0%`) | n/a (`0`) | n/a |
| `Alone` | `13/60` | `5.7` | `4.5 → 4.2` | `11/60` (`-0.35 [-2.15, +1.83]`) | `15/60` (`22.4%`) | `+7.87% [+0.57, +16.14]` (`22`) | `+1.53% [+0.34, +2.97]` |
| `NoImagining` | `40/60` | `48.5` | `17.8 → 24.4` | `37/60` (`+6.60 [+3.93, +9.58]`) | `40/60` (`53.4%`) | `-9.35% [-14.49, -4.22]` (`46`) | `-2.19% [-3.26, -1.13]` |
| `NoLastingThings` | `50/60` | `47.6` | `1.9 → 1.9` | `6/60` (`+0.02 [-0.12, +0.15]`) | `0/60` (`1.3%`) | `+0.69% [-0.78, +2.25]` (`53`) | `+0.05% [-0.13, +0.24]` |

**Paired comparisons (`--ideal`, `Full - other`, 4000 bootstrap resamples, `seed=1`):**
- `Full vs NoLastingThings`: `deep_end = +25.93 [+19.90, +32.35]`, `inherit = +62.4pts [+53.4, +70.6]`, **`people = +10.9 [+2.3, +19.8]`**
- `Full vs Alone`: `deep_end = +23.70 [+17.75, +29.97]`, `inherit = +41.3pts [+28.7, +53.6]`, `people = +52.9 [+41.3, +65.3]`
- `Full vs NoImagining`: `deep_end = +3.47 [-1.75, +8.57]`, `inherit = +10.3pts [-0.0, +21.1]`, **`people = +10.0 [+1.4, +19.4]`**

**Matched generalization check on standard varied worlds (`7100-7159`, `Full,Alone,NoLastingThings`):**

| Arm (`varied`, `7100-7159`) | Survive | People | Deep (mid → end) | Deeper | Inherit > 50% (mean) | Vanish people (n) | Vanish comfort |
|---|---|---|---|---|---|---|---|
| `Full` | `60/60` | `97.7` | `10.2 → 13.2` | `40/60` (`+2.95 [+1.97, +4.00]`) | `22/60` (`39.8%`) | `+2.85% [+1.47, +4.40]` (`60`) | `+0.33% [-0.02, +0.70]` |
| `Alone` | `50/60` | `36.3` | `7.0 → 8.0` | `26/60` (`+1.07 [+0.27, +1.85]`) | `30/60` (`46.7%`) | `+8.45% [+5.34, +11.65]` (`55`) | `+1.44% [+0.97, +1.91]` |
| `NoLastingThings` | `60/60` | `107.6` | `2.1 → 2.1` | `4/60` (`-0.02 [-0.15, +0.12]`) | `0/60` (`0.7%`) | `+0.38% [-0.14, +1.09]` (`60`) | `-0.03% [-0.15, +0.11]` |

**Paired comparisons (`varied`, `Full - other`, 4000 bootstrap resamples, `seed=1`):**
- `Full vs NoLastingThings`: `deep_end = +11.08 [+8.58, +13.75]`, `inherit = +39.1pts [+33.0, +45.1]`, `people = -9.9 [-14.7, -5.6]`
- `Full vs Alone`: `deep_end = +5.13 [+2.40, +8.13]`, `inherit = -6.9pts [-15.1, +2.1]`, `people = +61.5 [+51.8, +71.0]`

**Honest takeaways at the close of Question C:**
1. **Cumulative snowballing now works end-to-end with one blank-slate mind** when physics supports durable crafting: all 3 pre-committed claims hold on untouched ideal worlds (`7100-7159`), and `Full` genuinely depends on its inherited artefacts.
2. **Imagining helps survival and population, though it is not strictly required for snowballing:** `Full` beats `NoImagining` on population (`+10.0 [+1.4, +19.4]`) and survival (`48/60` vs `40/60`), with suggestive depth (`+3.47`) and inheritance (`+10.3 pts`) gains, while `NoImagining` alone still deepens (`17.8 -> 24.4`) and falls back when made things vanish (`-9.35% / -2.19%`).
3. **Environment physics still sets the boundary:** in `varied` worlds (where raw materials `k >= 4` are scarce, `things_last` can be 200 ticks, and combining incurs `drag`), chains deepen (`10.2 -> 13.2`, `40/60`) without hurting survival (`60/60`), yet vanishing made things still slightly *raises* population (`+2.85% [+1.47, +4.40]`). And in `--ideal`, `NoLastingThings` still edges `Full` on survival count (`50/60` vs `48/60`) even though `Full` supports more people (`58.6` vs `47.6`).
4. **Still open from B2:** `NoKnowingWho` equals `Full` on repeat partners, local customs remain at chance (`4/56` vs `5` false alarms), and `SHOW` is down to ~28–29% of deeds.

