# 03 Blocks and Devices

The grid holds two kinds of things: **blocks**, which can be destroyed, and
**devices**, which cannot.

Nothing on the grid has gravity. Blocks and devices do not fall, do not stack
and do not settle. They stand where the generator put them and never move again.

## Blocks

Every block is a cube standing in one cell: it fills the cell exactly and
collides as that same cube, every face is flat and aligned with the grid, and a
ball reflects off it like a mirror, off the face it struck.

There is one block shape, and it never varies. Nothing in the field is
irregular, so the player never has to work out what a block will do to a shot
from its outline: a shot that meets a block comes back the way a mirror says it
will. A block differs from another block only in **hit points**, and every block
in the cube is the same material.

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
- **The ramp holds its ends.** One hit point is the bottom of it and 99 is the
  top.
- **Size does not change.** Every block fills its cell whatever state it is in:
  nothing in the cube is drawn at two sizes, so a block is read by its colour
  and the sound it makes, and never by how big it looks.
- **Every block wears its hit points as a number.** The number is exact, and it
  is the read the colour cannot give: the colour says how far along a block is
  at a glance and guides the choice of line, the number says how much of it is
  left.
- **The number is always exact.** The field never creates a block above 99 hit
  points, so the two-digit page can state every value a block can wear.
- **The three faces the player can see wear the number.** A block is a solid
  cube, so exactly one face per axis is on the player's side, and all three of
  them carry the number. Which three they are changes as the player moves around
  the block; a face pointing away is behind its own block, so a number worn
  there would only be drawn to be hidden.
- **A face nothing can read wears no number.** A face the player is looking
  along is a line, and a face with a neighbouring block against it has no space
  outside it for a number.
- **Only exposed block faces are drawn.** The whole field is one mesh, and a
  face touching another settled block is omitted along with its triangles.
  Blocks meet exactly at the cell boundary, leaving no seam through which to see
  a buried face. A fully enclosed block therefore contributes no geometry, but
  it is still there — the ball bounces off it, the run counts it, and the
  container is as full as it looks. Growing blocks keep their facing faces
  until they meet.
- **Every exposed face wears a dark edge.** A 1.5 mm darker-coloured perimeter
  stays in the same merged mesh, so two touching blocks of the same colour still
  read as two cells. It occupies the outer edge of the face rather than adding
  a separate outline draw or changing the cube's size.
- **A number never lies on its side.** The container is turned in the player's hands,
  so a number cannot simply be pasted into the container's own frame: it is set in
  the face it belongs to and rolled about that face's normal until its up is
  the player's up, whatever the container is doing.
- **Material** is what the impact sounds like. Every block is the same material,
  so every hit is one voice: no two hits land on exactly the same pitch, and a
  shot's run of impacts rises as a phrase, which is what tells the player how a
  volley is going with no need to look.

### The hit point curve

A block's hit points come from the ordinal of the round it was scattered in: the
round's own number, in hit points. The seed core is round 1, and every round
after it scatters its blocks one hit point tougher than the round before, until
the curve reaches 99.

| Round | Hit points |
| --- | --- |
| 1 (the seed core) | 1 |
| 2 | 2 |
| 3 | 3 |
| 6 | 6 |
| 24 | 24 |
| 98 | 98 |
| 99 and later | 99 |

Two consequences the design depends on:

- The oldest material in the cube is the cheapest, so a shot that reaches deep
  is worth more than one that grazes the newest blocks.
- The curve levels off at 99, so every block generated from the 99th batch on
  is maximally tough and the run cannot grow into damage values the number page
  cannot show.

The hit-point curve is shared by both modes. An arcade run has no round limit
after the cap and goes on as long as the container has an empty cell, with every new
block at 99 hit points. Endless also keeps generating at 99 hit points, though
its 900-cell gate eventually stops new material.

### Reading the field

The player reads a three-dimensional lattice through one open face at a time.
One cue has to work at a glance:

- **Hit points** — carried by the colour, which walks down its ramp toward
  green as a block is worn, and stated exactly by the number on the face: heavy
  material reads red and purple, a struck block steps back down the ramp and
  its number counts down with it.

When scanning the field, the player is looking for **gaps**, not targets. Gaps
are where a shot can travel. Blocks are what a shot has to pass through to reach
the next gap.

