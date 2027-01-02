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
2. Know-how snowballed from the start, but only 2% of work (by the wrong measure, see below) was done in groups, though it would pay 1.5 to 8 times as much in most worlds.
3. Guesses that were **wrong**: people cannot see who is gathering; people live in plenty.
4. What helped: **being able to imagine** what a deed would bring, for all deeds alike. Groups 2% to 6% by that measure, and know-how goes deeper. Talking, last, brought 7%. There we stopped, in order not to turn knobs until it looks right.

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

## Result (fresh worlds 1000-1059, run once on `4cc17b4`)

**In one sentence:** the half of the idea about know-how holds in the rough model; people are often together, but not yet *for* something.

> **Corrected afterwards.** Claim 5 was first published as failed, with 7% of work done together. The measure was wrong: it also counted children, who do not choose yet, and people who were not working. Counted as the claim says, on the same program and the same worlds (all other numbers identical to the last digit), it is **29%**.

54 of 60 worlds last 1,000 years. Everything measured is in `crates/macro_sketch/results/`.

| # | Claim | Result | |
|---|---|---|---|
| 1 | Discoveries make further ones possible | **HOLDS** | 4 steps deep after 100 years, 12 after 500, 20 after 1,000 (`+7.4` [+6.2, +8.6]). 50 of 60 worlds still snowball (at the end over a quarter and half a step deeper than in the middle) |
| 2 | It takes both, ideas and people to learn from | **HOLDS** | Without watching 1.8 steps instead of 19.5, without putting things together 0. Both also cost whole worlds: 10 and 23 of 60 |
| 3 | Knowledge must outlast people in things | **FAILS** | No difference (`-0.2` [-1.3, +0.9]). Where people live side by side all the time, watching is enough |
| 4 | There must be things one cannot do alone | **HOLDS, weakly** | `+4.4` [+2.5, +6.5]. But big things also hold more here, so part of this is just a richer nature |
| 5 | People work in groups | Holds by the letter, **but without a purpose** | 29% of work (corrected, see above), in groups of 2.9. But it is 31% where nothing takes several people, so they are not together because they need each other |
| 6 | Some are followed | Holds by the letter, **but says little** | The same person again 76% against 34% by chance. One person is followed by many beyond chance, but just as much when nobody knows anybody, so that comes from how the model works and not from a person. Children of the followed are followed *less* than chance |
| 7 | Groups have ways of their own | Holds by the letter, **tiny** | `0.013` on a scale where ways of sharing run from 0 to 0.75 |
| 8 | Feelings matter | **NULL** | Know-how `+1.1` [-0.4, +2.9], people `+38` [-44, +131] |
| 9 | Inherited nature matters | **HOLDS** | Know-how `+1.6` [+0.4, +2.7], people `+76` [+37, +120] |
| 10 | Imagining matters | **HOLDS** | `+6.5` [+4.9, +8.3], the largest gain after watching and putting together |

## What this says for the way down

1. **The mind needs three things above all: copy, put together, imagine.** In `mind_core` today copying is weak, putting together is missing (skills are switched off), and imagining goes along chains already lived through. Ways to make small parts better are not on this list.
2. **Nature must have no end.** Everything above rests on that assumption. Whether `world_core` has it is not known, and it can be tested without any mind: put things together at random and see whether ever better ones keep coming.
3. **Living together is the open half, already at the coarse level.** People are together for company, not because they need each other. Solve it here, where a try takes a minute, before building it there, where it takes weeks. See the second round below.

---

# Second round: living together

## What was wrong, and what was added

Measured on development worlds 0-23, one thing at a time:

| Found | So |
|---|---|
| 3 of 4 who came along did so with someone who was not working, and could not see that | One sees what the others are doing |
| People made up their mind once in a whole season | They look around four times in a season, and can change their mind |
| Someone whom others had come along with did not notice | They do |
| Two people who wanted to go with each other ended up as nobody's company | They are a group; chance decides who starts |
| A group could bring 3 to 5 times as much, but takes 3 to 11 people, and fewer get nothing out of it | One imagines that **others would do what one would do in their place**. How far that is true is learned from what then happens |
| "With half the hands it goes a quarter as well" was picked by us | Now drawn at random, like the other 17 numbers |

None of this says whom to go with or what for. All of it is something a mind or a pair of eyes can do in any situation.

**What still holds people back:** they are well fed. What would bring five times as much feels only slightly better to them. That is how a world is in which only food counts, and it was left as it is.

