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

## Dimensions

All dimensions are constants, listed in [10-tuning-values.md](./10-tuning-values.md). The table below describes what each one does rather than fixing it.

| Constant | Effect when increased |
| --- | --- |
| Cells per edge | More room, so a run lasts more rounds, and finer structure in every plane |
| Cell size | Bigger openings and bigger blocks; the cube gets physically larger |
| Seed core | More material at the start, so the first rounds already have something to hit, and a shorter run |

Two derived numbers matter more than the raw dimensions: how many planes a run
has room for, and how many blocks the cube holds when it is full.

## The grid

- The field sits on a grid filling the cube: cell to cell on every axis.
- Every axis has the same number of cells, so the grid is a cube too.
- A cell is either empty, or holds one block, or holds one device.
- The field starts as a small seed core in the middle of the cube and grows
  outward, one plane at a time, onto one of the six faces of the box it
  currently occupies.
- The field's own box is the measure of the run: when all six of its faces have
  reached the cube's wall, there is nowhere left to grow.

### Growth

- At the end of a round, the field grows onto one of the faces of its own box
  that still has room. The face is picked at random.
- A face that has already reached the cube's wall is never picked.
- A new plane covers the whole cross-section of the field at that face. It is
  never a solid wall: it always arrives with holes.
- The field never grows in a direction it has already filled, and it never
  shrinks.

## Holding the cube

- The cube is a real object in the play space, at arm's length in front of the
  player.
- Squeezing a hand while it is on the cube takes hold of it. The cube then moves
  and turns exactly as the hand does: the hold is a rigid attachment, not a
  grab point with a spring.
- Opening the hand lets go, and the cube stays where it was left.
- The cube can be pulled closer, pushed away, or turned to face any of its six
  faces at the player.
- The desktop stand-in turns the cube with the middle mouse button and puts it
  back in front of the player with `R`.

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
- Blocks and devices float on the grid. Nothing falls, nothing settles.
- The ball is the only thing that moves, and it moves in straight lines.

## What the player can see

- All six faces are drawn the same way: glass with a frame and a few ribs, so the
  field inside is readable from any angle.
- The window is drawn differently: its frame goes bright and its ribs stand
  aside, so which face is open is legible at a glance.
- The cubes inside are drawn at nearly a full cell, so the field reads as a
  lattice of cubes and the holes in it read as holes.

## Cameras

There is no camera control. The room is seen from wherever the player's head is,
and that is the only view of it in the game.
