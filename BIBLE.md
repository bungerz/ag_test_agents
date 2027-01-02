# BIBLE.md — Project Constitution

> **One sentence:** Grow a whole human world from blank-slate people in a rich physical nature, write zero social rules, and watch honestly what they build together — or whether nothing happens at all.

---

## 1. The Question & The Dream

**The Question:**
Put people who know nothing into a varied, living nature and let them live. Do they come to live in groups? Which kinds of groups? Who decides, and why do others follow? Does democracy come naturally? Do rulers? Are there better ways to live together that nobody on Earth has found yet?

**The Dream:**
From a few people who only look for food, up to something as complex as human civilization — and beyond it if possible. What one generation creates becomes part of the physical world, shapes the next generation, and makes the next discovery possible. Farming, property, trade, money, cities, armies, law, states, companies, and science may appear or not. If they do, **people must have made them**.

In the long run, this simulation can also become the foundation of a live sim or game where completely independent minds adapt to any environment without scripted behavior.

**When has it worked?** When people do something we did not put there and did not expect, and their children build on it. Not when a percentage is high. What they made themselves is kept in `GIVEN.md`.

**The three directions:**
1. **A nature that never runs out,** so that there is always something new to find.
2. **More to want than food.** People who are fed and want nothing have no reason to invent, to deal with each other or to argue. More *feelings*, never instructions.
3. **One simple mind that learns in general:** it copies, puts together, imagines and talks.

**The order:** people first. Nature is kept simple, but without a last step, until people with a real mind can organise themselves in any simple world. Rich nature comes after that.

Then let it run for many generations, and mostly watch.

---

## 2. The First Rule, Above All Others

**Never write people's rules.**

Give them only four things:
1. **A nature:** varied land, seasons, day/night, materials with continuous physical properties (mass, hardness, sharpness, flexibility, moisture, nutrition, decay, temperature, viability, durability), and things that grow, rot, break, burn, weather, and combine.
2. **A body:** hunger (energy), cold (warmth), pain (integrity), fatigue (stamina), inherited DNA baselines, lifetime plasticity, birth, helpless infancy, aging, and death.
3. **Human feelings:** closeness, fear, curiosity, anger, pride, caring for one's young, and minding being treated badly. **Only the feeling — never what to do about it.**
4. **A mind that can learn anything:** notice, remember, try, invent, imitate with mistakes, reverse-engineer leftover things, forget unused habits, and pass useful ideas on.

**The Litmus Test (ask before adding anything):**
> *Would this still make sense if nobody had ever farmed, traded, or ruled?*
> If **no**, leave it out. If unsure, pause and ask.

**Automated Enforcement:**
`crates/sim_runner/src/main.rs::first_rule_static_audit_zero_social_code` scans all `.rs` files in `crates/world_core/src`, `crates/mind_core/src`, `crates/env_v2/src`, `crates/macro_sketch/src`, `crates/living/src` and `crates/watch/src` (including comments) for forbidden social/civilization identifiers:
`group_id`, `tribe`, `leader`, `owner`, `property`, `trade`, `currency`, `reputation`, `law`, `vote`, `recipe`, `tech_tree`, `building_type`, `profession`.

*(Note: copying an action you watch someone do, or remembering which face was nearby when you got hurt, are general learning abilities — never rules about who to obey, who is a friend, or how to share.)*

---

## 3. The Mill Principle

What people build and use becomes ordinary **nature** for the generations born after them.

- A built shelter, shaped blade, bound composite, or scratched stone sits physically in the world just like a tree or rock.
- Minds have a **bounded memory (`MAX_IDEAS = 192`)** and time-based freshness decay — unused skills naturally fade and are forgotten (like how old mills became unnecessary and forgotten once life moved on).
- Nothing is permanently lost if nature still allows it: later generations can **rediscover** forgotten capabilities from physical experimentation, from **leftover ruins** (artifact reverse-engineering), or from **durable surface marks** that outlast any one brain.

---

## 4. When the World Stands Still

- **Don't help it along, and don't turn knobs until it looks right.**
- Ask what is missing in **nature** or in **how minds learn in general**, and add that as a whole.
- If nothing is missing, then nothing happened — and **that is a real scientific result.**

### What Earlier Attempts Taught Us
- Small sensible-looking rules creep in one at a time until we have written people's lives ourselves.
- **Top-down design works well.** Check the whole idea in a rough, fast model first (`SKETCH.md`), then replace one rough part after the other with a real one, and check the whole again each time. One day of this showed more about the idea than weeks of repairing single pieces.
- **The rule of two:** at most two rounds on one question. Then the result is written down as it is, and we move on.
- Polishing one piece for days is a trap — get people living together early, even if each piece is rough.
- If everybody soon has enough on their own, nobody needs anybody and nothing grows. There must be things worth doing that one person cannot do alone.
- Knowledge that dies with its owner leads nowhere. It must be able to outlast people.
- More ideas alone don't help, and more to learn from alone doesn't either — it takes both.
- Being able to talk doesn't make a group wise. Groups can decide worse together than each person alone.
- What people learn must come from **how life actually went** (including painful mistakes!), not only from what they expected.
- Keep it fast: a beautiful idea that takes months to watch is useless.

---

## 5. Scientific Honesty Contract

1. **Pre-commit success gates before running.** Never move the goalposts afterwards.
2. **Never fake it.** If we placed something in the world ourselves, say so plainly — it doesn't count as something people made.
3. **Prove emergence came from before.** Show the lineage, context, or matched-seed control proving an effect wasn't luck or hidden wiring.
4. **Always test multiple worlds and multiple seeds** (10 varied climatic/geographic presets × multiple seeds), never just the one seed that looked good.
5. **Report NULL and FAIL results plainly.** An honest `NULL` tells us exactly what bottleneck is missing next.
6. **Zero hidden leaks.** Scientific audit metadata (`AuditProvenance`, `audit_face_valence`, `audit_cultural_ideas`) is strictly isolated from `Perception` and `decide()`.
7. **Bit-identical deterministic replay** per world seed (`world_core` test invariant).

