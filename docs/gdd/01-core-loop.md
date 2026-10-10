# 01 Core Loop

## Round anatomy

1. **Read** — the player looks into the cube through whichever face they are
   about to use, and turns the cube to a face that gives a better line.
2. **Fire** — one trigger pull, refused unless the shot goes into the room. The
   muzzle and the direction lock, and the whole magazine pours out along that
   line like a machine gun. The balls leave the gun outside the cube and fly at
   the face it is aimed at, which becomes the window for the rest of the round.
3. **Flight** — the balls enter, bounce off the five closed faces, the blocks
   and the devices, and take a hit point off each block they meet.
4. **Home** — each ball finds the window again, leaves the cube, and flies back
   to the gun. The round is over when the last one is in the gun.
5. **Grow** — one new plane is added to the field, on any face of the field that
   still has room. The plane has holes in it, and it carries a ball pickup.

Steps 1–2 take as long as the player wants: there is no clock. Steps 3–4 take a
second to about a dozen seconds, depending on the line and the size of the
magazine. Step 5 takes about two.

## One volley per round

This is the core design commitment. A round contains exactly one action
decision — which face to open, and with which line — and one consequence: a new
plane arrives somewhere in the cube, and the field gets one plane closer to full.

Everything else is automatic. There is no reloading, no ammo management, no
mid-round re-aiming, no abilities and no second volley.

All depth has to come from the quality of that one decision. See
[02-gun-and-balls.md](./02-gun-and-balls.md) for the shot itself and
[03-blocks-and-devices.md](./03-blocks-and-devices.md) for what the player is
reading when they choose it.

## No clock

A round has no timer. The player can study the cube for as long as they like
before firing.

Pressure is spatial and structural, not temporal. The cube has a finite number
of cells in it, and every round fills some of them: the run is a budget of
volleys, and the player can see how much of it is left by looking at the field —
and buy it back a plane at a time by clearing the faces the field has grown to.

The magazine is the other half of that. It starts at one ball and grows by one
every time a ball pickup is struck, so the run's second half is played with a
stream rather than a single shot.

## The endless engine

There is no win condition and no retreat, but the field is not one-way either:
it gives back the ground the player clears. Nothing about it falls away on its
own, and nothing moves away that has not been shot out.

The run stays alive because of how planes are built:

- Every generated plane has holes carved through it, so a single well-placed
  shot can pass through several planes and destroy material deep inside.
- The field only grows onto a face whose outer plane is clear, and one cell at a
  time, so what fills the room is what the player has not cleared.
- Clearing a whole outer plane of a face opens that face again, so the room the
  field has taken can be bought back a plane at a time.
- Drilling a slice right through the field does not buy it back for good either:
  the field's box is the tight hull of what is standing, so a slice cleared
  inside it is an empty plane the field fills before it spreads any further.
- The player's line and magazine are what decide how much material comes out
  per round, and so how long the run lasts at all. Two players finish with very
  different cubes, and one of them may still be playing.

So the run has no fixed number of *interesting* rounds. A player who keeps
finding lines through the newest planes scores; a player who shoots at whatever
is closest watches the cube fill up with their own missed damage.

## Run structure

- A run starts with a 2 × 2 × 2 solid core of blocks in the middle of the cube,
  one ball in the magazine, and a gun in the player's hand.
- Every generated plane carries one ball pickup. Striking it adds one ball to
  the magazine, live from the next round.
- There is no cap on the magazine.
- One plane arrives per round, for as long as the field has somewhere to grow.
- Nothing caps the rounds. The room holds 24 planes over the seed core, but that
  is a capacity and not a round limit: clearing outer planes gives it back, so a
  player who keeps clearing can play on indefinitely.
- The run ends at the end of the one round whose growth finds nowhere to go:
  every face of the box is against the inner room's wall with material still
  standing in it, and no empty plane is left inside it. That is the only ending
  there is, and it is measured *at the growth*, never the moment the field
  filled up. A growth that closes the last gap leaves a full cube, but the
  player still gets the round after it: shoot material out and the field grows
  again, shoot nothing out and the next growth is the one that finds nothing.
- The later rounds are played in the room's outer layer: the field's own wall is
  not a surface, so a ball still has a clear cell to fly in wherever the field
  has reached. See [04-room-and-grid.md](./04-room-and-grid.md).

## What the player is doing minute to minute

| Phase of the run | Player's main activity |
| --- | --- |
| Learning | Finding out how a straight ball behaves inside a box with one open face |
| Reading | Working out which face has the thinnest material in front of it |
| Hunting | Routing shots at the guaranteed pickup and at lasers rather than at the nearest blocks |
| Holding | Turning the cube so the newest planes are not always the ones in the way |

The transition from Reading to Hunting is the real skill curve of the game. A
player who is still shooting at whatever is closest has not started playing it
yet.

## Why the growth is not tied to the shot

The new plane goes wherever there is room, chosen at random. That is one rule
doing three jobs:

- It keeps the cube from becoming a single wall in front of the face the player
  likes best: every approach fills up at its own pace.
- It makes reading the cube, rather than remembering a rule, the way the player
  finds the thinnest line.
- It means the run cannot be steered into a shape the generator does not want,
  so the pressure stays on the field's own terms.
