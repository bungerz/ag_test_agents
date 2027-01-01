# plan.md — Living Master Roadmap & Honest Ledger

> See [BIBLE.md](BIBLE.md) for the non-negotiable First Rule, Mill Principle, architecture boundaries, and scientific honesty contract.
> **Current HEAD:** `ba6ac53` on `origin/main` (`https://github.com/bungerz/ag_test_agents.git`).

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

---

## 2. Honest Diagnosis: What Layer 5 Proved

Layer 5 produced **the first measurable social-memory effect** (`pair_repeat` `+4.71%`, `full` `10/30` vs `no_face_memory` `8/30`, births `17W/12L`, `30,231` transfers with `38.0%` eaten within 5 ticks and `5,847` reciprocal pairs) **and** a sharp diagnosis of what is still missing:
1. **Giving & signaling are still unselective overhead:** `full` (`11.8` end) trailed `no_give` (`15.8`) and `no_signals` (`17.7`). Agents hand off food even when hungry (`6,612` food gives, `4,348` to distressed) and emit `~118k` random signals per 30 runs (`I = 0.00001 bits`).
2. **No asymmetric ecological pressure for distinct vocal calls:** Even with 6-tick auditory echoes, priority context keys, and 14-tick delayed credit, `A` and `B` stay dead-even (`48.0%/30.1%/1.0%/20.8%` vs `48.3%/30.1%/1.1%/20.6%`). Without a real ambient threat (e.g., roaming hazards/predators vs stationary windfalls) or partner-contingent survival payoff (`I` deaths were only `10/6,265`!), both tokens stay symmetric babbling.
3. **No predictive model of *specific* others yet:** Face memory tracks only a single scalar valence — so agents can't anticipate whether a specific nearby face is about to give food or strike them.

---

## 3. Forward Roadmap (Step by Step Toward the Dream)

> Every future layer obeys [BIBLE.md](BIBLE.md): zero social rules, pre-committed gates, matched-seed ablations, honest reporting.

### Layer 6 — Modeling Other Minds, Expectations & Collective Choice (Next)
- **What we add (general cognition only):**
  1. **Predicting specific others:** compact expectation memory of what a familiar face tends to do next (e.g. give, strike, leave, move toward food).
  2. **Expectation-violation feelings:** wire `anger`, `unfairness`, and `pride` cleanly to *broken expectations* (e.g. helping someone who strikes you, or losing food you carried) — strictly raw feeling intensity, never directives.
  3. **Weighing multiple voices:** allow a mind to integrate several heard signals/postures in the same window before committing to move or act.
  4. **Selective transfer & communication cost check:** verify whether predicting others (and optionally adding real ambient ecological threats like roaming predators / storms in a separate matched control) lets agents distinguish allies from bullies and break signal symmetry.
- **What finally becomes possible to observe:** pushback against bullies (multiple victims turning on one aggressor), voluntary following of skilled/reliable individuals, early **leaders vs consensus vs voting** — or completely unfamiliar governance forms.

### Layer 7 — Live Visual Viewer (Sim / Game Foundation)
- **What we build:** a fast, lightweight local/web viewer reading deterministic replay snapshots (zero simulation logic duplicated in the UI).
- **Features:** live world map (terrain, seasons, fires, shelters, ruins, surface marks, bodies), click-a-person inspector (DNA, feelings, active ideas, face memory, lineage), emergent **signal decoder** (context histograms per sound token), and cultural family trees.

### Layer 8+ — Open-Ended Invention & Civilization Horizon
- Richer composable materials and physical tools (beyond current shaping/binding).
- Multi-token durable surface marks (true external memory / proto-libraries that outlast generations and survive dark ages).
- Long 100+ generation runs across diverse continents/biomes, testing whether agriculture, specialization, settlements, trade, law, or novel social systems emerge organically.

---

## 4. Quick-Start Resume Checklist

When picking this project back up in a new session:
1. Read `BIBLE.md` and `plan.md` first.
2. Run `cargo test --workspace` (expect **35/35 PASS**, zero warnings, First Rule audit clean).
3. Run the speed gate check if touching hot loops (`cargo run --release -p sim_runner -- --bench-speed`).
4. Pick up at **Layer 6** above — design and pre-commit its exact success gates **before** editing code.
5. Remember to stay honest: if a layer stays `NULL`, report it plainly and ask what's missing in nature or learning rather than tweaking knobs.
