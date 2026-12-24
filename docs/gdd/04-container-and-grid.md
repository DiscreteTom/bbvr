# 04 Container and Grid

## The container is a cube

- The container is a cube. Its width, height, and depth are equal, which is the
  first thing the player can see about it.
- It is a sealed box of gravity-free space with exactly one open face.
- The player holds it. It sits in the play space at chest height, out in front
  of the player; either hand can take hold of it and move it, and either stick
  turns it.
- Nothing in the container is scenery. There is no floor marking, wall texture,
  or furniture: the cube contains the field and nothing else.

The cube is the game board and the object the player manipulates. Its faces
turn a straight line into a repeating path, which makes a bad shot inefficient
rather than wasted.

## Two layers

The container has two layers, and the difference between them defines the whole
section.

- The **inner container** is the box the field fills. It has 10 cells on each
  edge and 1,000 cells in total.
- The **outer layer** is one cell thick and runs around all six faces of the
  inner container. The field never enters it: the container's outermost cell
  stays empty on every axis for the whole run.
- The container is the two layers together, so it is 12 cells on an edge.

What the two layers do:

- **The field's own boundary is not a surface.** A ball crosses the boundary of
  the inner container exactly as it crosses any other empty cell face. Nothing
  about the field's shape turns a ball around; only blocks and the container's
  six faces do.
- **The ball's flight space is the whole container.** It bounces off the
  container's faces, one clear cell beyond the furthest point the field can
  reach.
- **The end of a run still has flight space in it.** When the field has filled
  the inner container, a full empty layer remains in front of every inner face.
  A ball can fly all the way around the outside of the field within that layer.
  The last rounds are played in the layer, not squeezed between the field and
  the wall.
- **The layer is one cell thick, and that is a real opening.** A ball that fits
  in a cell travels along the layer; a ball wider than a cell needs a gap two
  cells wide and so cannot use it. See
  [08-balls-and-the-magazine.md](./08-balls-and-the-magazine.md).

The outer layer is not part of the inner container the field fills: it is
flight space for the ball, not capacity for the field.

## Dimensions

All dimensions are constants, listed in [10-tuning-values.md](./10-tuning-values.md). The table below describes what each one does rather than fixing it.

| Constant | Effect when increased |
| --- | --- |
| Inner container, cells per edge | More cells, so a run lasts more rounds, and the blocks a round scatters are spread thinner |
| Cell size | Bigger openings and bigger blocks; the cube gets physically larger |
| Outer layer | A thicker clear layer for the ball to fly in, and a physically larger cube |
| Seed core | More material at the start, so the first rounds already have something to hit |

Two derived numbers matter more than the raw dimensions: how many cells the container
holds, and how many blocks a round scatters into it. In arcade the second is not
fixed: it opens at eight a round and doubles every ten rounds, up to 128, so a
run is tens of rounds rather than the hundred-odd a flat eight would take.
Endless holds the batch at 32.

## The grid

- The field sits on a grid filling the inner container: cell to cell on every
  axis.
- Every axis has the same number of cells, so the inner container is a cube too.
- A cell is either empty, or holds one block, or holds one device.
- The field starts as a small seed core in the middle of the inner container: eight
  blocks at the corners of a 4 × 4 × 4-cell envelope, with two empty cells
  between neighbouring blocks on every axis. Every round then scatters its
  batch of blocks into empty cells wherever they are: eight at the start and
  doubling every ten rounds in arcade, or 32 in endless.
- In arcade the run's measure is how many cells are taken: it ends the moment
  no cell of the inner container is empty. Endless uses the same occupancy but
  stops adding new content at 900 cells and never enters a loss state.

### Scatter

- At the end of a round the field grows: a batch of blocks and the round's
  devices are dropped into empty cells picked at random from the whole inner
  container. The arcade batch opens at eight blocks and doubles every ten
  rounds, up to 128; the endless batch is always 32.
- A cell that already holds a block or a device is never taken: a scatter fills
  what is empty, and nothing standing is overwritten.
- Clearing cells creates space again, so a scatter fills the cells the player has
  cleared before it has to look anywhere else. It is not a way to keep them
  clear: the next scatter may take them back.
- The field never enters the outer layer, and nothing is ever placed there.
- In arcade, a scatter that finds fewer empty cells than it wants takes what is
  left. The round that takes the last empty cell is the round the run ends on.
- In endless, the field adds no new blocks or devices once 900 cells are
  occupied. The 1000-cell container is therefore a capacity guard, not a loss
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
  turning the wrist neither moves nor turns the container while the squeeze is
  held. The rotation stays exactly where it was until a stick turns it, and the
  stick can turn it while the squeeze is still held, so movement and rotation
  never compete.
- Turning the cube turns the player around it: the container stays in its own
  space, which is the physics world's space, and the player's rig wears the
  inverse of the cube's pose. A ball in flight therefore stays exactly where it
  was in the container however the container is held — the turn throws nothing
  about.
