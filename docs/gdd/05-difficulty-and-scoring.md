# 05 Difficulty and Scoring

## Two modes

The game has two ways to play the same core loop.

**Arcade** is the original challenge. Its scatter grows with the round, the
field becomes progressively crowded, and the only loss is the inner container filling
completely. A typical run lasts about ten minutes. Arcade runs produce the
leaderboard and end-of-run summary.

**Endless** has no loss state. Every round scatters exactly 32 blocks plus the
existing pickup and random-device generation. Once the inner container holds 900 or
more blocks and devices, later rounds still complete normally but add no new
content until the player clears enough space. The 1000-cell capacity remains an
engine limit, not an ending.

Everything below describes the arcade pressure model unless a paragraph names
endless explicitly.

## Arcade has no win

The container fills whether the player keeps up or not, and it only gives cells back
when the volley clears them. An arcade run ends one way only: the moment every
cell of the inner container holds a block or a device. Everything below is about how
long the player can put that off, and how much they got out of the cube before
it happened.

## The pressure model

Three things decide a run, and all three are visible in the cube.

**Container.** The inner container holds 1000 cells. Every round scatters a batch of
blocks and some devices into cells that are free, taking every one of them out
of play. The only way to put cells back is to destroy the material standing in
them, and only the cells the volley actually clears come back. What runs out is
container, and the player can see how much is left by looking at how full the cube
is.

The outer layer is not part of that budget. It is one clear cell around the
field that the field never enters, so the ball keeps its flight space even when
the container is nearly full: the run gets denser, not tighter.

**Magazine.** The player starts with one ball and grows by one for every ball
pickup they strike. The later rounds of a run are fought with a stream, which is
the only power the player ever gains.

**The hit point curve.** Each round scatters blocks tougher than the round
before, so the material the player has not cleared keeps getting more expensive
while damage per impact stays at one.

**The growing scatter.** In arcade, the batch a round scatters is not fixed: it
opens at eight blocks and doubles every ten rounds, up to 128. Flat at eight a
round, the container's 1000 cells would be a run of about 125 rounds even for a
player who clears nothing — far longer than the game holds attention. The
doubling brings a passive run down to about 36 rounds and a real one to a few
dozen. The early rounds stay sparse, so the shot is still readable; the crowded
rounds arrive while the player is still playing, not after they have stopped
caring.

**Endless holds the scatter.** Endless does not use the doubling curve. Its
batch is 32 blocks every round, with the same hit-point curve and device rules
as arcade. The field therefore reaches its 900-cell soft ceiling at a steadier
pace, and then stops receiving new blocks or devices. Reaching round 50 in
endless mode unlocks the Dart ball.

Put together: the player's damage per round climbs through the run because the
magazine climbs, while every round adds a batch of blocks — twice the size every
ten rounds — one hit point tougher than the last scatter. The player's damage is
the only thing between the container and full. A volley that clears as many cells as
the scatter fills holds the container where it is; one that clears more buys the run
back; one that clears less watches the free cells run out.

## The two curves

| | Grows by | Cap |
| --- | --- | --- |
| **Player power** | One ball per ball pickup struck, live from the next round | None |
| **Field pressure (arcade)** | A batch of blocks and a few devices a round — the batch doubling every ten rounds from eight toward 128 — one hit point tougher every round | The container's 1000 cells |
| **Field pressure (endless)** | Exactly 32 blocks plus the existing pickup/device generation each round; no new content after the container reaches 900 occupied cells | A 900-cell soft ceiling inside the 1000-cell container |

Damage per impact never increases. Ball count is the only power the player ever
gains, and this is deliberate: it keeps the arithmetic of the game to one
number.

The player's side of the contest is not only ball count. It is also aim, which
is what decides whether the stream reaches the pickup or spends itself on
material that was already standing there.

## Where the difficulty lives

Use these in order. The first two are the interesting ones; the rest are
emergency levers.

| Knob | Notes |
| --- | --- |
| **Scatter size** | The most interesting dial. The base of eight and the doubling every ten rounds together set how many rounds a run has: flat at eight against 1000 cells is a run of about 125 rounds, the doubling makes it a few dozen |
| **Hit point curve** | The spine of the difficulty; it should not be tuned away |
| **Container size** | Cells per edge, against the size of the seed core. This is how much field the container can hold before the player has to start clearing it back |
| **Cell size** | Larger cells mean larger openings: a coarser, more forgiving cube |
| **Devices per round** | How often a laser or a scrambler turns up: more of them is more disruption, not more pressure |

Discipline: **difficulty should change the shape of the problem, not just the
size of the numbers.** The doubling changes the arc of a run — sparse early,
crowded late — rather than just its length. Device frequency changes what a shot
has to route around, not how long the run is.

## Arcade escalation schedule

