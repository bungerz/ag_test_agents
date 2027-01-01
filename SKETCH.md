# SKETCH.md: the whole idea, coarsely

> Top down instead of bottom up: first see whether the idea of [BIBLE.md](BIBLE.md) holds at all in a rough model, then replace one rough part after the other with a real one, and check the whole idea again each time.

## What the model is

`crates/macro_sketch`, no dependencies, seasons and generations instead of steps and bites.

| Given | How roughly |
|---|---|
| **Nature** | 9 places with different materials. Putting two things together always gives the same third thing, fixed by nature and written down nowhere. There is no end to it. Some things take many hands. Land gives more to those who know more, but not without end |
| **Body** | Food, danger, age, children who have to be fed |
| **Feelings** | Company, care for one's own children, minding bad treatment. Only how strongly they are felt, and that is inherited |
| **Mind** | Starts blank. Remembers how each deed and each person has felt, copies with mistakes, forgets what is not used, sees who is gathering, imagines what a deed would bring, can say what it is up to |

Each season everybody does one of seven things: work, come along with someone, try something, watch someone, take, give, move. Nothing says when, or with whom.

**17 numbers that we would otherwise pick by hand are drawn at random for every world** (how often copying works, how long a life is, how heavy things are, ...), so that an answer does not hang on one lucky choice.

## What it cannot show

- That a real mind learns to do these things. Copying and imagining are simply given here. Whether `mind_core` can do them is the next level down.
- Anything about kinds of rule, such as democracy. At most that someone is followed.
- **We assume that nature has no end of things to find.** Whether `world_core` is that rich is an open question.

## How it came about (development worlds 0-15, looked at many times)

1. First version: people robbed each other 39% of the time. That was our own doing: "dislike makes robbing more attractive" is a rule for people. It was removed, together with "give to the poorer" and "watch the better off". Since then every deed is only as good as it has felt.
2. Know-how snowballed from the start, but only 2% of work was done in groups, though it would pay 1.5 to 8 times as much in most worlds.
3. Guesses that were **wrong**: people cannot see who is gathering; people live in plenty.
4. What helped: **being able to imagine** what a deed would bring, for all deeds alike. Groups 2% to 6%, and know-how goes deeper. Talking, last, brought 7%. There we stopped, in order not to turn knobs until it looks right.

## Claims, written down before the final run

Fresh worlds 1000-1059, 1,000 years each, run once. "Clearly" means that the 95% range of differences in the same worlds excludes zero.

| # | What the bible says | Holds when | We expect |
|---|---|---|---|
| 1 | What one generation creates makes the next discovery possible | Know-how clearly still goes deeper from the middle to the end, and at least half of all worlds still snowball at the end | Holds |
| 2 | "It takes both": ideas and people to learn from | Clearly shallower without putting together, and without watching | Holds |
| 3 | Knowledge must be able to outlast people, in things | Clearly shallower without lasting things | Fails |
| 4 | There must be things one cannot do alone | Clearly shallower without heavy things | Holds |
| 5 | People come to live and work in groups | At least 20% of work is done together | **Fails** |
| 6 | Some are followed | The same person again, and one person by many, both clearly beyond chance | Holds |
| 7 | Groups come to have ways of their own | The way of sharing at a place clearly stays its own past 60 years | Open |
| 8 | Feelings matter | Clearly deeper know-how or more people with feelings than without | Open |
| 9 | Inherited nature matters | The same, against everybody being born with the usual nature | Open |
| 10 | A mind that can imagine matters | Clearly deeper than without thinking ahead | Holds |

```bash
cargo run --release -p macro_sketch -- --worlds 60 --first 1000 --years 1000 --out sketch.csv
```
