# BIBLE.md — Project Constitution

> **One sentence:** Grow a whole human world from blank-slate people in a rich physical nature, write zero social rules, and watch honestly what they build together — or whether nothing happens at all.

---

## 1. The Question & The Dream

**The Question:**
Put people who know nothing into a varied, living nature and let them live. Do they come to live in groups? Which kinds of groups? Who decides, and why do others follow? Does democracy come naturally? Do rulers? Are there better ways to live together that nobody on Earth has found yet?

**The Dream:**
From a few people who only look for food, up to something as complex as human civilization — and beyond it if possible. What one generation creates becomes part of the physical world, shapes the next generation, and makes the next discovery possible. Farming, property, trade, money, cities, armies, law, states, companies, and science may appear or not. If they do, **people must have made them**.

In the long run, this simulation can also become the foundation of a live sim or game where completely independent minds adapt to any environment without scripted behavior.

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
`crates/sim_runner/src/main.rs::first_rule_static_audit_zero_social_code` scans all `.rs` files in `crates/world_core/src` and `crates/mind_core/src` (including comments) for forbidden social/civilization identifiers:
`group_id`, `tribe`, `leader`, `owner`, `property`, `trade`, `currency`, `reputation`, `law`, `vote`, `recipe`, `tech_tree`, `building_type`, `profession`.

A word scan cannot see a rule hidden in behaviour, so these tests in `crates/mind_core` check what minds actually do:
- `flipping_every_feeling_never_changes_what_a_blank_mind_does`: liking or disliking someone is never turned into an action by us.
- `no_feeling_decides_what_a_person_needs`: fear, hurt, anger, pride or caring never decide what someone wants.
- `only_looking_at_leftovers_never_creates_an_idea` and `how_a_thing_was_made_never_changes_what_a_blank_mind_does`: things spark curiosity, never instructions.
- `a_copied_action_promises_only_what_was_seen_to_happen_to_a_body`: copying never comes with our answers.
- `swapping_histories_swaps_plans`: the planner knows no action or situation by itself, only what was lived.
- `what_merely_happened_at_the_same_time_is_never_used_to_get_food`: a coincidence is never taken for a cause.
- `a_blank_mind_does_not_favour_full_plants`: seeing how full a plant is never says what it is good for.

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
| **`crates/sim_runner`** | Zero-allocation sensory-motor bridge (`VIEW_RADIUS = 4`, `HEAR_RADIUS = 6`), deterministic multi-world/multi-seed experiment suites, speed benchmark, and First Rule static audit. | Only place allowed to inspect hidden audit provenance for reporting. |

### Performance Budget
- **Hard Speed Gate:** `200 agents × 60,000 ticks (50 gen, 1 core)` must extrapolate to **`< 180.0 s`** (current: **`143.7 s` / `11.97 µs/agent-tick`**, on the machine used for Layer 5).
- **Hard Memory Bounds:** `MAX_LIVING_BODIES = 256` (slot recycling), `MAX_WORLD_OBJECTS = 4800`, `MAX_IDEAS = 192`, `FACE_CAP = 16`, `KIND_CAP = 192` (kinds of objects remembered), `MAX_LINKS = 128` (causes remembered).

### Reproducible CLI Commands
Run from the repository root:

```bash
# All unit, physics, mind & First Rule static audit tests (currently 76/76)
cargo test --workspace

# Speed gate (run it on an otherwise idle machine)
cargo run --release -p sim_runner -- --bench-speed

# Every suite: 10 worlds x 20 seeds. Three seeds are too few to read survival.
cargo run --release -p sim_runner -- --suite layer1 --seeds 20
cargo run --release -p sim_runner -- --suite layer2 --seeds 20
cargo run --release -p sim_runner -- --suite mill --seeds 20
cargo run --release -p sim_runner -- --suite layer3 --seeds 20
cargo run --release -p sim_runner -- --suite mill3 --seeds 20
cargo run --release -p sim_runner -- --suite layer4 --seeds 20

# Quick before/after check of one change on the same worlds
cargo run --release -p sim_runner -- --suite layer4 --seeds 20 --only full --json-out after.json
cargo run --release -p sim_runner -- --compare before.json after.json

# Final verdict on fresh seeds (add to any suite)
#   --seed-offset 200
```
