# plan.md — Living Master Roadmap & Honest Ledger

> See [BIBLE.md](BIBLE.md) for the non-negotiable First Rule, Mill Principle, architecture boundaries, and scientific honesty contract.
> **Repository:** `https://github.com/bungerz/ag_test_agents.git`. The repair step (section 1b) is on branch `claude/epic-brahmagupta-x54h68`.

---

## 1. Completed Layers (Honest Ledger)

### Layer 0 + Layer 1 — Pure Physics, Speed Gate & Blank-Slate Learner (`7366654`)
- **Built:** 10-attribute continuous matter, seasons, fire/drying/rot/germination, shelter buffering, path wear, shaping/binding, deterministic replay, `AutonomousMind` contract, and blank-at-birth `GrowingIdeaMind` (causal memory, 1–4 hop backward chaining, delayed credit, rest chunking) vs `SimpleReflexMind` and `RandomMind`.
- **Status:** Built, **3 of 4 gates pass**. The original baseline passed 4/4 on one seed. On 200 fresh worlds, survival is `1.75×` Random before the repair step and `1.67×` after it, so gate 1 (`≥ 2×`) **FAILS**. Beating `SimpleReflex`, the winter gate and the chunk gate pass.

### Layer 2 — Generations, DNA/Plasticity, Lifecycle & Natural Forgetting (`4874bfc`)
- **Built:** biological reproduction, inherited DNA baselines (4 body + 8 feeling sensitivities), childhood malnutrition stunting, mammalian infancy clinging/nursing, old-age senescence, slot recycling (`MAX_LIVING_BODIES = 256`), natural plant senescence, organic decomposition, bounded memory (`MAX_IDEAS = 192`), freshness decay, orphan-chunk pruning, and Mill Principle suite.
- **Status (corrected):** Built, but **not verified as first written here**. Its own persistence gate needs 70% of worlds and it never got there: `4/10` originally, `69/200` on fresh worlds before the repair step, `47/200` after it. **FAIL.**
  - Natural forgetting: PASS. Flat speed: FAIL on 200 worlds (`1.26×` before, `1.53×` after; bar `1.25×`).
  - Mill shift gate: FAIL before (`21.1%` drop, bar 50%), PASS after (`55.8%`, recovered).
  - `SimpleReflex` persists in `6/200` and `Random` in `0/200`, so learning does matter.

### Layer 3 — Copying, Artifact Reverse-Engineering & Cooperative Physics (`7b342f0`, `fa7c907`, `90e79c9`)
- **Built:** coarse `4×4` spatial body grid, natural fauna reproduction, large-fauna resistance/retaliation + 3-meat/2-sinew cooperative yield, `enable_combined_force` toggle, observable posture/effect cues, comfort-gated `closeness`, observational copying (10% copy errors, 2-step sequence chunks), curiosity-gated artifact reverse-engineering, strictly separated `AuditProvenance`, two-pass perception ring scan, 90-run 3-seed ablation, top-12 surviving skill audit, and `Mill3` (`with_ruins` vs `no_ruins`).
- **Verified Snapshot (`90e79c9`):**
  - `23/23` tests PASS, zero warnings, Speed Gate **`2.79 µs/at` (`33.4 s`)**.
  - **3/3 Layer 3 pre-committed gates PASS:** `coop = 597` vs `0`; `anc_chunks = 1,529`, `max_hops = 8`, `no_copying = 0`; `slots = 247`, `ratio = 1.38×`, `late = 5.32 µs/at`.
  - Real craft chains survived across generations (`ApplyForcePlant -> EatLocalNutritious`, `meanR = 0.157`).
  - `Mill3`: `fire` showed clean forget-and-rediscover (`84.6% → 44.3% → 90.1%`), and `p3_reverse_eng` cleanly separated `with_ruins` (`14,887`) vs `no_ruins` (`10,576`, +41%; paired end-pop `4W/4L`).
- **Correction (200 worlds):** the mechanisms work, but copying and cooperation **do not change survival**: `full` 68 vs `no_copying` 72 (p = 0.57) and vs `no_combined_force` 65 (p = 0.70). The 3-seed gaps below were too small a sample to read.
- **Correction (First Rule):** artifact reverse-engineering was a recipe we wrote (a bound object taught binding). Repair 6 replaced it, so the `p3_reverse_eng` numbers above do not count as something people did.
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
  - **Correction (200 fresh worlds):** gate 3 could not pass as built, because listeners were scored on signals that had already been erased (repair 1). Marks and signals **cost survival**: `full` 54 vs `no_marks` 76 (p < 0.001), and vs `no_signals` 64 (births −44 per world, 95% −80 to −9).
  - **Survival comparison (3 seeds):** `full` `8/30` (`6,797` births) vs `no_signals` `11/30` (`9,735`), `no_face_memory` `10/30` (`6,471`), `no_marks` `12/30` (`10,556`).

