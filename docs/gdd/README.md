# BBVR — Game Design Document

Working title. This document set is the single source of truth for gameplay
design decisions. It is not a pitch, and it is not written for an outside
reader.

Scope: gameplay only. No engine, rendering, networking or performance details.

## The game

The player holds a cube-shaped container: a sealed, gravity-free box with exactly
one open face, small enough to turn in one hand. The container has two layers:
an inner container that the field fills, and a one-cell layer around it that
stays clear. The field starts as a small core in the middle of the inner
container and fills it cell by cell.

The other hand holds a gun. The player aims at one of the cube's six faces and
pulls the trigger. That face becomes the round's **window**: the whole magazine
streams in through it along the locked line, ricochets off the five closed faces
and off everything standing in the cube, takes one hit point off every block it
touches, and eventually finds its way back out of the window and home to the
gun.

Every round carries one white **ball pickup**. Strike it and a dimmed copy of
the equipped ball flies home while the magazine grows by one, live from the
next round. That is the whole power curve: a run starts with one ball and ends
with a stream.

When the last ball is home and every block-hit score cube has reached the run
panel, the round is over and the field grows: a batch of new blocks lands at
random positions in the container, one hit point tougher than the round before,
along with the round's pickup and up to three random devices. The batch starts
at eight blocks and doubles every ten rounds, up to 128, so blocks accumulate
faster the longer a run lasts. A scatter lands wherever there is an empty cell,
so clearing cells buys them back only until the next scatter wants them again.

The field can only grow while its container has free cells. In arcade, when
every one of the inner container's 1,000 cells holds a block or a device, there
is nowhere left for the field to stand, the run is over, and the score is final.
Endless never enters that loss state; it stops scattering new content once 900
cells are occupied. One clear cell of the container is left outside the field,
so a ball always has a layer in which to fly. The player can always turn the
cube to choose which way in the next round uses.

Arcade has no win condition — and no round limit either. A run is a few dozen
rounds long — the scatter doubles every ten rounds, so the container fills far
sooner than a flat eight a round would take — and it fills whether the player
keeps up or not; what varies is how much material comes out of it on the way.
Balls are never scarce; the only thing that runs out is space.

## Documents

| File | Contents |
| --- | --- |
| [01-core-loop.md](./01-core-loop.md) | Round anatomy, the endless loop, run structure |
| [02-gun-and-balls.md](./02-gun-and-balls.md) | The window, the gun, aiming, firing, ball flight, coming home |
| [03-blocks-and-devices.md](./03-blocks-and-devices.md) | Blocks and hit points, lasers, pickups, scramblers, round scatter |
| [04-container-and-grid.md](./04-container-and-grid.md) | The cube, the grid, holding and turning it |
| [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md) | Pressure model, the hit point curve, the ending, scoring |
| [06-feedback.md](./06-feedback.md) | Hit feedback, device payoff, sound, the loss sequence |
| [07-comfort-and-accessibility.md](./07-comfort-and-accessibility.md) | Comfort rules, physical safety, accessibility |
| [08-balls-and-the-magazine.md](./08-balls-and-the-magazine.md) | The magazine, ball size, ball speed, ball appearance |
| [09-scope.md](./09-scope.md) | What is in the first playable build and what is not |
| [10-tuning-values.md](./10-tuning-values.md) | Every tunable number in one table |
| [11-menu-and-flow.md](./11-menu-and-flow.md) | The main menu, the pause menu, and the phases between the title and a run |
| [12-music.md](./12-music.md) | The background music: the intro, the loop, and when it plays |
| [13-gallery-and-content.md](./13-gallery-and-content.md) | Unlockable balls, the 3 × 3 gallery, and the golden mystery ball |
| [14-tutorial.md](./14-tutorial.md) | The first-entry tutorial, its fixed lessons, pass conditions and return to the title |

## Writing rules

- One decision per bullet. If a rule has an exception, the exception gets its own bullet.
- No other game titles appear in these documents. Borrowed ideas are described as mechanics.
- Anything about what the player sees, hears, and feels is a design decision and
  belongs here. How it is built does not.
- Every number is a starting target, and every number is listed in
  [10-tuning-values.md](./10-tuning-values.md). When a value changes, change it
  there and in the document that explains it.

## Glossary

| Term | Meaning |
| --- | --- |
| Cube | The container: a sealed box, equal on every side, with one open face. Two layers: the inner container and the outer layer |
| Inner container | The inner layer of the cube: the 10 × 10 × 10 box the field grows in, one cell in from every face of the container |
| Outer layer | The one-cell layer around the inner container. The field never enters it, so it is always clear: it is the ball's own flight space |
| Window | The cube's open face for this round: the face the volley enters by, and the only way out |
| Closed face | Any of the other five. Balls bounce off it from inside and from outside |
| Field | Everything standing on the grid of the inner container: blocks and devices |
| Scatter | The end-of-round growth: a batch of blocks, one pickup and up to three devices, dropped into random empty cells. The batch doubles every ten rounds, from eight to 128 |
| Cell | One position on the container's 12 × 12 × 12 grid |
| Round | One volley: aim, fire, flight, home |
| Magazine | The balls one trigger pull fires. It starts at 1 and grows with every ball pickup |
| Leaderboard | The player's own best finished runs, high to low, kept with the profile. Steam builds also show the global top ten from `BBVR_ArcadeScore` |
| Steam achievements | Five profile-backed milestones mirrored through Steamworks: `tutorial`, `bb`, `50`, `99` and `draclyn` |
| Save | The run in progress, written down at the end of every round: the field cell by cell, the magazine and the numbers. *Continue* picks it back up |
| Ball pickup | The guaranteed white `+1` device while below the 99-ball maximum: worth one more ball, live from the next round |
| Block | A destructible grid object with hit points |
| Device | A grid object that is not a block: ball pickups, lasers, scramblers, and the rare golden mystery ball |
| Run | One arcade session, from the first shot to the container being full, or an endless session with no loss phase |