## Claims, written down before the run

Fresh worlds 2000-2059, 600 years, run once. "Clearly" as above.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 11 | People work together *for* something | At least 20% of all work is on things that take several people | Holds, narrowly |
| 12 | It is worth it | A group clearly brings each more than working alone | Holds |
| 13 | Needing each other brings people together | Clearly more work together with than without things that take several | Open |
| 14 | Living together grows along with know-how | Clearly more work on big things, and clearly more people at each, at the end than early on | Holds |
| 15 | It takes a mind that imagines, sees what others do, and talks | Clearly less work on big things without each of the three | Holds |
| 16 | It takes putting oneself in the other's place | The same without "others are like me" | Fails |
| 17 | People follow those who know more | Those come along with clearly know more than others there | Holds |
| 18 | Some become known and are followed for it | One person is followed by clearly more if people know each other than if not | Fails |
| 19 | People come to do different work | Lives clearly less alike than by chance | Holds |
| 20 | Groups have ways of their own | The way of sharing at a place clearly stays its own past 60 years | Fails |
| 21 | The first half still stands | Claims 1, 2, 4 and 10 hold again | Holds |

```bash
cargo run --release -p macro_sketch -- --worlds 60 --first 2000 --years 600 --out sketch2.csv
```

## Result of the second round (fresh worlds 2000-2059, run once on `465739c`)

**In one sentence:** people now work together for a purpose, and they do so because they need each other, but it stays below the mark, and nothing like rules of their own appears.

50 of 60 worlds last 600 years. Ranges are 95%.

| # | Claim | Result | |
|---|---|---|---|
| 11 | At least 20% of work is for something that takes several | **FAILS, narrowly** | 17.7%. Very uneven: half of the worlds are below 14%, 18 of 50 are above 20%, the best is at 65% |
| 12 | It is worth it | **HOLDS** | Each gets 1.18 times as much as alone (`+0.17` [+0.09, +0.26] as a power of e) |
| 13 | Needing each other brings people together | **HOLDS** | 46% of work is done together, 40% where nothing takes several (`+5.8` points [+3.7, +7.8]). Most of being together is still company |
| 14 | Living together grows along with know-how | Holds by the letter, **half of it means it** | 2.5 to 5.4 people at each big thing, and clearly more growth than where know-how stands still (`+1.5` [+0.5, +2.6]). The share of work (11% to 18%) grows just as much where know-how stands still, so that part has another cause |
| 15 | It takes imagining, seeing what others do, and talking | **HOLDS** | 1.9%, 7.8% and 7.0% without them, instead of 17.7% |
| 16 | It takes putting oneself in the other's place | **FAILS** | No difference (`+1.3` points [-1.4, +4.0]) |
| 17 | People follow those who know more | **HOLDS** | `+0.21` [+0.16, +0.26] |
| 18 | Some become known and are followed for it | Holds by the letter, **tiny** | `+0.016` [+0.005, +0.029] |
| 19 | People come to do different work | Holds by the letter, **but says little** | It is the same in every comparison, also where nobody can watch or needs anybody. So it is personal habit and not a division of work |
| 20 | Groups have ways of their own | **FAILS** | `+0.008` [-0.002, +0.016] |
| 21 | The first half still stands | **HOLDS** | Claims 1, 2, 4 and 10 hold again. 46 of 60 worlds still snowball at the end |

Also seen: **knowing each other matters** for work on big things (11.7% without, `+7.4` points [+5.1, +9.8]), which was not the case for know-how. Feelings again make no difference to it. Things that outlast people even make know-how *less* deep here (`-1.6` steps [-2.8, -0.7]), for reasons not looked into.

## What both rounds say for the way down

| A real mind needs | It does not need, as far as this model can tell |
|---|---|
| To copy | To imagine that others think alike |
| To put things together | Things left behind by the dead |
| To imagine what a deed would bring | |
| To see what others are doing | |
| To say what one is up to | |
| To know people apart | |

**Still open at this level:** rules of their own. Sharing is the only thing here that could become one, and it does not. There is also little to want: once fed, people have no use for more.

---

# Third round: customs

**Question:** do people make customs of their own, if they have more to want than food? (Round 1 of 2)

## What was added

Good and bad years. Things that can be made, kept, given and taken. Ease, worry, being valued, and care for grown children. A mind for which the same deed can feel different in different situations. The full list is in [GIVEN.md](GIVEN.md). Exchange, punishing, lending and helping the hungry are not given.

## How we look for a custom

