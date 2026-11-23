# 01 Core Loop

## Round anatomy

1. **Read** — the player looks into the cube through whichever face they are
   about to use, and turns the cube to a face that gives a better line.
2. **Fire** — one trigger pull, refused unless the shot goes into the container. The
   muzzle and the direction lock, and the whole magazine pours out along that
   line like a machine gun. The balls leave the gun outside the cube and fly at
   the face it is aimed at, which becomes the window for the rest of the round.
3. **Flight** — the balls enter, bounce off the five closed faces, the blocks
   and the devices, and take a hit point off each block they meet.
4. **Home** — each ball finds the window again, leaves the cube, and flies back
   to the gun. A round is complete when the last one is in the gun, **the
   volley touched a block or reached a device**, and **every block-hit score
   cube has reached the run panel**. A volley that only bounced off the
   container's walls leaves the round open, so the player can aim again.
5. **Scatter** — a completed round grows the field: a batch of new blocks lands
   in random empty cells of the container, one hit point tougher than the round
   before, with the round's ball pickup and up to three random devices. In
   arcade the batch opens at eight blocks and doubles every ten rounds, up to
   128; in endless it stays at 32.
   The new blocks scale up in place over 0.28 s; firing and the aim line wait
   until that growth has finished.

Steps 1–2 take as long as the player wants: there is no clock. Steps 3–4 take a
second to about a dozen seconds, depending on the line and the size of the
magazine. Step 5 takes about two.

Step 5 is also where the run is written down. The last ball is back in the gun
and the last score cube has released its point, so the container is still, the
panel has shown the finished round, and the round that is about to be played is
exactly what the field says it is: that is the moment a run is saved, and
*continue* picks it up from there (see
[11-menu-and-flow.md](./11-menu-and-flow.md)).

## One volley per round

This is the core design commitment. A round contains exactly one action
decision — which face to open, and with which line — and one consequence: a
batch of blocks is scattered into the container, wherever there is empty space. In
arcade the batch is eight at the start and doubles every ten rounds, so the
consequence grows as the run goes on. In endless the consequence is a steady 32
blocks a round.

Everything else is automatic. There is no reloading, no ammo management, no
mid-round re-aiming, no abilities and no second volley.

All depth has to come from the quality of that one decision. See
[02-gun-and-balls.md](./02-gun-and-balls.md) for the shot itself and
[03-blocks-and-devices.md](./03-blocks-and-devices.md) for what the player is
reading when they choose it.

## No clock

A round has no timer. The player can study the cube for as long as they like
before firing.

Pressure is spatial and structural, not temporal. The container has a finite number
of cells — 1000 of them — and every scatter takes some of the cells that are
free and fills them with blocks, plus the round's pickup and devices. In arcade
the batch is small at first and doubles every ten rounds, so the container fills
faster the longer the run lasts. That run is a budget of volleys, and the player
can see how much of it is left by looking at the field. Endless uses the same
space but stops adding content once 900 cells are occupied, so it has pressure
without a loss.

The magazine is the other half of that. It starts at one ball and grows by one
every time a ball pickup is struck, so the run's later rounds are played with a
stream rather than a single shot — and a bigger stream is what lets the player
clear material faster than the scatter adds it.

## Arcade: the container fills; the player's damage holds it off

There is no win condition and no retreat: the container fills whether the player
keeps up or not, and what varies is how fast. That is the player's damage.

Every round the scatter adds a batch of blocks, plus the round's pickup and up
to three devices, minus whatever the round's volley destroyed. The batch opens
at eight and doubles every ten rounds, so the material the scatter asks the
player to keep up with keeps getting heavier. A player whose volley clears as
much material as the scatter adds holds the container where it is; a player who
out-damages the scatter buys the run back; a player who falls behind watches the
free cells disappear.

- Every round scatters a **batch of blocks** into random empty cells, wherever
  they are: eight for the run's first ten rounds, then sixteen, thirty-two,
  sixty-four, and a hundred and twenty-eight from round forty-one on. Clearing
  one part of the container does not keep it clear, because the next scatter may take
  those cells back. What the player does with a round is what decides whether
  the container shrinks or grows.
- Every scattered block arrives **one hit point tougher** than the round before,
  so material the player has not cleared is the material that costs the most to
  clear later. Damage per impact never rises; only the magazine does.
- A pickup struck buys the future: one more ball each round is one more impact
  each round on everything the shot meets.

So the run has no fixed number of *interesting* rounds. A player who keeps
finding lines through the newest material and clearing cells faster than the
scatter fills them plays on; a player who shoots at whatever is closest watches
the container fill up with their own missed damage. The doubling is what keeps the
run from dragging: flat at eight a round, the container's 1000 cells would be a run
of about 125 rounds even for a player who clears nothing.

Endless keeps the one-volley decision and the same equipment, but not the
arcade ending. Its fixed 32-block batch lets the player trade clearing for
space, and its 900-cell gate caps how much new material the container can gain.

## Run structure

- A run starts with eight blocks in the middle of the container, arranged as the
  corners of a 4 × 4 × 4-cell envelope with two empty cells between neighbours
  on every axis, one ball in the magazine, and a gun in the player's hand.
- A new arcade run first shows its loss condition on an interface panel; the
  container and both run panels fade in only after that panel has been read and
  faded out.
- Every arcade round scatters its batch of blocks and carries one ball pickup.
  The batch doubles every ten rounds, from eight up to 128. Every endless round
  scatters 32 blocks instead. Striking the pickup adds one ball to the magazine,
  live from the next round.
- There is no cap on the magazine.
- The container holds 1000 cells. Every round takes some of them, and the volley is
  what takes some back.
- An arcade run ends the moment the container is full: every cell of the inner container
  holds a block or a device, and the scatter that put the last one there is the
  round the run ends on. Shooting stops immediately, the final board holds while
  one failure sound plays, and the summary follows after the container fades
  away. Endless never enters that loss state; once the container
  reaches 900 occupied cells, later rounds add no blocks or devices.
- The container's outer layer is never filled: it is the ball's own flight space, one
  clear cell deep, wherever the field has spread. See
  [04-container-and-grid.md](./04-container-and-grid.md).

## What the player is doing minute to minute

| Phase of the run | Player's main activity |
| --- | --- |
| Learning | Finding out how a straight ball behaves inside a box with one open face |
| Reading | Working out which line still has a gap in it, and where the newest material is |
| Hunting | Routing shots at the pickup while it is available and at lasers rather than at the nearest blocks |
| Holding | Keeping the volley's damage ahead of the blocks the next round scatters, a batch that keeps doubling |

The transition from Reading to Hunting is the real skill curve of the game. A
player who is still shooting at whatever is closest has not started playing it
yet.

## Why the scatter is not tied to the shot

The round's blocks land in random empty cells, wherever they are. That is one
rule doing three jobs:

- It keeps the container from becoming a single wall in front of the face the player
  likes best: every part of the container fills at its own pace.
- It makes reading the container, rather than remembering a rule, the way the player
  finds the newest material and the thinnest line.
- It means the run cannot be steered into a shape the generator does not want,
  so the pressure stays on the field's own terms.
