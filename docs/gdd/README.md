# BBVR — Game Design Document

Working title. This document set is the single source of truth for gameplay design decisions. It is not a pitch, and it is not written for an outside reader.

Scope: gameplay only. No engine, rendering, networking or performance details.

## The game

The player stands inside a sealed, gravity-free room. Blocks and devices fill the room in front of them and march toward them one cell every round.

While standing in the launch zone at the back of the room, the player holds a gun. Anywhere else, their hand is empty.

The player aims and pulls the trigger once. The whole magazine streams out of the muzzle along the locked line. Balls fly straight, bounce off the room without losing energy, and take one hit point off every block they touch. A ball is done when it finds its way back to the launch zone.

Nothing ever retreats. The field only ever advances, and the only way to hold the line is to destroy what is closest to you. Generated layers are full of gaps, so a good shot punches all the way through several of them. There is no way to win, and no ceiling on how many balls the player can end up with.

## Documents

| File | Contents |
| --- | --- |
| [01-core-loop.md](./01-core-loop.md) | Round anatomy, the endless loop, run structure |
| [02-gun-and-balls.md](./02-gun-and-balls.md) | Launch zone, gun, aiming, firing, ball flight, ball collection |
| [03-blocks-and-devices.md](./03-blocks-and-devices.md) | Block shapes, hit points, lasers, pickups, layer generation |
| [04-room-and-grid.md](./04-room-and-grid.md) | Room dimensions, the grid, player movement, head clipping |
| [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md) | Pressure model, the hit point curve, loss, scoring, coins |
| [06-feedback.md](./06-feedback.md) | Hit feedback, device payoff, sound, the loss sequence |
| [07-comfort-and-accessibility.md](./07-comfort-and-accessibility.md) | Comfort rules, physical safety, accessibility |
| [08-shop-and-balls.md](./08-shop-and-balls.md) | Coins, the shop, ball size, ball speed, ball appearance |
| [09-scope.md](./09-scope.md) | What is in the first playable build and what is not |
| [10-tuning-values.md](./10-tuning-values.md) | Every tunable number in one table |

## Writing rules

- One decision per bullet. If a rule has an exception, the exception gets its own bullet.
- No other game titles appear in these documents. Borrowed ideas are described as mechanics.
- Anything about what the player sees, hears and feels is a design decision and belongs here. How it is built does not.
- Every number is a starting target, and every number is listed in [10-tuning-values.md](./10-tuning-values.md). When a value changes, change it there and in the document that explains it.

## Glossary

| Term | Meaning |
| --- | --- |
| Room | The sealed, gravity-free chamber |
| Field | Everything standing on the grid: blocks and devices |
| Layer | One cross-section of the field, one cell deep |
| Cell | One position on the grid |
| Launch zone | The marked area at the back of the room. The gun exists only inside it |
| Launch plane | The front face of the launch zone. Blocks crossing it end the run; balls crossing it are collected |
| Magazine | The balls the player owns. There is no maximum |
| Stream | The line of balls produced by one trigger pull |
| Advance | The field moving one cell toward the player. It only ever moves this way |
| Block | A destructible grid object with hit points |
| Device | A grid object that is not a block: lasers, ball pickups, coins, scramblers |
| Spike layer | The layer generated on a round divisible by 10, with doubled hit points |
| Run | One session, from the first shot to the loss |