## Devices

Devices are hit by balls like blocks are, but they cannot be destroyed. They stay
where they were generated.

A device has no volume: a ball flying into one passes straight through, exactly
as it would through an empty cell. Reaching the device is the whole trigger, and
the shot carries on afterwards along the line the player chose. Devices are
drawn as spheres so they never read as blocks from a distance. A pickup, laser
or scrambler also wears a small continuous sparkle in its own colour, so a
readable device catches the eye without its label or behaviour saying it first.
The sparkle belongs to the device's lifetime: triggering the device does not
restart it, and it is removed only when the device itself leaves the field.

Rules that hold for every device:

- **Nothing bounces off a device.** A device is an event the shot passes
  through, never an obstacle. Walls and blocks are what turn a ball around.
- **Every ball that reaches a laser or a scrambler triggers it**, so one device
  can fire again and again inside a single volley. The magazine is what decides
  how many times. The scrambler is the one exception, and it is one against the
  same ball rather than against the volley: a ball it has just thrown off is
  left alone until it has flown clear of it.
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
  it once per ball, and each firing deals its damage again.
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
  it hit. All firings from one laser on the same frame share that sweep, while
  every hit point the firings actually dealt remains in the sweep's sequence.
- Repeated balls still fire the laser and deal their own damage; combining the
  playback must not combine or discard damage, score flights or impact feedback.
- Every block the beam reaches gets the same impact read as a ball hitting it:
  the block lights up, a white flash pulses around its cell, and it uses the
  same block-impact sound and starts its block-coloured `+1` flying to the
  scoreboard. A block whose last hit point the beam takes also leaves the same
  compact spark burst as a ball breaking it.
- Ball damage and laser damage enter one shared block-hit feedback function, so
  a future hit channel cannot be added to one and forgotten by the other.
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

- Up to one appears per round. Once the run's magazine plus pickups still
  waiting in the container reach 99 total balls, no more are generated.
- It is white, the same colour as the standard ball, and it is the only
  guaranteed pickup in the cube.
- It wears what it gives: a `+1` standing on its own surface, on the side the
  player is looking from and square on to their line of sight, so the ball it
  belongs to can never cover the text and the marker says what the device is
  however the container is being held.
- It continuously gives off a small white-to-clear sparkle. The effect uses the
  same visual language as a block break but starts on a 2.1 cm shell just
  outside the pickup and moves much more slowly, so it reads as alive without
  competing with nearby block destruction. It has no gravity, so the sparkle
  stays visually even around the pickup rather than pooling below it.
- Struck by a ball, it is collected and becomes a dimmed copy of the equipped
  ball model. That recalled-looking copy flies home to the gun and adds **one
  ball to the magazine**.
- The ball that collected it flies straight on through, and the pickup is gone
  by the time the next ball arrives.
- The extra ball is live from the next round.
- It disappears once collected.
- The pickup stays where the scatter put it: it is not consumed by time, and it
  does not move on its own as later rounds fill the container around it.

While the limit has not been reached, the pickup is guaranteed and the player's
power grows at a predictable rate as long as they make the effort to reach it.
It is the most reliable thing in the cube and it should be treated as a real
target, not as a bonus.

### Scrambler

- Struck by a ball, it scatters that ball's direction within a cone around the
  line the ball entered the cube on. The cone's azimuth is the whole circle, so
  the ball can come out turned almost any way it likes.
- The tutorial uses a narrower 45° cone so its demonstration balls stay more
  perpendicular to the face they entered and leave the container promptly.
  Normal runs keep the full 80° cone.
- **Never backwards.** The cone is narrower than a right angle, so the ball
  keeps a share of the travel it came in with: a ball that came in through the
  +X face is travelling -X between the walls, and however the scrambler turns
  it, it is never sent back out of the window it came in by.
- The ball keeps its speed and its window: it still has to find its way out.
- It is the only thing in the game that makes a shot unpredictable, and taking
  it is always the player's own choice.
- **It scrambles every ball that reaches it.** A volley crossing a scrambler is
  scattered ball by ball, so the shot gets less predictable the longer the
  magazine is.