- Opening the hand lets go, and the cube stays where it was left.
- The cube can be pulled closer or pushed away by moving the holding hand.
- The two thumbsticks are the only way to turn the container. **Either stick turns
  it**: it spins about its own middle where it stands, and its near face goes
  the way the stick is pushed — right swings it right, up tips it up. The push
  is read in the **player's own frame**, not the play space's fixed axes: the
  container tips the way the player sees it wherever they stand in the play
  space, and a push up is never a sideways roll. Both sticks do the same thing,
  and working them together is no faster than one at full push. The sticks keep
  working while a hand holds the container, so the player can move and turn it
  at the same time.
- Moving the container is the squeeze's job alone: it is what a hand that holds the
  container does, and no stick translates it.
- The player recentres the play space with the system button's long press, and
  the container comes back in front with it. Resetting puts the container in
  front of the player's own head — out past the eye and below it, turned to meet
  them — rather than at the play space's origin, because a headset recentre
  resets the play space's base and leaves the player wherever they stand in it.
- Starting a run or the tutorial keeps the container's current play-space position
  and turn. The title's mode entries and the summary's *play again* therefore
  take over the existing coordinate frame instead of moving the room and player
  rig; only a stale hand-grab marker is cleared.
- Leaving the game for the title, or ending the run at the summary, also resets
  the container pose, but only after the outgoing screen has completely faded.
  A pause keeps the gameplay pose while the pause menu is visible and through
  its whole fade; the reset then happens at the transparent seam, before the
  title menu is built. The failed board likewise keeps its pose through its
  sound and fade, and the summary is built only after the reset. The title,
  gallery, helper screens, and summary therefore use interface space and do not
  inherit the container's rotation during play. The interface place held by a
  pause is discarded with that reset. Pausing alone does not reset the
  container.
- **The game does it by itself when it opens.** The play space's base is fixed
  and the player is standing somewhere in it, so an app opened by a player off
  that base — or turned away from it — opens with the container behind them and
  the menu with it. On the first frame the session reports a head it can place
  things against, the container comes to the player: out past the eye, below it,
  turned to meet them, exactly where a long press of the system button would
  leave it. It is the one placement the game makes for the player; from then on
  the container is theirs, and a held container is left in the hand holding it.

Turning the cube is the whole of "choosing the way in". The player is not
turning the world: they are turning the box where it stands, and the gun's aim
line follows into it.

### Why turning it matters

- The window is the face the next shot enters by, so pointing a different face
  at the gun points the shot at a different part of the field.
- The scatter lands wherever the container is empty, so no single approach or
  direction stays clean for long.
- The player is never told where the newest blocks landed: reading the cube
  through the window is part of the round.

## Inside the cube

- The five closed faces are mirrors; the window is open, both ways.
- The outermost cell of the container is always clear on every axis, so the field
  stands one cell inside the container's faces at its widest and further in for
  most of a run.
- Blocks and devices float on the grid of the inner container. Nothing falls or
  settles.
- The ball is the only thing that moves, and it moves in straight lines.

## What the player can see

- All six faces are drawn the same way: glass with a frame and two
  corner-to-corner diagonal braces crossing at the centre as an X, so the field
  inside is readable from any angle.
- When aim selects a new window, a thin cyan ring expands from the centre
  to the corners in 0.2 seconds. Inside the ring the glass clears to the
  window tint. The diagonal braces split and recede to the ring, and the frame
  brightens.
- The face that stops being the window closes at once, with no closing
  animation. Changing aim again snaps the current window closed and starts the
  newly selected face from the centre.
- Cyan sparks start at the centre of the newly selected face and fly outward
  around it in every direction at the same radial speed as the opening ring.
  They reach the corners as the opening finishes, stay attached to the
  container wall and fade out over the same 0.2 seconds.
- The selected face lets balls through immediately, even during the opening.
- The glass shader keeps the low-contrast vertical scan on both sides of
  the ring so the player can still read the field through the pane.
- A closed face does not change when a ball strikes it. The bounce is carried
  by its impact sound, while the glass, frame and diagonal cross-braces keep
  their static look so no face-sized flash appears in the headset.
- The cubes inside are drawn at nearly a full cell, so the field reads as a
  lattice of cubes and its holes read as holes. The player reads how full the
  container is, and where its gaps are, from the field itself.

## Cameras

There is no camera control. The container is seen from wherever the player's
head is, and that is the only view of it in the game.

The headset renders through OpenXR's per-eye FOV. On PC VR, the desktop preview
window uses a separate camera at the runtime's left-eye pose: the same head
position and orientation plus the eye offset OpenXR submits to the headset. It
uses a fixed 60° vertical FOV for the flat monitor, avoiding both the old 45°
desktop camera's tight framing and the headset lens's excessively wide edges.
The window is wider than one eye and therefore reveals extra scene to the sides.
