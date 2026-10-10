# 04 Room and Grid

## The room is a cube

- The room is a cube. Width, height and depth are the same number, and that is
  the first thing the player can see about it.
- It is a sealed box of gravity-free space with exactly one open face.
- The player holds it. It sits in the play space at chest height, out in front
  of the player, and either hand can take hold of it, move it and turn it.
- Nothing in the room is scenery. There is no floor marking, no wall texture and
  no furniture: the cube contains the field and nothing else.

The cube is the game board, its own container, and the object the player
manipulates. Its surfaces are what turn a straight line into a repeating path,
and they are what make a bad shot merely inefficient rather than wasted.

## Two layers

The room has two layers, and the difference between them is the whole of this
section.

- The **inner room** is the box the field grows in. It is the room the game has
  always had: 10 cells on an edge.
- The **outer layer** is one cell thick and runs around all six faces of the
  inner room. The field never grows into it, ever: the outermost cell of the
  room stays empty on every axis for the whole run.
- The room is the two layers together, so it is 12 cells on an edge.

What the two layers do:

- **The field's own wall is not a surface.** A ball crosses the boundary of the
  inner room exactly as it crosses any other empty cell face. Nothing about the
  field's shape turns a ball around; only blocks and the room's own six faces
  do.
- **The ball's room is the whole cube.** It bounces off the room's faces, one
  clear cell outside the furthest the field can ever reach.
- **The end of a run still has flight room in it.** When the field has filled
  the inner room, there is a full layer of empty room in front of every one of
  its faces, and a ball can fly all the way around the outside of the field in
  it. The last rounds are played in the layer, not squeezed between the field
  and the wall.
- **The layer is one cell thick, and that is a real opening.** A ball that fits
  in a cell travels along the layer; a ball wider than a cell needs a gap two
  cells wide and so cannot use it. See
  [08-balls-and-the-magazine.md](./08-balls-and-the-magazine.md).

The field's dimensions — and so how much room a run has before the field fills
it — are unchanged by the outer layer: it is room for the ball, not room for the
field.

## Dimensions

All dimensions are constants, listed in [10-tuning-values.md](./10-tuning-values.md). The table below describes what each one does rather than fixing it.

| Constant | Effect when increased |
| --- | --- |
| Inner room, cells per edge | More room, so a run lasts more rounds, and finer structure in every plane |
| Cell size | Bigger openings and bigger blocks; the cube gets physically larger |
| Outer layer | A thicker clear layer for the ball to fly in, and a physically larger cube |
| Seed core | More material at the start, so the first rounds already have something to hit, and a shorter run |

Two derived numbers matter more than the raw dimensions: how many planes the
room holds in one filling, and how many blocks it holds when that filling is
complete.

## The grid

- The field sits on a grid filling the inner room: cell to cell on every axis.
- Every axis has the same number of cells, so the inner room is a cube too.
- A cell is either empty, or holds one block, or holds one device.
- The field starts as a small seed core in the middle of the inner room and grows
  outward, one plane at a time, onto one of the six faces of the box it
  currently occupies.
- The field's own box is the measure of the run: it is the tight box around the
  material still standing, so its middle can be hollow, and the run ends at the
  growth that finds all six of its faces at the inner room's wall with material
  still in them and no empty plane left inside it. The ending is measured at the
  growth, not the moment the box filled up: the player keeps the round after a
  full cube and can open it again by shooting it.

### Growth

- The box is re-derived from the material still standing before every growth, so
  it is the tight hull of that material: a face the player has cleared is room
  again, and a slice the player has drilled right through leaves an empty plane
  inside the box.
- At the end of a round the field grows into the first room it finds. An empty
  plane inside the box comes first: the field heals the hole rather than
  spreading any further. The scan runs along all three axes, so a slice cleared
  in any direction is found.
- Only when the box holds no empty plane does the field grow onto one of the
  faces that still has room. The face is picked at random, and it is never the
  face the shot came in through for any reason of its own.
- A face is out of room when its outer plane is against the inner room's wall
  and still holds something: nothing can be grown beyond the wall, and nothing
  is ever grown on top of a block or a device.
