# 01 Core Loop

## Round anatomy

1. **Advance** — every surviving block and device moves one cell toward the player. The whole field moves as a rigid body, so the shape of it is preserved.
2. **Generate** — a new layer is created at the far end of the room. It is not a full wall: it always contains gaps, and the plane against the far wall is never populated.
3. **Arm** — the magazine refills. If the player is standing in the launch zone, the gun appears in their hand.
4. **Recon** — optional and untimed. The player walks out of the launch zone, and into the field if it is close enough, to study it. The gun disappears while they are outside.
5. **Fire** — the player returns to the launch zone, aims, and pulls the trigger once. The whole magazine streams out along the locked line.
6. **Resolve** — balls fly, bounce, damage blocks and trigger devices until the last ball has found its way back to the launch zone.
7. **Settle** — pickups and coins are banked, and the next round begins.

Steps 1–3 take about two seconds. Step 4 takes as long as the player wants. Steps 5–6 take ten to twenty seconds.

## One decision per round

This is the core design commitment. A round contains exactly one action decision — where to aim — and one preparation decision — whether it is worth walking out to look at the field first.

Everything else is automatic. There is no reloading, no ammo management, no mid-round re-aiming, no abilities, no second shot.

All depth has to come from the quality of that one aiming decision. See [02-gun-and-balls.md](./02-gun-and-balls.md) for the shot itself and [03-blocks-and-devices.md](./03-blocks-and-devices.md) for what the player is reading when they choose it.

## No clock

A round has no timer. The player can study the field for as long as they like before firing.

Pressure is spatial, not temporal. The distance between the nearest surviving block and the launch plane is the only countdown in the game, and the player can see it at all times.

## The endless engine

There is no win condition and no retreat. Nothing ever moves away from the player.

The run stays alive because of how layers are built:

- Every generated layer is full of gaps, so a single well-placed shot can pass through several layers and destroy material a long way back.
- The plane against the far wall is never populated, so the far end of the room is always clear space for balls to travel through.
- Destroying the blocks nearest to the player is the only thing that increases the distance to the launch plane. Because everything else keeps advancing, a round in which the near material is not destroyed is a round the player is buried by.

So the run has no fixed length. A player who keeps the near region clear survives indefinitely, and the run is ended by the layers getting harder rather than by the room running out. See [05-difficulty-and-scoring.md](./05-difficulty-and-scoring.md) for the curve that eventually does it.

## Run structure

- A run starts with one ball in the magazine and the field at the far end of the room.
- The magazine grows by one ball per round, plus one more for every ball pickup collected. Ball pickups are guaranteed to appear in every generated layer.
- There is no maximum magazine size. The run continues until the player loses.
- The run ends when a block crosses the launch plane.
- Target run length for a competent player: 20–40 rounds.

## What the player is doing minute to minute

| Phase of the run | Player's main activity |
| --- | --- |
| Learning | Finding out how a straight ball behaves in a closed room |
| Reading | Working out which lines thread through the gaps and how deep they go |
| Hunting | Routing shots at lasers and pickups rather than at the nearest blocks |
| Holding | Keeping the near region clear every round so the line does not move |

The transition from Reading to Hunting is the real skill curve of the game. A player who is still shooting at whatever is closest has not started playing it yet.
