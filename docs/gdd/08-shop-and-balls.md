# 08 Shop and Balls

## Coins

Coins are the only meta currency, and they are the only thing that carries between runs.

- Coins come from coin devices, which appear at random in generated layers and are collected by hitting them with a ball.
- Every run also pays a small amount at the end, based on rounds survived, so that a run which finds no coins still makes progress.
- Coins are banked at the end of a run, including when the player quits early.
- Coins never affect the score of a run, and score never buys anything.

## The shop

- The shop opens after a run, before the next one starts.
- It is a rack of balls the player can pick up, inspect and buy with hand interaction. It is not a menu screen.
- Bought balls stay in the rack and can be equipped before any run.
- One ball type is equipped at a time, for the whole run.

## What a ball type is

A ball type has three properties: **size**, **speed** and **appearance**.

The rule that holds the whole system together: **every ball deals exactly 1 hit point per impact, always.** Size and speed change how a ball travels, never how much damage it does. Nothing in the shop changes the magazine growth rate, the room or the field.

### Size

Size decides exactly one thing: **which gaps the ball can fit through.**

- Size does not change speed, gravity, bounce behaviour, damage or collection.
- The room is a grid with discrete openings, so a ball can only pass through a gap wider than its own diameter.

| Size | Fits through | Character |
| --- | --- | --- |
| Small | Any gap, including a single empty cell | Threads the narrowest tunnels in the field |
| Standard | Single-cell gaps | Baseline |
| Large | Only gaps two cells wide or more | Needs the field to have been opened up first, and sweeps more of it as it travels |

This is a real trade in both directions. Small balls reach places nothing else can, which matters most when the field is dense. Large balls depend on gaps that have already been opened, so they reward a run that is going well and punish one that is not.

### Speed

Speed is a pacing property, not a power property, and this is deliberate.

Because there is no gravity and no energy loss, a ball's path depends only on the geometry it meets, never on how fast it is travelling. Two balls of different speeds fired along the same line follow the same path, hit the same blocks in the same order, and deal the same total damage in the round. The only thing that changes is how long the round takes in real time.

| Speed | Effect |
| --- | --- |
| Slow | Long, readable rounds where the player can follow the ball by eye |
| Standard | Baseline |
| Fast | Short rounds; the stream becomes a blur and the player reads the outcome rather than the flight |

Speed therefore changes how the game feels and how long a session lasts, and it never changes how well the player does. That is why it can be sold without breaking anything.

### Appearance

Purely cosmetic: material, colour, trail, and the sound family of the impacts. Appearance is the cheapest thing in the shop and the thing to give away first.

## Design rules for the shop

- No ball is strictly better than the standard ball. Every difference must carry a real cost.
- Damage per impact is never for sale.
- Magazine growth is never for sale.
- The shop must be readable at a glance: the player should be able to see size, speed and look without holding anything.
- Balls are bought once and kept. No consumables, no durability, no rentals.
- Nothing in the shop is needed to reach a normal run length. A player with the standard ball should be able to play as long as a player with any other ball; they will just play differently.