---

## 1b. Repair Step Before Layer 5 (done)

**Why:** several NULLs came from bugs in the learner and in the measuring, not from missing nature, and some behaviours were written by us (First Rule). Repairs were made one at a time, each with a failing test first. A repair stays because it is correct, not because survival went up.

**The user's test for anything built in:** *if it is like DNA, keep it; if it is tinkering, remove it.*

### What was repaired

Births are the mean change per matched world against the step before, on 200 development worlds (seeds `0-19`).

| # | Repair | Births vs step before (95%) |
|---|---|---|
| 1 | **People can hear.** Signals were erased before anyone decided. | +23 (−10 to +56) |
| 2 | **Each outcome counts once.** One gain was paid out again at every rest. | **−50 (−81 to −19)** |
| 3 | **Sequences are judged by their whole payoff,** not by their first step. | +4 (−26 to +33) |
| 4 | **Context is learned.** Ideas never stored the situation they worked in. | +7 (−24 to +37) |
| 5 | **Feelings never pick the action.** Who to approach, flee or strike was our rule. | −10 (−39 to +17) |
| 6 | **Leftover things spark curiosity, not recipes.** | −30 (−61 to +2) |
| 7 | **Signals and marks are treated like any action.** Copying them was forbidden. | −20 (−52 to +13) |
| 8 | **A copied action carries no answers from us.** Copied fire, shelter and cracked food promised warmth or energy. | +0 (−15 to +15) |
| 9 | **Fear and hurt no longer make people want company.** A fixed amount for everyone, not inherited. | −12 (−41 to +17) |

Two corrections to repairs 4 and 6 (below) and speed work came after repair 7: +17 (−14 to +49). All nine together, on development worlds: births −70 (−101 to −39), 49 vs 62 worlds persisting (p = 0.04).

Repairs 1-7 were planned. Repairs 8 and 9 were found by checking the result against `BIBLE.md` afterwards, so the final verdicts below do **not** include them.

### Mistakes made during the step, and fixed
- **Repair 6, first version:** the memory for kinds of objects held 16 and was full at 96% of decisions, so everyday things kept feeling new. It cost survival (43 vs 62 worlds). It now holds 192, chosen from how familiar things became, before the survival result was read.
- **Repair 4, first version:** pure luck in rare situations was mistaken for a real context in up to 46% of simulated lives. Now 1.6% or less.
- **Departure from the plan:** the plan said "about 3.3 standard errors" for learning a context. Used plainly, that rule is fooled by luck in up to 89% of lives, so a stricter one was kept. The plain rule would have passed verdict 3 on development worlds; that PASS could not have been told apart from luck.

### Final verdicts (fresh seeds `100-119`, 200 worlds per condition, run once; before = `0a49334`, repaired = `9f7d09e` with repairs 1-7)

1. **Correctness: PASS.** All tests pass, zero warnings, replay bit-identical.
2. **Limits: PASS.** Speed gate `104.8 s` (limit `180 s`); memory bounds hold.
3. **Learning is real: NULL.** 142 of 1,546 living adults (`9.2%`, bar 50%) hold a learned context.
4. **Repaired vs before, Layer 4 `full`: WORSE.** Births −54 per world (−90 to −17); worlds persisting 51 vs 54 (p = 0.74). Layer 3 `full` is worse on both: 46 vs 68 worlds (p = 0.001), births −101 (−143 to −62).
5. **Gates:**

| Gate | Before | Repaired |
|---|---|---|
| Layer 1: 2× Random / beats reflex / winter / chunks | FAIL / PASS / PASS / PASS | FAIL / PASS / PASS / PASS |
| Layer 2: persistence / flat speed / forgetting / Mill shift | FAIL / FAIL / PASS / FAIL | FAIL / FAIL / PASS / **PASS** |
| Layer 3: cooperation / culture / flat speed | PASS / PASS / PASS | PASS / PASS / **FAIL** (`1.64×`, bar `1.40×`) |
| Layer 3 survival gate | PASS | **FAIL** (object curiosity costs: 46 vs 68 without it) |
| Layer 4: no regressions / faces / signals / marks | PASS / NULL / NULL / NULL | **FAIL** (`1.51×` slowdown) / NULL / NULL / NULL |
| Layer 4 survival gate | FAIL (signals, faces, marks) | FAIL (signals, marks) |

