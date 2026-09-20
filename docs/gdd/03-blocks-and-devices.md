# 03 Blocks and Devices

The grid holds two kinds of things: **blocks**, which can be destroyed, and **devices**, which cannot.

Nothing on the grid has gravity. Blocks and devices do not fall, do not stack and do not settle. They stand where the generator put them and move only when the field advances.

## Blocks

Blocks differ in exactly two ways: **shape** and **hit points**.

### Shape

Two shapes exist in the first phase.

- **Full cube.** Every face is flat and aligned with the grid. A ball reflects off it like a mirror, off the face it struck.
- **Cut cube.** A cube with one or more corners sliced off by a flat plane. The cut face is slanted, and a ball striking it is deflected at an angle instead of a mirror angle.

A cube with a single corner cut away leaves a right-angled tetrahedron: three faces still perpendicular to each other, and one slanted face cutting across them. That shape is the reason cut blocks exist — the ball arrives expecting a mirror and leaves on an angle the player did not plan for.

Rules for shape:

- Shape is a gameplay property, not decoration. A cut block makes a line unreliable, and the player has to route around it.
- Cut blocks should use one cut corner to begin with. Two or more cuts multiply the number of possible deflections, and the field stops being readable.
- Every shape must be readable from the far end of the room and from any angle the player can see it from. A cut face that surprises the player is a bug, not difficulty.
- Shape is visible before hit points are. The player identifies what a block will do to a ball by its silhouette, then checks the number.

### Hit points

- Every block has hit points.
- Every ball impact removes exactly 1 hit point. At zero the block shatters and its cell empties.
- Damage is permanent. A worn block stays worn through every subsequent advance.
- Hit points are set when a block is generated and never change on their own.

How the player reads hit points:

- **Colour tier** is the first read: cheap material is warm, expensive material is cold, in six bands.
- **Size** is the second: a block shrinks as it is worn down, so a nearly-finished block is visibly smaller than a fresh one of the same tier.
- **The number** is the precise read, and it is delivered by the aim readout rather than printed on every block face. Printing a legible number on several hundred cubes costs more than it gives: the player is choosing a line, and what they need to know is the cost of the block that line lands on.
- **Material** is what the impact sounds like: four families, one per band of generated hit points, so a shot tells the player what it is working on with no need to look.
- A spike layer's material is shaded down and cooled, so the layer reads as one from several rounds away, and its impacts sit at a lower register.

### The hit point curve

The layer generated on round N is given N hit points per block, with one exception:

| Generated on round | Hit points per block |
| --- | --- |
| 1–9 | 1, 2, 3 … 9 |
| 10 | 20 |
| 11–19 | 11, 12, 13 … 19 |
| 20 | 40 |
| 21–29 | 21 … 29 |
| 30 | 60 |

Every round that is a multiple of ten produces a **spike layer** with double the hit points.

Two consequences the design depends on:

- Older material is always softer than new material, so the blocks nearest the player are usually the cheapest to remove. Holding the line is a matter of clearing cheap material, which is what makes it sustainable.
- The spike layers arrive on a predictable schedule. The player can count them, and can see a spike layer coming several rounds before it arrives.

### Reading the field

The player reads a three-dimensional lattice from outside it, mostly from the back. Three cues have to work at a glance:

- **Hit points** — the number, large and legible at the far end of the room.
- **State** — high hit points read as cold and dense, damaged blocks read as bright and cracked.
- **Shape** — distinguishable before the player can read anything.

When scanning the field, the player is looking for **gaps**, not targets. Gaps are where a shot can travel. Blocks are what a shot has to pass through to reach the next gap.

## Devices

Devices are hit by balls like blocks are, but they cannot be destroyed. They ride the grid and advance with the field.

A device is solid: a ball reaching one bounces off it exactly as it would off a
block, and that bounce is what triggers it. Devices are drawn as spheres so they
never read as blocks from a distance.

### Laser

The payoff device. It is the reason the player studies the field instead of shooting at whatever is nearest.

