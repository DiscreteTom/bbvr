# 03 Blocks and Devices

The grid holds two kinds of things: **blocks**, which can be destroyed, and
**devices**, which cannot.

Nothing on the grid has gravity. Blocks and devices do not fall, do not stack
and do not settle. They stand where the generator put them and never move again.

## Blocks

Every block is a cube: it fills its cell, every face is flat and aligned with
the grid, and a ball reflects off it like a mirror, off the face it struck.

There is one block shape, and it never varies. Nothing in the field is
irregular, so the player never has to work out what a block will do to a shot
from its outline: a shot that meets a block comes back the way a mirror says it
will. A block differs from another block only in **hit points**.

The one thing that still changes how a block reads is the plane it came from: a
spike plane's material is colder and denser. That is material, not shape, and it
does not change how a ball leaves a block.

### Hit points

- Every block has hit points.
- Every ball impact removes exactly 1 hit point. At zero the block shatters and
  its cell empties.
- Damage is permanent. A worn block stays worn for the rest of the run.
- Hit points are set when a block is generated and never change on their own.

How the player reads hit points:

- **Colour is the first read.** A block's colour says how much material it has
  left, along one ramp over the whole range: green when there is almost
  nothing, through yellow and orange, to red in the middle of the range, then
  crimson, and deep purple at the top.
- **The ramp holds its ends.** One hit point is the bottom of it and a hundred
  is the top: a block with more than a hundred hit points left wears the same
  deep purple as one that has exactly a hundred.
- **Size does not change.** Every block fills its cell whatever state it is in:
  nothing in the cube is drawn at two sizes, so a block is read by its colour
  and the sound it makes, and never by how big it looks.
- **Every block wears its hit points as a number.** The number is exact, and it
  is the read the colour cannot give: the colour says how far along a block is
  at a glance and guides the choice of line, the number says how much of it is
  left.
- **The number is on all six faces.** Whichever face the player is looking
  through, one is facing them, and a face pointing away is behind its own block
  and is not drawn.
- **A number never lies on its side.** The room is turned in the player's hands,
  so a number cannot simply be pasted into the room's own frame: it is set in
  the face it belongs to and rolled about that face's normal until its up is
  the player's up, whatever the room is doing.
- **Material** is what the impact sounds like: four families, one per band of
  generated hit points, so a shot tells the player what it is working on with no
  need to look.
- A spike plane's material is shaded down and cooled, so the plane reads as one
  through the cube, and its impacts sit at a lower register.

### The hit point curve

A block's hit points come from the ordinal of the plane it was generated in:
`1 + (plane − 1) / 6`, with every sixth plane doubled.

| Plane | Hit points | Spike |
| --- | --- | --- |
| 1–5 | 1 | |
| 6 | 2 | yes |
| 7–11 | 2 | |
| 12 | 4 | yes |
| 13–17 | 3 | |
| 18 | 6 | yes |
| 19 and up | 4 | |

Two consequences the design depends on:

- Material is always cheapest in the middle of the cube and most expensive at its
  edges, so a shot that reaches deep is worth more than one that grazes the
  outside.
- Spike planes arrive on a predictable schedule. The player can count them, and
  can see a spike plane through the cube as soon as it lands.

The table has no last row because a run has no last plane: the curve is a
formula, and it goes on for as long as the field has anywhere to grow.

### Reading the field

The player reads a three-dimensional lattice through one open face at a time.
Two cues have to work at a glance:

- **Hit points** — carried by the colour, which walks down its ramp toward
  green as a block is worn, and stated exactly by the number on the face: heavy
  material reads red and purple, a struck block steps back down the ramp and
  its number counts down with it.
- **Spike material** — shaded down and cooled, so a spike plane reads as one
  plane rather than as a patch of ordinary blocks.

When scanning the field, the player is looking for **gaps**, not targets. Gaps
are where a shot can travel. Blocks are what a shot has to pass through to reach
the next gap.

## Devices

Devices are hit by balls like blocks are, but they cannot be destroyed. They stay
where they were generated.

A device has no volume: a ball flying into one passes straight through, exactly
as it would through an empty cell. Reaching the device is the whole trigger, and
the shot carries on afterwards along the line the player chose. Devices are
drawn as spheres so they never read as blocks from a distance.

Rules that hold for every device:

- **Nothing bounces off a device.** A device is an event the shot passes
  through, never an obstacle. Walls and blocks are what turn a ball around.
- **Every ball that reaches a laser or a scrambler triggers it**, so one device
  can fire again and again inside a single volley. The magazine is what decides
  how many times.
- **The ball pickup is the one that settles on the spot.** It is collected by
  the first ball that reaches it and is gone; the rest of the volley flies
  through the empty cell.