**Mill3 (ruins): NULL.** Before, ruins kept binding alive in more people (+9.6 points, 95% +7.8 to +11.5), and only binding: exactly the skill our recipe planted when someone saw a bound object. Without the recipe the difference is gone (−0.8, −3.2 to +1.6). Leftover things do not yet help anyone relearn a skill.

**What this means:** the largest clear loss came from repair 2: paying out one gain many times was an error that happened to help. Curiosity about objects also costs survival. Removing the other built-in rules had no clear effect on its own. The repaired numbers are lower and are the honest starting point for Layer 5.

**Survival gate (new, permanent):** `full` FAILS if it is significantly worse than any of its controls: exact McNemar `p < 0.05` on persisting worlds, or a 95% births interval fully below zero.

---

## 2. Honest Diagnosis: Why Society Hasn't Ignited Yet

Rewritten from the final run above.

1. **Knowing *when* dies with each person.** Among living people, 1% hold a learned context in their first year, 8% in the second, 18% in the third and 55% in the fourth. Few get that far: before the repairs the median age at death was about two-thirds of a year. Copying passes on the action but not the situation it was used in, so every generation starts again.
2. **Nobody needs anybody.** Working together happens far more often after the repairs (607 → 2,934 joint feats, mostly moving boulders), yet worlds without combined force do just as well (54 vs 46 persisting, p = 0.19). There is also no way to hand something to another person.
3. **Trying new things costs and does not pay back.** Marks (−90 births per world), signals (−48) and curiosity about objects (−51) all cost survival. The price is measured. Our best guess, still to be tested, is that the benefit is missing because of points 1 and 2.
4. **Voices are heard but mean nothing.** Listeners can now hear, and still react the same to both sounds (`0.02%` difference, bar 2%). This NULL is now a real one.
5. **Hunger is the only danger.** 87% of deaths are starvation and none are from cold, so shelter, fire and company against winter have little to offer. Six of the ten lands almost never keep anyone alive (0 or 1 of 20 worlds).
6. **Two feelings are not connected.** Caring and pride are computed but the mind never feels them as something that matters.

---

## 3. Forward Roadmap (Step by Step Toward the Dream)

> Every future layer obeys [BIBLE.md](BIBLE.md): zero social rules, pre-committed gates, matched-seed ablations, honest reporting.

### Layer 5 — Clear Minds & Knowledge That Outlives People (Next)
- **Status:** approved plan, pass marks fixed below **before any code**. Development seeds `0-19`; the verdict uses fresh seeds `200-219`, once.
- **Why this comes before giving (measured on development worlds):** people starve beside food, and they know better. 81% of starving people saw food during their last day, and in about 90% of dying moments they already knew how to find, reach and eat it. They spent 25% of that time on sounds and marks and 2% eating.
- **Cause: superstition.** An action is credited with everything that ever happened at the same moment and never loses that credit. 74% of plans start with a step that has no real link to the goal.
- **Best possible case for each idea** (perfect versions in scratch copies, never part of the project; births per matched world, 95%):

| If people had... | Minds as today (200 worlds) | Clear minds (100 worlds) |
|---|---|---|
| Clear minds (rough prototype, 100 worlds) | **+154** (+109 to +202) | – |
| Everything their parent knew, from birth | **+253** (+202 to +306) | **+78** (+31 to +125) |
| Perfect handing over of food | +1 (−29 to +31) | −6 (−55 to +42) |
| Perfect sharing of energy | −36 (−65 to −9) | −70 (−112 to −30) |
| Only knowing *when* an action works | +13 (−6 to +32) | −6 (−24 to +12) |

- **What we add (general learning only, never naming an action, an object or a goal):**
  1. **Learning what really causes what:** an action causes something only as far as it happens more often with the action than without it. A plan is worth its goal times the chance that its steps work. This removes `wanted_effects_for`, a list we had written by hand.
  2. **Tracing what still makes people starve beside food.** In the prototype, picking up and putting down rose from 10% to 35% of dying time. Fixed only if a failing test shows a general flaw in learning.
  3. **Watching as a weaker form of living:** what visibly happens around a watched person goes into the same tallies as one's own life, at half weight. Failures count too. Inner states such as hunger are never visible.