`customs.rs`. It is a way of acting in a situation that passes all of this:

1. **Theirs, and it outlives them.** Places differ in it more than if their people were shuffled, and in the same way as ninety years before. The difference is at least 10 points both times.
2. **People carry it.** Long before the end the world is split: the same people, land, know-how and things. In four copies life goes on, in four others everybody forgets once how deeds and people have felt. What comes from circumstances comes back. What people carry stays away.
3. **Not the land's.** When the same land is settled again with other luck, it is not there in the same places.

Two looks at what chance alone would find: shuffled lives, and copies compared with copies in which nobody forgot (false alarms).

## What development showed (worlds 0-23)

| Found | So |
|---|---|
| The first version of check 2 "found" customs in 6 of 12 worlds in which minds cannot even tell situations apart | It was replaced by the split above |
| No customs at all. So we **planted** some by hand, such as hitting back: followed by 79% of people, gone after 30 years | Nobody could grow up into a custom: a child saw one person do one thing in a whole season |
| If they see ten deeds in a season, a planted custom lasts about 80 years, longer than its people. But it spreads everywhere, because people move a lot | How much one sees, and how hard it is to leave, had been picked by us. Both are random in every world now |

Nothing was changed after that, although only 2 of 24 worlds then had a custom, with 1 false alarm.

## Claims, written down before the run

Fresh worlds 3000-3059, 600 years, run once.

| # | Claim | Holds when | We expect |
|---|---|---|---|
| 1 | People make customs | At least one custom in at least a quarter of the worlds, and clearly in more worlds than chance finds one | **Fails** |
| 2 | They need more to want | Clearly fewer worlds with a custom without `MoreToWant` | **Fails** |
| 3 | The first half still stands | Know-how still snowballs at the end in at least half of the worlds | Holds |

```bash
cargo run --release -p macro_sketch -- --worlds 60 --first 3000 --years 600 --only Nothing,MoreToWant,PickingUpHabits --out sketch3.csv
cargo run --release -p macro_sketch -- --tell 3      # the history of one world, to read
```

## Result of the third round (fresh worlds 3000-3059, run once on `c37967a`)

**In one sentence:** people do make customs of their own and hand them on to their children, but in fewer worlds than the mark asked for, and not because they want more.

| # | Claim | Result | |
|---|---|---|---|
| 1 | People make customs | **FAILS, narrowly** | 13 of 60 worlds; the mark was 15. It is clearly more than chance finds (`+10` points [+2, +18]), and **0 of 60** if people do not pick up each other's habits (`+22` points [+12, +32]) |
| 2 | They need more to want | **FAILS** | 12 of 60 without. The new wants even cost know-how: 8 steps deep instead of 11 |
| 3 | The first half still stands | **HOLDS** | 35 of 60 worlds still snowball at the end. Fewer worlds last than before (42 of 60), because there are bad years now |

**How sure is it?** The look at false alarms also finds something in 7 worlds. So some of the 13 may be chance, and no single custom is certain. That there are any is: none of 60 worlds has one when habits are not handed on.

**Are they about a situation, or does a place always do this?** Looked at afterwards: mostly about the situation. Some of them, in the last thirty years of their world:

| World | What people do there | There | Elsewhere | Same place, when nothing happened |
|---|---|---|---|---|
| 3046 | Seeing a robbery, go along with **the one who was robbed** | 12% | 1% | never |
| 3002, 3023 | Seeing a robbery, go along with **the robber** | 26%, 20% | 0%, 1% | never |
| 3036 | Given something, give something to someone | 29% | 1% | 17% |
| 3037 | Seeing a robbery, go and try something new | 82% | 0% | 2% |
| 3010 | Seeing a robbery, make a thing | 93% | 0% | 67% |

"Elsewhere" is the place in the same world where it is done least.

**What made the difference** was not wanting more, but two things about the mind: telling situations apart, and growing up among people whose deeds one sees. Before those, customs could not exist at all.

**No second round.** The question is answered: they make customs, seldom. Giving them a wish to be like the others would surely bring more, but then the customs would be less their own.

## What turned out differently with real minds

| In the rough model | With one real mind in simple worlds |
|---|---|
| They work together when they need each other | They do, but mostly because they are born to go along with others. In the rough model coming along was a deed of its own and a host shared out the food, which hid that helping did not pay the one who helps |
| Picking up habits gives customs in 13 of 60 worlds | The same ability gives a lot of working together, but customs in only 2 of 60, no more than chance |

