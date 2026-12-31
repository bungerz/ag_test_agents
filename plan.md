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

---

## 1b. Repair Step Before Layer 5 (in progress)

**Why:** several NULLs came from bugs in the learner and in the measuring, not from missing nature, and three behaviours were written by us (First Rule). Repairs are made one at a time, each with a test. A repair stays because it is correct, not because survival went up. No constant is tuned to improve results.

1. **People can hear:** signals were erased before anyone decided, so the Layer 4 listener gate could not pass.
2. **Each outcome counts once:** one gain was paid out again at every rest.
3. **Sequences are judged by their payoff,** not only by their first step.
4. **Context is learned:** ideas never stored the situation they worked in.
5. **Feelings never pick the action:** who to approach, flee or strike was chosen by our rule.
6. **Leftover things spark curiosity, not recipes:** seeing a bound object directly taught binding.
7. **Signals and marks are treated like any action:** copying them was forbidden.

**Pre-committed verdicts** (written before any repair; seeds `0-19` are for development, the verdict uses fresh seeds `100-119`, run once):

1. **Correctness:** all tests pass with zero warnings, replay stays bit-identical. Required.
2. **Limits:** speed gate `< 180 s` and memory bounds hold. Required.
3. **Learning is real:** at least 50% of living adults hold one or more learned-context ideas in Layer 4 `full`. PASS or NULL.
4. **Repaired vs before, Layer 4 `full`:** better, no clear change, or worse, by paired tests over 200 matched worlds.
5. **All Layer 1-4 gates (thresholds unchanged) plus the survival gate:** reported as they fall.

**Survival gate (new, permanent):** `full` FAILS if it is significantly worse than any of its controls: exact McNemar `p < 0.05` on persisting worlds, or a 95% births interval fully below zero.

---

## 2. Honest Diagnosis: Why Society Hasn't Ignited Yet

Layer 4 gave us a super clear scientific answer instead of fake emergence:
1. **No real mutual dependency or giving:** lone bodies still survive best on their own in mild worlds, there is no physical way to **hand carried matter** (`Give`) to an adjacent body, and calling another person over never directly solves a crisis the *caller* couldn't handle alone.
2. **Short credit horizon:** minds only learn 1–3 tick associations, so *"I called while near big prey / hurt → someone came 6 ticks later → we both gained"* is nearly invisible over random babbling.
3. **Exploration dilution:** adding 10 new raw actions (`EmitSignalA/B`, `MarkNearbySurface`, etc.) taxes stamina and memory slots before returning survival payoff, which is why `full` trailed `no_signals` and `no_marks`.

---

## 3. Forward Roadmap (Step by Step Toward the Dream)

> Every future layer obeys [BIBLE.md](BIBLE.md): zero social rules, pre-committed gates, matched-seed ablations, honest reporting.

### Layer 5 — Mutual Dependency, Physical Transfer & Longer Social Credit (Next)
- **What we add (pure nature & general learning only):**
  1. **Physical transfer (`GiveCarried`):** one body can physically hand/transfer the object it carries to an adjacent body (no rules for "sharing", "payment", or "debt" — just hand-to-hand physics, like a mother dropping food to a child).
  2. **Stronger natural interdependence:** harder physical events/crises where a lone body genuinely struggles (e.g., rich perishable large-prey windfalls requiring help before rot, thermal/injury recovery assisted by proximity/warmth/food transfer, or harsher solo-risk worlds with high cooperative upside).
  3. **Longer social credit horizon:** extend episodic/delayed credit window (or event-anchored memory) so an action like calling or giving can actually receive credit 5–15 ticks later when a partner arrives or returns a gain.
  4. **Exploration hygiene:** stop wasting random stamina/memory on unrewarded babbling and marking so new abilities don't regress basic foraging.
- **Pre-committed ablation controls:** `full`, `no_give`, `no_signals`, `no_face_memory`, `no_combined_force`.
- **What we watch for (zero rules):** does `full` finally beat solo/no-give controls on survival? Do signals acquire non-zero mutual information (`I >> 0.01 bits`)? Do reciprocal pairs/bands persist above chance?

### Layer 6 — Modeling Other Minds, Expectations & Collective Choice
- **What we add (general cognition only):**
  1. **Predicting specific others:** compact expectation memory of what a familiar face tends to do next (e.g. give, strike, leave, move toward food).
  2. **Expectation-violation feelings:** wire `anger`, `unfairness`, and `pride` cleanly to *broken expectations* (e.g. helping someone who strikes you, or losing food you carried) — strictly raw feeling intensity, never directives.
  3. **Weighing multiple voices:** allow a mind to integrate several heard signals/postures in the same window before committing to move or act.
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
2. Run `cargo test --workspace` (expect **29/29 PASS**, zero warnings, First Rule audit clean).
3. Run the speed gate check if touching hot loops (`cargo run --release -p sim_runner -- --bench-speed`).
4. Pick up at **Layer 5** above — design and pre-commit its exact success gates **before** editing code.
5. Remember to stay honest: if a layer stays `NULL`, report it plainly and ask what's missing in nature or learning rather than tweaking knobs.