---

## 6. Workspace Architecture & Hard Boundaries

Zero external dependencies (`no_std`-style pure Rust, fast single-core execution):

| Crate | Responsibility | Hard Boundary |
| :--- | :--- | :--- |
| **`crates/world_core`** | Pure physics, 10-attribute continuous matter, seasons, biology, DNA + plasticity, spatial `4×4` body grid, signals, weathering marks, cooperative forces. | Zero AI, zero social rules, zero knowledge of `mind_core`. |
| **`crates/mind_core`** | World-agnostic `AutonomousMind` trait, blank-at-birth `GrowingIdeaMind` (causal memory, 1–4 hop backward chaining, delayed credit, rest chunking, forgetting, face memory, social copying), plus `SimpleReflexMind` and `RandomMind` baselines. | **Zero dependency on `world_core`.** Only sees `Perception` and emits `Action`. |
| **`crates/mind_core/src/v2`** | The mind now being developed: `MacroHumanMind`, one blank mind for any world. It gets unnamed features, a list of possible actions and its own feelings; it forms its own kinds of thing and situations, learns what each deed brings (`results.rs`), watches others (`watching.rs`) and weighs all it knows side by side (`scales.rs`). Skills (`routines.rs`) are built but switched off. | Zero dependency on `world_core` and on the Phase 1 ideas. Nothing tells it what a feature or an action means. |
| **`crates/mind_core/src/one.rs`** | The next mind: one memory used for everything (learning, imagining, copying, knowing people, telling). | The same as for v2. |
| **`crates/env_v2/src/simple_land.rs`** | Simple worlds that are all different: a few places, things, hands. What is made stays and can be used by those who could not make it. | No knowledge of any mind. What comes of a deed is told to nobody. |
| **`crates/env_v2`** | Worlds for the v2 mind: an adapter to the wilderness of `world_core`, and small test rooms (alien world, arena, crisis, World 5, migration). | What the test rooms contain was placed there by us, so it never counts as something people made. |
| **`crates/macro_sketch`** | The whole idea in a rough model, in seasons and generations (see `SKETCH.md`). | No dependencies. What it gives its people ready-made is not shown to be learnable. |
| **`crates/living`** | The one loop that brings a simple land and the minds in it together, moment by moment. The experiments and the viewer both run it. | No rules of its own. |
| **`crates/watch`** and **`viewer/`** | Looking on: writes out after each moment all there is to see, and a page that shows it (`viewer/README.md`). | Only reads. A test checks that a watched world goes on exactly like an unwatched one. |
| **`crates/sim_runner`** | Zero-allocation sensory-motor bridge (`VIEW_RADIUS = 4`, `HEAR_RADIUS = 6`), deterministic multi-world/multi-seed experiment suites, speed benchmark, and First Rule static audit. | Only place allowed to inspect hidden audit provenance for reporting. |

### Performance Budget
- **Hard Speed Gate:** `200 agents × 60,000 ticks (50 gen, 1 core)` must extrapolate to **`< 180.0 s`** (current head: **`59.4 s` / `4.95 µs/agent-tick`**).
- **Hard Memory Bounds:** `MAX_LIVING_BODIES = 256` (slot recycling), `MAX_WORLD_OBJECTS = 4800`, `MAX_IDEAS = 192`, `FACE_CAP = 16`.

### Reproducible CLI Commands
Run from repo root:

```bash
# All unit, physics, mind & First Rule static audit tests
cargo test --workspace

# Speed gate + Layer 1 (10 worlds x 3 minds)
cargo run --release -p sim_runner -- --bench-speed --suite layer1 --worlds 10

# Layer 2 (25-year generational persistence) & Mill Principle suites
cargo run --release -p sim_runner -- --suite layer2 --worlds 10
cargo run --release -p sim_runner -- --suite mill

# Layer 3 (90-run 3-seed copying/coop ablation) & Mill3 (ruins vs no_ruins)
cargo run --release -p sim_runner -- --suite layer3 --worlds 10 --seeds 3
cargo run --release -p sim_runner -- --suite mill3 --seeds 2

# Layer 4 (120-run 3-seed faces/voices/marks ablation)
cargo run --release -p sim_runner -- --suite layer4 --worlds 10 --seeds 3

# v2 mind: all worlds, 20 matched seeds (wilderness: 200 worlds), about 3 min on 4 cores
cargo run --release -p sim_runner -- --suite v2 --seeds 20 --json-out after.json
# The one mind in simple worlds, and the same with abilities left out (about a minute)
cargo run --release -p sim_runner -- --suite people --worlds 24 --moments 3000 --only Full,Random,Alone
# Watch a world: open viewer/nobody-told-them.html. To see a run exactly as the experiments have it:
cargo run --release -p watch --example record -- 7010 1500 world-7010.rec
# Only some worlds or versions, other seeds, and before/after in the same worlds
cargo run --release -p sim_runner -- --suite v2 --seeds 20 --bench crisis,wilderness --only full
cargo run --release -p sim_runner -- --suite v2 --seeds 20 --seed-offset 300
# Do groups that grow up apart become different?
cargo run --release -p sim_runner -- --suite v2-culture --seeds 20
# 25 years in the wilderness, v2 mind and Phase 1 mind in the same lands (not part of the default run)
cargo run --release -p sim_runner -- --suite v2 --seeds 3 --bench long_run
cargo run --release -p sim_runner -- --compare before.json after.json
```
