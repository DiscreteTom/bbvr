# 04 Room and Grid

## The room is a cube

- The room is a cube. Width, height and depth are the same number, and that is
  the first thing the player can see about it.
- It is a sealed box of gravity-free space with exactly one open face.
- The player holds it. It sits in the play space at chest height, out in front
  of the player; either hand can take hold of it and move it, and either stick
  turns it.
- Nothing in the room is scenery. There is no floor marking, no wall texture and
  no furniture: the cube contains the field and nothing else.

The cube is the game board, its own container, and the object the player
manipulates. Its surfaces are what turn a straight line into a repeating path,
and they are what make a bad shot merely inefficient rather than wasted.

## Two layers

The room has two layers, and the difference between them is the whole of this
section.

- The **inner room** is the box the field fills. It is the room the game has
  always had: 10 cells on an edge, 1000 cells in all.
- The **outer layer** is one cell thick and runs around all six faces of the
  inner room. The field never enters it, ever: the outermost cell of the room
  stays empty on every axis for the whole run.
- The room is the two layers together, so it is 12 cells on an edge.

What the two layers do:

- **The field's own boundary is not a surface.** A ball crosses the boundary of
  the inner room exactly as it crosses any other empty cell face. Nothing about
  the field's shape turns a ball around; only blocks and the room's own six
  faces do.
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

The outer layer is not part of the room the field fills: it is room for the
ball, not room for the field.

## Dimensions

All dimensions are constants, listed in [10-tuning-values.md](./10-tuning-values.md). The table below describes what each one does rather than fixing it.

| Constant | Effect when increased |
| --- | --- |
| Inner room, cells per edge | More room, so a run lasts more rounds, and the blocks a round scatters are spread thinner |
| Cell size | Bigger openings and bigger blocks; the cube gets physically larger |
| Outer layer | A thicker clear layer for the ball to fly in, and a physically larger cube |
| Seed core | More material at the start, so the first rounds already have something to hit |

Two derived numbers matter more than the raw dimensions: how many cells the room
holds, and how many blocks a round scatters into it. In arcade the second is not
fixed: it opens at eight a round and doubles every ten rounds, up to 128, so a
run is tens of rounds rather than the hundred-odd a flat eight would take.
Endless holds the batch at 32.

## The grid

- The field sits on a grid filling the inner room: cell to cell on every axis.
- Every axis has the same number of cells, so the inner room is a cube too.
- A cell is either empty, or holds one block, or holds one device.
- The field starts as a small seed core in the middle of the inner room: eight
  blocks at the corners of a 4 × 4 × 4-cell envelope, with two empty cells
  between neighbouring blocks on every axis. Every round then scatters its
  batch of blocks into empty cells wherever they are: eight at the start and
  doubling every ten rounds in arcade, or 32 in endless.
- In arcade the run's measure is how many cells are taken: it ends the moment
  no cell of the inner room is empty. Endless uses the same occupancy but stops
  adding new content at 900 cells and never enters a loss state.

### Scatter

- At the end of a round the field grows: a batch of blocks and the round's
  devices are dropped into empty cells picked at random from the whole inner
  room. The arcade batch opens at eight blocks and doubles every ten rounds, up
  to 128; the endless batch is always 32.
- A cell that already holds a block or a device is never taken: a scatter fills
  what is empty, and nothing standing is overwritten.
- Clearing cells is room again, so a scatter fills the cells the player has
  cleared before it has to look anywhere else. It is not a way to keep them
  clear: the next scatter may take them back.
- The field never enters the outer layer, and nothing is ever placed there.
- In arcade, a scatter that finds fewer empty cells than it wants takes what is
  left. The round that takes the last empty cell is the round the run ends on.
- In endless, the field adds no new blocks or devices once 900 cells are
  occupied. The 1000-cell room is therefore a capacity guard, not a loss
  condition.
- The blocks a round scatters arrive one hit point tougher than the round
  before, so the material the player has not cleared keeps getting more
  expensive. See [03-blocks-and-devices.md](./03-blocks-and-devices.md).

