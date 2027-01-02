# GIVEN.md: what we gave, and what they made

> The real score of this project is the second list. A test checks that nothing is given in the rough model without standing in the first.

## What they made themselves

| What | Where | How sure |
|---|---|---|
| **Customs of a place**, handed on past the death of all who began them. In one world people go along with whoever was robbed, in two others with the robber; in one, whoever is given something gives something to someone | Rough model, 13 of 60 fresh worlds (`SKETCH.md`, third round) | That there are customs: sure, as there are none in the same 60 worlds if habits are not picked up. Each single one: not sure, up to 7 of the 13 worlds may be chance |

We gave the ability to pick up habits from others. Which habits, and where, is theirs. **In the detailed world: nothing yet.**

Something gets here only if all three hold, in worlds that were not used for building:

1. **It is theirs:** places differ in it more than if their people were shuffled.
2. **It outlives them:** it is still there when all who began it are dead.
3. **It is not ours and not nature's:** it is gone when people cannot learn from each other, and when the same land is settled again with other luck, a different one appears.

Know-how that builds up over generations is not listed here: we gave the ability to copy and to put things together, and nature holds the results.

## What we gave, in the rough model

Names in `code` are the ones in `crates/macro_sketch`.

### Nature
Places with different materials, land that feeds only so many, two things put together always giving the same third (`PuttingTogether`), things that take many hands (`HeavyThings`), things left lying around (`LastingThings`), good and bad years (`BadYears`), things that can be made, kept, given and taken, and that wear out.

### Body
Food, danger, age, death, children who have to be fed. Nobody can hold more than four things.

### What one can do with a season
`WORK`, `COME_ALONG`, `TRY`, `WATCH`, `TAKE`, `GIVE`, `MOVE`, `MAKE`

`TAKE` and `GIVE` are about food or a thing, whichever it happens to be.

### Feelings (`Feelings`)
Only how strongly they are felt, and that is inherited (`InheritedNature`): `curiosity`, `company`, `care`, `resentment`. More to want than food (`MoreToWant`): `ease` from the things one has, `worry` about seasons as lean as one remembers, being `valued` (how others have dealt with one of late), and care for one's children also when they are grown. Also inherited: how fast one learns (`learning`) and how fickle one is (`whim`).

### Mind
| Ability | |
|---|---|
| `Watching` | Takes over what others do, with mistakes |
| `ThinkingAhead` | Imagines how much food a deed would bring |
| `SeeingGatherings` | Sees who is with whom and what they are doing |
| `LookingAgain` | Looks around several times in a season |
| `Talking` | Can say what one is up to |
| `OthersLikeMe` | Imagines that others would do the same. **Makes no difference so far** |
| `KnownFaces` | Knows people apart and remembers how dealing with them felt |
| `Situations` | The same deed can feel different after being given something, being robbed, or seeing that, and when hungry; and by who it is done to: whoever did it, whoever it was done to, someone hungry, or anybody |
| `PickingUpHabits` | Sees others do things, from birth on. How they feel about it rubs off, with mistakes |

### Also given, and easily forgotten
- Whoever others come along with decides how much to keep, out of four choices.
- Everybody has a place, and sees only people there.
- What counts as a situation, and that one tells these eight apart.
- That what others feel about a deed can be seen.
- Parents feed their children without choosing to.

## What we gave, in the simple worlds

`crates/env_v2/src/simple_land.rs` and `crates/mind_core/src/one.rs`. A test checks this list too.

### Nature
- Six places in a ring, and six things that are there by nature: one or two feed a little as they are, one has to be opened first, one holds much and opens only when several people work on it in the same moment, two are only good for something else. Which is which, and how they look, differs in every world. So do 17 other numbers.
- Two things put together always give the same third, or do not hold. Some of what is made stays in its place and helps with whatever is put to it. Some takes several people to finish. There is no last step.
- What is made stays until it wears out. Anybody can use it. Natural things are not evicted or hidden by made clutter; durable crafted things stay visible next (up to 6 of 14 seen).
- Who has free hands on a thing when it opens has some of what comes out in them; who holds a helpful tool gets an immediate bite from what remains. The rest falls on the ground, for anybody.
- Denser food nourishes more per mouthful. An optional `--ideal` world mode draws cleaner cooperation/crafting ranges (longer-lasting durable stations, plentiful raw crafting materials with positive tool/station potential, and stations that turn raw materials into food without losing usefulness) while still shuffling every verb ID, feature index, look, and combination per world.
- Look-alikes tend to be good for the same. How much, differs.

### What a body can do
`REST`, `PICK_UP`, `PUT_DOWN`, `USE_ON_SELF`, `PUT_TOGETHER`, `WORK_ON`, `GO`, `SHOW`

Giving and taking from someone are **not** given: one can pick up what another holds, and the stronger gets it, and one can put something into another's free hands. Everybody holds one thing at most.

### Body
Hunger, tiredness, hurt, age, death. Going on without strength wears the body out. Babies are carried and fed by their mother's body. A child is born to whoever is well fed and not alone.

### Feelings
Getting better or worse oneself. `company`, `care` for how one's children are doing, `resentment` when somebody took something. Only how strongly they are felt, and that is inherited.

### Mind
One memory: how things were, what was done to what, how it felt, what one could do next. Born empty.

| Ability | |
|---|---|
| `copying` | What is seen in others is remembered as if one had been in their place |
| `telling` | Who shows something shows one of their own memories, one that stands out to them. Showing is a deed like any other |
| `imagining` | Goes over old memories again with what one knows by now |
| `following` | What one sees somebody do right now draws one while unfamiliar (fading to zero as one's own experience grows), and what one has mostly seen people do in moments like this draws one gently, whatever comes of it. How strongly differs by world, and is inherited |
| `knowing_who` | Who it was (for people and places, not inanimate objects) is part of a memory. So is whether someone did one harm or good of late |

Inherited as strengths: `curiosity` (fades on deeds whose outcomes never vary), `whim`, `patience` (how much later moments count), `learning`, `likeness` (how alike things must be to count as the same), `watching` (how many people one keeps an eye on).

### Also given, and easily forgotten
- Each moment happens in two beats: everyone provisionally begins, looks around again seeing what others have begun, then decides.
- One sees what others do, to what, and how well they look.
- One notices how many others are busy with the same thing, and who is just beginning with something.
- One puts oneself in another's place: what they hold is felt like what one holds oneself.
- A head holds 32 lived memories and 32 seen/told memories of each deed. The five most like this moment come to mind from each pool (own experience weighs twice as much as seen/told, and similarity ignores where a memory came from). Each memory keeps up to four distinct follow-up deeds. And a deed is judged by how the next four moments go and how life looks from there.
- How tiring moving to another place (`GO`) is differs in every world.
- The first 40 people come as grown-ups who know nothing, at peace and well fed.
