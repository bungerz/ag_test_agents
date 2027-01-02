# The viewer

Open `nobody-told-them.html` with a double click. The real minds from `crates/mind_core` live in the real land from `crates/env_v2`, right in the page. It needs no server and no install.

**It serves the watching, nothing else.** People are given nothing by it, and nobody in the world knows of it. A test (`looking_on_changes_nothing`) checks that a world goes on the same with and without somebody looking.

## What one sees

| | |
|---|---|
| The land | Six places in a ring, all people, all things. Made things look like what they were made of, and paths are worn where people walked |
| Click a person | Body, feelings, what they weigh right now and how well they know it, where their memories come from, family, what they were born with |
| Click a thing | What it is good for, what it was made of, who made it first, what came of it |
| What happened | Firsts, finds, losses, use of what the dead left behind. Read from the events of the world, nothing is made up |
| What they made | Everything ever made, from nature on the left to what is furthest from it |
| The line at the bottom | Drag to any moment. Moments not lived yet are lived first |

Keys: space plays and pauses, `1` to `5` speed, arrow keys go by one moment, `C` camera, `T` what they made, `F` follow, `M` sound, `H` hides everything but the land.

**deepest:** the most steps from nature of anything that three or more people used in the last 300 moments. **inherited:** of all uses of made things in that time, how many were of things whose maker is dead.

## What is ours and not theirs

Names of people and things, trees, sea, light, where exactly somebody stands within a place, and how things look. In the world there is only "at this place", and nothing has a name.

## A world here is not the same run as in the experiments

The same number is the same land. But a browser rounds some calculations a little differently, and that is soon enough for another history. To see a run exactly as the experiments have it, write it down and choose *Open a recording*:

```bash
cargo run --release -p watch --example record -- 7010 1500 world-7010.rec
```

A world that was watched is no longer a fresh one. Don't watch worlds that are meant for a test.

## Building it

```bash
rustup target add wasm32-unknown-unknown   # once
viewer/build.sh
```

The page carries three.js inside (MIT licence). The Rust side still has no outside dependencies.

## For a game later

- The world runs in a worker of its own (`src/sim.worker.js`), and the picture only gets a list of numbers per moment (`crates/watch/src/lib.rs`). A server could send the same list.
- The picture never changes the world. Whatever a player may do one day goes the other way, as one more message to the worker, and becomes a choice in `Living::moment_seen_by`.
- Deciding in parallel belongs in `Living::moment_seen_by` (`crates/living`). The first beat (`intend`) only reads, so it can be split up as it is. In the second, each one sees what those before have already decided, so splitting it changes what happens and is a question for the experiments.