- **A laser or a scrambler that was triggered leaves with the round.** At the
  end of the round it is cleared from the field. It is not a trap left behind
  for the rest of the run.
- **A device nothing reached waits.** It does nothing, stays where it is, and is
  still there next round.

### Laser

The payoff device. It is the reason the player studies the field instead of
shooting at whatever is nearest.

- Struck by a ball, a laser fires along one or more grid axes.
- It deals **1 hit point** of damage to every block sitting on the lines it aims
  at.
- **It does not trigger other lasers.** A laser only does what its own lines say.
- **It fires for every ball that reaches it.** A volley crossing a laser fires
  it once per ball, and each shot scores.
- A laser does not stop the ball: the shot passes straight through it and keeps
  going along its own line.
- A laser that fired is removed at the end of that round. A laser that nothing
  reached does nothing, stays where it is, and is still there next round.

Targeting:

- A laser aims at grid lines, not at physical geometry. Every occupied cell on
  its lines loses 1 hit point, regardless of distance and regardless of anything
  in the way.
- It ignores distance and occlusion entirely. What it hits is decided by the
  grid.

| Variant | Lines | Effect |
| --- | --- | --- |
| Line | 1 axis, both ways | Clears a full row, column or corridor |
| Cross | 2 axes, both ways | Clears the row and the column through the laser |
| Full | 3 axes, both ways | Clears every line through the laser in all three directions |

Presentation:

- When a laser fires, a beam sweeps along its lines so the player can see what
  it hit.
- The beam is presentation only. The damage was already decided by the grid.
- The cube's lighting peaks on the firing and falls back as the beam fades.
- A laser wears a bar for each axis it fires along, so the player can read what
  it will do before spending the round's ball on it.

Why the player aims at lasers:

A laser takes 1 hit point across an entire line. It does not clear the cube by
itself. It does something better — it **opens the gaps**. Every block a laser
removes is a cell the ball can now fly through instead of into, and a ball that
keeps flying keeps hitting.

### Ball pickup

- Exactly one appears in every generated plane, without exception.
- It is green, and it is the only green thing in the cube.
- It wears what it gives: a `+1` marker above it, standing upright and always
  turned to face the player, so the marker says what the device is however the
  room is being held.
- Struck by a ball, it is collected, flies to the player, and adds **one ball to
  the magazine**.
- The ball that collected it flies straight on through, and the pickup is gone
  by the time the next ball arrives.
- The extra ball is live from the next round.
- It disappears once collected.
- The pickup is part of the plane it was generated in and stays there: it is not
  consumed by time, and it does not move on its own as the field grows.

Because it is guaranteed, the player's power grows at a predictable rate as long
as they make the effort to reach it. It is the most reliable thing in the cube
and it should be treated as a real target, not as a bonus.

### Scrambler

- Struck by a ball, it randomises that ball's direction.
- It is the only thing in the game that makes a shot unpredictable, and taking
  it is always the player's own choice.
- The new direction is anywhere in the cube. The ball keeps its speed and its
  window: it still has to find its way out.
- **It scrambles every ball that reaches it.** A volley crossing a scrambler is
  scattered ball by ball, so the shot gets less predictable the longer the
  magazine is.
- A scrambler that scrambled is removed at the end of the round, like a laser
  that fired.
- Intended use: sweeping a wide part of the cube instead of drilling one line. It
  costs control and buys coverage.

### Anti-loop scrambler

The cube has one intervention, and this is it.

- If the ball has not hit anything for a set period, a scrambler is placed
  directly on the ball's path and the ball is sent off in a new direction.
- If it happens again, another one is added. The intervention repeats until the
  ball is moving and hitting again.
- Spawned scramblers behave exactly like any other scrambler.
- Spawned scramblers are removed at the end of the round, whether or not another
  ball reached them. They exist to break a stalled shot, not to become part of
  the field.

The intent is that the game never takes the round away from the player. The shot
always resolves on its own terms; the cube only nudges it when it has genuinely
stopped making progress.

## Plane generation

- One plane is generated per round, on any face of the field that still has
  room. The choice is random, so the field spreads as it can rather than burying
  one approach.
- A plane covers the whole cross-section of the field at that face.
- A plane is **never a full wall**. Every plane contains holes, and how large and
  how connected those holes are is the main content of the design.
- A plane is placed with a pattern rather than per-cell randomness, so it always
  reads as a structure rather than as noise.
- Holes must connect. A cavity that no line can enter is wasted content.
- Devices are placed at the same time as the blocks. The ball pickup is
  guaranteed; lasers and scramblers are placed according to their own rates.
- A plane always arrives with at least one block in it.

### What a good plane pattern does

- Gives the player at least one line that passes through the plane without
  touching anything.
- Leaves enough material in it that ignoring it has a cost.
- Places its pickup so that reaching it requires threading, not luck.