- **Pre-committed verdicts (seeds `200-219`, 200 worlds per condition):**
  1. **Correctness:** all tests pass, zero warnings, replay bit-identical. Required.
  2. **Limits:** speed gate under `180 s`, memory bounds hold. Required.
  3. **Clear minds:** Layer 4 `full` is BETTER than before on the paired test, **and** at least 40% of starving days are survived (33% today, 43% in the prototype). PASS or NULL.
  4. **Knowledge outlives people:** Layer 3 `full` is BETTER than `no_copying` (no clear difference today). PASS or NULL.
  5. **All Layer 1-4 gates and the survival gate:** reported as they fall, thresholds unchanged.
- **What may look worse, said in advance:** adults holding a learned *when* fell from 10% to 2% in the prototype; more people alive may keep the flat-speed gates failing; the harshest lands may stay empty.

### Layer 6 — Needing Each Other: Nature, Giving, Caring & Pride
- **Status:** needs its own plan and pre-committed gates. It comes after Layer 5 because even perfect giving changes nothing in a nature where one person alone is enough.
- **Candidates (pure nature & general learning only):**
  1. **Stronger natural interdependence:** things worth doing that one body cannot do alone (e.g. large prey that rots before one person can use it, or recovery helped by warmth and food from others).
  2. **Physical transfer:** one body can hand the object it carries to an adjacent body. No rules for sharing, payment or debt.
  3. **Caring and pride as felt values:** like hunger or closeness, never as instructions.
  4. **Longer credit:** an action like calling or giving can receive credit 5-15 ticks later.
- **No special rule against babbling or marking.** If signals and marks are useless, minds must find that out through learning that works the same for every action.
- **Ablation controls:** `full`, `no_give`, `no_signals`, `no_face_memory`, `no_combined_force`.
- **What we watch for (zero rules):** does `full` beat `no_give` on survival? Do signals acquire non-zero mutual information (`I >> 0.01 bits`)? Do pairs or bands persist above chance?

### Layer 7 — Modeling Other Minds, Expectations & Collective Choice
- **What we add (general cognition only):**
  1. **Predicting specific others:** compact expectation memory of what a familiar face tends to do next (e.g. give, strike, leave, move toward food).
  2. **Expectation-violation feelings:** wire `anger`, `unfairness`, and `pride` cleanly to *broken expectations* (e.g. helping someone who strikes you, or losing food you carried) — strictly raw feeling intensity, never directives.
  3. **Weighing multiple voices:** allow a mind to integrate several heard signals/postures in the same window before committing to move or act.
- **What finally becomes possible to observe:** pushback against bullies (multiple victims turning on one aggressor), voluntary following of skilled/reliable individuals, early **leaders vs consensus vs voting** — or completely unfamiliar governance forms.

### Layer 8 — Live Visual Viewer (Sim / Game Foundation)
- **What we build:** a fast, lightweight local/web viewer reading deterministic replay snapshots (zero simulation logic duplicated in the UI).
- **Features:** live world map (terrain, seasons, fires, shelters, ruins, surface marks, bodies), click-a-person inspector (DNA, feelings, active ideas, face memory, lineage), emergent **signal decoder** (context histograms per sound token), and cultural family trees.

### Layer 9+ — Open-Ended Invention & Civilization Horizon
- Richer composable materials and physical tools (beyond current shaping/binding).
- Multi-token durable surface marks (true external memory / proto-libraries that outlast generations and survive dark ages).
- Long 100+ generation runs across diverse continents/biomes, testing whether agriculture, specialization, settlements, trade, law, or novel social systems emerge organically.

---

## 4. Quick-Start Resume Checklist

When picking this project back up in a new session:
1. Read `BIBLE.md` and `plan.md` first.
2. Run `cargo test --workspace` (expect **57/57 PASS**, zero warnings, First Rule audit clean).
3. Run the speed gate check if touching hot loops (`cargo run --release -p sim_runner -- --bench-speed`).
   Compare builds with `--seeds 20 --only full --json-out x.json` and `--compare before.json after.json`. Three seeds are too few to read survival. Seeds `100-119` are used up; take new ones for the next verdict.
4. Pick up at **Layer 5** above. Its pass marks are fixed; do not change them.
5. Remember to stay honest: if a layer stays `NULL`, report it plainly and ask what's missing in nature or learning rather than tweaking knobs.