- Struck by a ball, a laser fires along one or more grid axes.
- It deals **1 hit point** of damage to every block sitting on the lines it aims at.
- **It does not trigger other lasers.** A laser only does what its own lines say.
- **It fires once per round.** Struck by any ball in a round, it fires once, and then disappears when the last ball is collected at the end of that round.
- A laser that is never struck during a round does nothing, stays where it is, and advances with the field like everything else.
- Any ball in the stream can trigger it. With a hundred balls in the air, the first one to touch it is the one that fires it.

Targeting:

- A laser aims at grid lines, not at physical geometry. Every occupied cell on its lines loses 1 hit point, regardless of distance and regardless of anything in the way.
- This means a laser ignores shape, distance and occlusion entirely. What it hits is decided by the grid.

| Variant | Lines | Effect |
| --- | --- | --- |
| Line | 1 axis, both ways | Clears a full row, column or corridor |
| Cross | 2 axes, both ways | Clears the row and the column through the laser |
| Full | 3 axes, both ways | Clears every line through the laser in all three directions |

Presentation:

- When a laser fires, a beam sweeps along its lines so the player can see what it hit.
- The beam is presentation only. The damage was already decided by the grid.
- The room's lighting peaks on the firing and falls back as the beam fades.
- A laser wears a bar for each axis it fires along, so the player can read what it will do before spending a ball on it.

Why the player aims at lasers:

A laser takes 1 hit point across an entire line. It does not clear the field by itself. It does something better — it **opens the gaps**. Every block a laser removes is a cell the rest of the stream can now fly through instead of into.

### Ball pickup

- One appears in every generated layer, without exception.
- Struck by a ball, it adds **one ball to the magazine permanently** for the rest of the run.
- It disappears once collected.

Because it is guaranteed, the player's power grows at a predictable rate as long as they make the effort to reach it. It is the most reliable thing on the grid and it should be treated as a real target, not as a bonus.

### Coin

- A coin may appear in a generated layer, at random. It is not guaranteed.
- A coin occupies a cell, and that cell cannot hold a block.
- Struck by a ball, it is collected and flies to the player.
- Coins never expire. They advance with the field like everything else.
- Coins do not affect the score of the run. They are a separate ledger, see [08-shop-and-balls.md](./08-shop-and-balls.md).

### Scrambler

- Struck by a ball, it randomises that ball's direction.
- Only the ball that struck it is affected. The rest of the stream keeps the locked line.
- The randomised direction is always somewhere in the forward hemisphere. A scrambler never sends a ball back toward the launch zone.
- It is the only thing in the game that makes a shot unpredictable, and taking it is always the player's own choice.
- Intended use: sweeping a wide area instead of drilling one line. It costs control and buys coverage.

### Anti-loop scrambler

The room has one intervention, and this is it.

- If no ball has hit anything for a set period, a scrambler is placed directly on the path of a ball currently in flight, and that ball is scrambled immediately.
- If it happens again, another one is added. The intervention repeats until the balls are moving again.
- Spawned scramblers behave exactly like any other scrambler: forward hemisphere only, never toward the launch zone.
- Spawned scramblers are removed at the end of the round. They exist to break a stalled shot, not to become part of the field.

The intent is that the game never forces a ball back to the player. The player's shot always resolves on its own terms; the room only nudges it when it has genuinely stopped making progress.

## Layer generation

- One layer is generated per round, at the far end of the room.
- A layer is **never a full wall**. Every layer contains gaps, and how large and how connected those gaps are is the main content of the design.
- The plane against the far wall is never populated. The far end of the room is always clear space.
- A layer is placed with a pattern rather than per-cell randomness, so a layer always reads as a structure rather than as noise.
- Gaps must connect. A cavity that no line can enter is wasted content.
- Devices are placed at the same time as the blocks. The ball pickup is guaranteed; coins, lasers and scramblers are placed according to their own rates.

### What a good layer pattern does

- Gives the player at least one line that passes through the layer without touching anything.
- Leaves enough material in it that ignoring it has a cost.
- Places its devices so that reaching them requires threading, not luck.