- **It throws a ball off once per clear run** — the scrambler's cooldown,
  measured in flight rather than in seconds. A ball it has just sent somewhere
  new is left alone until it has flown three cells since that scrambler threw
  it. Without the clear run a ball a scramble has sent into a block comes
  straight back into the scrambler's own cell and is sent on again, and again:
  the device the player took for a way *off* a line is what holds the shot, so
  a scrambler walled in by blocks can swallow a ball for good. The run is
  measured in flight, so it is the same three cells for every ball and takes a
  quick ball less time than a slow one.
- **The clear run belongs to the ball, against that one cell.** A ball that has
  flown clear and comes back is thrown off again, and a *second* scrambler
  always throws it off however soon it is reached: two scramblers can stand in
  neighbouring cells, one cell apart, and a shot that threads both is scattered
  twice as it always was.
- A scrambler that scrambled is removed at the end of the round, like a laser
  that fired.
- It wears what it does: three arrows standing up from one base like a trident,
  the middle one straight and the two outer ones leaning out, on the side the
  player is looking from and square on to their line of sight. All three point
  up, because a scramble never sends a ball back out of the window it came in
  by, so the one device that takes control away reads before it is spent.
- Intended use: sweeping a wide part of the cube instead of drilling one line. It
  costs control and buys coverage, because the ball carries on into the field
  rather than being thrown away out of the window.

### Golden mystery ball

- It is a gold sphere reserved for a future random ball or gun reward.
- A scatter has a 0.01% chance to place one, independently of the player's
  laser and scrambler switches.
- A ball that reaches it consumes it and plays the mystery discovery
  placeholder. It grants no content in this build.

### Anti-loop scrambler

The cube has one intervention, and this is it.

- If the ball has not hit anything for a set period, a scrambler is placed
  directly on the ball's path and the ball is scattered — the same cone around
  the same line a scrambler would scatter it into.
- The count only runs while a ball is in the container. The intervention is the
  container's, so a ball still on its way in from a container the player holds far away —
  or one on its way home — is left alone, and there is nothing legal to place
  out there anyway. The count waits with the ball, so it gets the whole period
  once it arrives.
- If it happens again, another one is added. The intervention repeats until the
  ball is moving and hitting again.
- Spawned scramblers behave exactly like any other scrambler.
- The ball the intervention threw off keeps the line it was given: the
  scrambler the cube has just put in its way has already done its work on it, so
  it owes that ball the same clear run any other scrambler does, and the ball
  passes through the cell it was thrown off in.
- Spawned scramblers are removed at the end of the round, whether or not another
  ball reached them. They exist to break a stalled shot, not to become part of
  the field.

The intent is that the game never takes the round away from the player. The shot
always resolves on its own terms; the cube only nudges it when it has genuinely
stopped making progress.

## Round generation

- One scatter is generated per round. The field takes empty cells wherever they
  are: a batch of blocks, plus the round's devices, each dropped into a cell
  picked at random from the inner container's empty cells. In arcade the batch opens
  at eight blocks and doubles every ten rounds, up to 128, so a later round
  crowds the container faster than an early one. In endless it is always 32 blocks.
  A cell that still holds a block or a device is never taken, and a cell the
  player cleared is as free as one that was always empty.
- The blocks are not placed as a structure. They land one at a time in random
  cells, so the container fills as a growing scatter of cubes rather than a wall
  advancing from one side.
- Devices are placed before the blocks, in the same pass: the ball pickup is
  placed whenever another ball still fits below the 99-ball maximum, and lasers
  and scramblers are a find rather than the shape of every round, never more
  than three of the two together. Lasers and scramblers are available from the
  first launch, with no unlock or enable state; the roll alone decides whether
  they appear. Endless uses this same device generation.
- The golden mystery ball has its own rare roll and is not controlled by the
  laser/scrambler switches.
- Arcade scatter always arrives with something in it, even if the container is nearly
  full: a scatter that finds fewer empty cells takes the ones that are left, and
  the round that takes the last one ends the run. Endless scatters nothing once
  the container holds 900 or more blocks and devices; its round still advances.

### What a good round of scatter does

- Leaves a gap somewhere for a line to pass, whatever the player has cleared.
- Puts material where the player has not been looking, so reading the container beats
  remembering where the blocks used to be.
- Places its pickup where it can be reached by threading the field the player
  has already made, not by luck.