- A growth that has nowhere to go is the end of the run: the field has filled
  its own room, and the run is over. A growth that succeeds never ends the run,
  however full it leaves the cube — the player shoots next, and a face or a gap
  they open is room the field grows into the round after.
- The field never grows into the outer layer, so the room's own wall is a wall
  the field never touches.
- A new plane covers the whole cross-section of the box, wherever it lands: it
  never reaches past the box, so a plane filled inside is never a whole
  room-width plane. It is never a solid wall either — it always arrives with
  holes.
- The field's box shrinks only where the player has cleared it: the field itself
  never pulls back on its own.

## Holding the cube

- The cube is a real object in the play space, at arm's length in front of the
  player.
- Squeezing a hand takes hold of it, wherever that hand is: the hold is
  **remote**, so the player never has to touch the cube. The cube is drawn, not
  felt — a hand has nothing to land on — so a requirement to touch it would ask
  the player to judge a distance they cannot sense. A squeeze is the one way to
  mean "take the cube", so it takes it.
- The cube then moves and turns exactly as the hand does: the hold is a rigid
  attachment, not a grab point with a spring. What it keeps is the offset the
  hand took it with, wherever it was taken from.
- Turning the cube turns the player around it: the room stays in its own space,
  which is the physics world's own space, and the player's rig wears the inverse
  of the cube's pose. A ball in flight therefore stays exactly where it was in
  the room however the room is held — nothing is thrown about by the turn.
- Opening the hand lets go, and the cube stays where it was left.
- The cube can be pulled closer, pushed away, or turned to face any of its six
  faces at the player.
- The two thumbsticks work the room as well, so it can be placed without a
  squeeze. The **left stick turns it**: it spins about its own middle where it
  stands, and its near face goes the way the stick is pushed — right swings it
  right, up tips it up. The **right stick moves it** across
  the player's view: forward pushes it away, back pulls it closer, and sideways
  slides it left or right along the way the player faces. A hand that is holding
  the room is the control while it holds, so the sticks are read only when no
  hand has it.
- The desktop stand-in turns the cube with the middle mouse button and puts it
  back in front of the player with `R`; in a headset the left controller's `Y`
  does the same, so a room the player has lost is one press from being back
  where they can reach it. Resetting puts the room in front of the player's own
  head — out past the eye and below it, turned to meet them — rather than back
  at the play space's origin, because a headset recentre resets the play space's
  base and leaves the player wherever they are standing in it.

Turning the cube is the whole of "choosing the way in". The player is not
turning the world: they are turning a box in their hands, and the gun's aim
line follows into it.

### Why turning it matters

- The window is the face the next shot enters by, so pointing a different face
  at the gun points the shot at a different part of the field.
- Planes arrive wherever there is room, so every face of the cube thickens at
  its own pace, and no single approach stays clean for long.
- The player is never told which face grew: reading the cube through the window
  is part of the round.

## Inside the cube

- The five closed faces are mirrors; the window is open, both ways.
- The outermost cell of the room is always clear, on every axis, so the field
  stands one cell inside the room's faces at its widest and further in than that
  for most of a run.
- Blocks and devices float on the grid of the inner room. Nothing falls, nothing
  settles.
- The ball is the only thing that moves, and it moves in straight lines.

## What the player can see

- All six faces are drawn the same way: glass with a frame and a few ribs, so the
  field inside is readable from any angle.
- The window is drawn differently: its frame goes bright and its ribs stand
  aside, so which face is open is legible at a glance.
- A face of the inner room the field's box has reached is drawn red on the
  inside. The sheet is one cell in from the glass, where the field stops, so the
  player can see which of the room's six walls the field has grown up against —
  and how few are left — without counting the planes. See
  [06-feedback.md](./06-feedback.md).
- The cubes inside are drawn at nearly a full cell, so the field reads as a
  lattice of cubes and the holes in it read as holes.

## Cameras

There is no camera control. The room is seen from wherever the player's head is,
and that is the only view of it in the game.