## Holding the cube

- The cube is a real object in the play space, at arm's length in front of the
  player.
- Squeezing a hand takes hold of it, wherever that hand is: the hold is
  **remote**, so the player never has to touch the cube. The cube is drawn, not
  felt — a hand has nothing to land on — so a requirement to touch it would ask
  the player to judge a distance they cannot sense. A squeeze is the one way to
  mean "take the cube", so it takes it.
- The cube then follows the **position** of the hand, but not its rotation:
  turning the wrist neither moves nor turns the room while the squeeze is held.
  The rotation stays exactly where it was until a stick turns it, and the stick
  can turn it while the squeeze is still held, so the player's two kinds of room
  control never compete.
- Turning the cube turns the player around it: the room stays in its own space,
  which is the physics world's own space, and the player's rig wears the inverse
  of the cube's pose. A ball in flight therefore stays exactly where it was in
  the room however the room is held — nothing is thrown about by the turn.
- Opening the hand lets go, and the cube stays where it was left.
- The cube can be pulled closer or pushed away by moving the holding hand.
- The two thumbsticks are the only way to turn the room. **Either stick turns
  it**: it spins about its own middle where it stands, and its near face goes
  the way the stick is pushed — right swings it right, up tips it up. The push
  is read in the **player's own frame**, not the play space's fixed axes: the
  room tips the way the player sees it wherever they are standing in their play
  space, and a push up is never a sideways roll. Both sticks do the same thing,
  and working them together is no faster than one at full push. The sticks keep
  working while a hand holds the room, so the player can move and turn it at the
  same time.
- Moving the room is the squeeze's job alone: it is what a hand that holds the
  room does, and no stick translates it.
- The player recentres the play space with the system button's long press, and
  the room comes back in front with it. Resetting puts the room in front of the
  player's own head — out past the eye and below it, turned to meet them — rather
  than back at the play space's origin, because a headset recentre resets the
  play space's base and leaves the player wherever they are standing in it.
- Starting a run resets the room the same way, and lets go of any hand holding
  it: the title's menu and the summary's *play again* both open with the room in
  front of the player, wherever the last run left it. A fresh run is not a
  resume, so it never begins on a room behind the player or still in their grip.
- Leaving the game for the title, or ending the run at the summary, also resets
  the room pose. The title, gallery, and helper screens use interface space and
  do not inherit the room's gameplay rotation. The interface place held by a
  pause is discarded with that reset, so the next title or summary is summoned
  again against the player's reset frame. Pausing alone does not reset the room
  because the pause is still standing over the live room.
- **The game does it by itself when it opens.** The play space's base is fixed
  and the player is standing somewhere in it, so an app opened by a player off
  that base — or turned away from it — opens with the room behind them and the
  menu with it. The first frame the session reports a head it can place things
  against, the room comes to the player: out past the eye, below it, turned to
  meet them, exactly where a long press of the system button would leave it. It
  is the one placement the game makes for the player; from then on the room is
  theirs, and a held room is left in the hand holding it.

Turning the cube is the whole of "choosing the way in". The player is not
turning the world: they are turning the box where it stands, and the gun's aim
line follows into it.

### Why turning it matters

- The window is the face the next shot enters by, so pointing a different face
  at the gun points the shot at a different part of the field.
- The scatter lands wherever the room is empty, so no single approach or
  direction stays clean for long.
- The player is never told where the newest blocks landed: reading the cube
  through the window is part of the round.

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
- A closed face flashes where a ball strikes it: its glass shifts toward a
  subdued cool blue and its frame and ribs glow softly. There is no separate
  wall impact marker. The window never flashes because nothing can hit it.
- The cubes inside are drawn at nearly a full cell, so the field reads as a
  lattice of cubes and the holes in it read as holes. How full the room is, and
  where its gaps are, is read off the field itself.

## Cameras

There is no camera control. The room is seen from wherever the player's head is,
and that is the only view of it in the game.
