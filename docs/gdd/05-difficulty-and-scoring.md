# 05 Difficulty and Scoring

## There is no win

The field only gives back what the player clears, and it is always growing into
whatever is left. The run ends one way only: every face of the field's box has
reached the inner room's wall with material still standing in it, so there is
nowhere left to grow. Everything below is about how long the player can put
that off, and how much they got out of the cube before it happened.

## The pressure model

Three things decide a run, and all three are visible in the cube.

**Room.** The inner room holds a fixed number of cells. Every round adds one
plane to it, and the only way to make the field smaller is to clear one of its
outer planes: the box then pulls in on that face and the field has somewhere to
grow again. There is no round limit — 24 planes is what one filling of the room
costs, not a budget the player is given. What runs out is room, and the player
can see how much of it is left by looking at how far the field has spread.

The outer layer is not part of that budget. It is one clear cell around the
field that the field never grows into, so the ball keeps its flight room even
when the field has spread as far as the inner room allows: the run gets denser,
not tighter.

**Magazine.** The player starts with one ball and grows by one for every ball
pickup they strike. The later rounds of a run are fought with a stream, which is
the only power the player ever gains.

**The hit point curve.** Each generated plane is tougher than the last, so the
cost of opening a line through the newest material rises every round while
damage per impact stays at one.

Put together: the player's damage per round climbs through the run because the
magazine climbs, while the blocks in every new plane arrive one hit point
tougher than the plane before. The field fills its own room whether the player
is ready or not, and what varies is how much material came out of it on the way
— and whether the player cleared fast enough to keep a face open and play on.

## The two curves

| | Grows by | Cap |
| --- | --- | --- |
| **Player power** | One ball per ball pickup struck, live from the next round | None |
| **Field pressure** | Hit points per block in each new plane (one more every plane), and the field filling its own room | The inner room's own size, until the player clears a face and buys room back |

Damage per impact never increases. Ball count is the only power the player ever
gains, and this is deliberate: it keeps the arithmetic of the game to one
number.

The player's side of the contest is not only ball count. It is also aim, which
is what decides whether the stream reaches the pickup in the newest plane or
spends itself on the outside wall of the field.

## Where the difficulty lives

Use these in order. The first two are the interesting ones; the rest are
emergency levers.

| Knob | Notes |
| --- | --- |
| **Plane density** | The most interesting dial. A denser plane is harder not because of hit points but because fewer lines pass through it |
| **Plane hit point curve** | The spine of the difficulty; it should not be tuned away |
| **Room size** | Cells per edge, against the size of the seed core. This is how much room the field can take before the player has to start clearing it back |
| **Cell size** | Larger cells mean larger openings: a coarser, more forgiving cube |

Discipline: **difficulty should change the shape of the problem, not just the
size of the numbers.** A plane with twice the hit points plays the same as the
last one but slower. A plane with different holes plays differently.

## Escalation schedule

| Planes | Introduces | Design goal |
| --- | --- | --- |
| 1–4 | A solid core, generous holes | Teach that a ball in a one-window box comes back out of the window |
| 5–8 | The guaranteed pickup, the first laser | Teach that the pickup is the thing worth routing for |
| 9–15 | Scramblers, tighter planes | Teach that the field contains things that are not blocks |
| 16+ | Everything at once, on material that is now very hard | The player has to route the whole volley rather than pick one line, and start clearing faces back to keep a way in |

## Losing

The last plane there was room for arrives, every face of the field's box is
against the inner room's wall with material still standing in it, no empty
plane is left inside it, and the run ends immediately. One clear layer of the
room is left outside the field: it is the ball's, and no plane is ever added to
it.

This is not a fixed number of rounds. A player who clears a whole outer plane of
a face before the box closes on it has that face to grow into again, and can
hold the end off indefinitely.

- No continue, no revive, no second chance.
- The loss is shown as the cube stopping, not as a punishment. The light drops,
  the sound cuts, and the summary appears.
- The summary leads with the score, then the rounds played and the biggest
  single-round damage. The player should leave with a measurement, not a
  verdict.
- Time from loss to the start of a new run: under three seconds.

## Scoring

Score exists to compare runs. It buys nothing.

| Source | Weight |
| --- | --- |
| Damage dealt | Base: 1 point per hit point |
| Blocks destroyed | 5 points each, on top of the damage |
| Lasers triggered | 50 points each |
| Rounds played | 100 points each |

Two comparisons should be available: total score, and damage dealt in a single
round. The second is the one experienced players will chase, because it is the
one number that says whether the volley was any good.