| Rounds | Introduces | Design goal |
| --- | --- | --- |
| 1–10 | An eight-block spaced core, then eight blocks a round | Teach that a ball in a one-window box comes back out of the window |
| 11–20 | The pickup while it is available, the first laser, a scatter doubled to sixteen | Teach that the pickup is the thing worth routing for |
| 21–30 | Scramblers, thirty-two blocks a round, a container that is visibly filling | Teach that the field contains things that are not blocks, and that clearing is the only way to preserve space |
| 31+ | Sixty-four and then a hundred and twenty-eight blocks a round, on material that is now very hard | The player has to route the whole volley rather than pick one line, and keep the damage ahead of the scatter |

## Losing an arcade run

The scatter takes the last empty cell, the container is full, and the run ends on
that round. One clear layer of the container is left outside the field: it is the
ball's, and nothing is ever placed in it.

This is not a fixed number of rounds. A player who destroys material faster than
the scatter adds it keeps empty cells in the container, and can hold the end off for
as long as their volley keeps clearing what the rounds scatter.

- No continue, no revive, no second chance: the save goes with the run, so a
  container that filled cannot be picked back up.
- The loss is shown as the cube stopping, not as a punishment. Shooting stops,
  the light drops, one failure sound plays while the final board holds, and the
  container then fades out before the summary fades in. The final scatter does
  not leave a growth animation running: no next field will follow it.
- The summary leads with the score, then the rounds played and the biggest
  single-round damage, and sets the run against the player's local leaderboard.
  Steam builds put the global arcade top ten beside it. The player should leave
  with a measurement, not a verdict. The first arcade results screen unlocks the
  Drift ball.
- Time from loss to the start of a new run: under six seconds, including the
  three-second arcade objective.

Endless never enters this loss state. If the 900-cell gate has stopped new
content and the container is still full, the next completed round simply advances
with an empty scatter.

## Scoring

Score exists to compare runs. It buys nothing.

| Source | Weight |
| --- | --- |
| Block hits | 1 point per hit point taken off a block |

This is the only scoring source. A hit scores whether it leaves the block
standing or destroys it; the destroying hit is still one hit and gets no extra
break bonus. A laser scores once for every block its beam hits. Triggering the
laser, collecting a pickup and completing a round do not score.

Two comparisons should be available: total score, and damage dealt in a single
round. The second is the one experienced players will chase, because it is the
one number that says whether the volley was any good.

The run's information is one panel above the container: the round and timer on the
first row, **score** and **smashed blocks** with their round gains on the second,
and the container-fill bar below them. Once the current round has earned a score or
smashed a block, the panel shows both standing totals and their round gains:
`SCORE 100` followed by a separate `+123`, beside `SMASHED 20` followed by a
separate `+8`. When the round ends, the next aiming phase hides the gains and
shows the run totals until that round first earns something. Smashed blocks are
a count for reading the run; they do not award score, so the destroying hit
still scores only one point for the hit point it removed. Controls live in a
separate panel below the container; a refusal temporarily replaces the ammunition
count on the gun.

Each hit point taken off a block makes a small cube in that block's colour at
its cell. The cube tumbles, grows, shrinks as it flies to the run panel, and
releases its point into the displayed score only when it arrives. The one cube
for a destroying hit also releases the smashed-block count, so the panel never
counts a break before its visible shard has landed. Hits that arrive together
therefore count one point at a time rather than making the panel jump ahead of
the feedback. The round boundary waits for every one of those cubes to arrive,
so the field cannot grow and a save cannot be written while the panel is still
receiving the finished round's score. Each arrival gives the score gain and the
run panel's background a short grow-then-settle pulse. A destroying hit also
pulses the smashed-block gain; a hit that only scores leaves it still. The total
labels and the operation panel stay still. The run panel's background expands by
an equal margin on every side rather than by a percentage. A new pulse can
restart at most 30 times per second, so a fast stream of points updates the
numbers without resetting the scale more often than the display can show.

## The arcade leaderboard

The game keeps a leaderboard of the player's own runs: the best finished scores,
high to low. The score history is saved with the profile, so it survives a
restart; Steam builds also carry their own profile between the player's Windows
and Linux installations, while Pico and Quest keep it local.

Steam builds additionally submit finished arcade scores to the global
`BBVR_ArcadeScore` leaderboard and show its top ten beside the local board. The
Steam board is descending, numeric and keep-best per player. Its rows carry the
Steam persona name and score; the local board remains available if Steam is
offline or unavailable.

- It keeps the best 10 scores. Every finished run joins the board in place, and
  the board trims back to 10: a run that does not reach the top 10 falls off, and
  the best of the old ones stays.
- It is shown twice: on the end-of-run summary, beside the run that just
  finished, and from the arcade mode screen, where the player can read it
  between runs. On Steam builds both screens also show the global top ten. It is
  not on the top-level mode-selection screen and endless runs never join either
  board. The arcade-screen view puts the score column on the left and its *back*
  cube in the bottom-right corner, leaving the rest of the panel clear.
- The two comparisons above are the records line; the board is the list of runs
  the records line was set from.
