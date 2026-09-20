# 05 Difficulty and Scoring

## There is no win

The field never recedes and the cube always fills. The run ends one way only:
the field has reached every one of the cube's walls. Everything below is about
how much the player got out of the cube before that happened.

## The pressure model

Three things decide a run, and all three are visible in the cube.

**Room.** The cube holds a fixed number of cells. Every round adds one plane to
it, and there is no way to make it smaller. The run is a budget of volleys and
the player can see how much of the budget is left by looking at how much of the
cube the field already fills.

**Magazine.** The player starts with one ball and grows by one for every ball
pickup they strike. The later rounds of a run are fought with a stream, which is
the only power the player ever gains.

**The hit point curve.** Each generated plane is tougher than the last, so the
cost of opening a line through the newest material rises every round while
damage per impact stays at one.

Put together: the player's damage per round climbs through the run because the
magazine climbs, while the material climbs too. The run ends on schedule, and
what varies is how much material came out of the cube on the way.

## The two curves

| | Grows by | Cap |
| --- | --- | --- |
| **Player power** | One ball per ball pickup struck, live from the next round | None |
| **Field pressure** | Hit points per block in each new plane, and the cube filling up | The cube's own size |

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
| **Cut blocks** | Swapping full cubes for cut cubes changes a plane more than adding hit points does |
| **Run length** | Cells per edge, against the size of the seed core. This is the length of the whole run |
| **Cell size** | Larger cells mean larger openings: a coarser, more forgiving cube |

Discipline: **difficulty should change the shape of the problem, not just the
size of the numbers.** A plane with twice the hit points plays the same as the
last one but slower. A plane with different holes plays differently.

## Spike planes

Every sixth plane is a spike plane: the same material an octave down, with
double the hit points.

- They give the run a tempo instead of a smooth slide into the end.
- They are visible through the cube as soon as they arrive, by the shade and
  density of the material.
- A player who remembers where they arrived can plan around them, which is one
  more reason to look at the cube before firing.

## Escalation schedule

| Planes | Introduces | Design goal |
| --- | --- | --- |
| 1–4 | A solid core, generous holes | Teach that a ball in a one-window box comes back out of the window |
| 5–8 | The guaranteed pickup, the first laser, the first spike plane | Teach that the pickup is the thing worth routing for |
| 9–15 | Scramblers, tighter planes, cut cubes | Teach that the field contains things that are not blocks |
| 16+ | Everything at once, on a nearly full cube | The player has to route the whole volley rather than pick one line |

### Introducing something new

The first time a type or device appears in a run, give it its own beat: it
arrives alone in front of the field, stops, and plays its own signature sound
before joining it.

No tutorial text and no popup. The player hears something new, looks at it, and
will usually spend the next volley testing it.

A spike plane gets the same treatment, at a larger scale. It is the game's only
scheduled event and should feel like one.

The ball pickup never gets a beat: it arrives in every plane, so it is not a new
type by the second round and it never will be.

## Losing

The last plane there was room for arrives, every face of the field has reached
the cube's wall, and the run ends immediately.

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
