# 05 Difficulty and Scoring

## There is no win

The field never runs out, and the player never clears the room. The run ends one way only: a block crosses the launch plane. Everything below is about how long that takes.

## The pressure model

Two things decide the run, and both are visible in the room.

**Distance.** The nearest surviving block is the only thing that can end the run. Everything advances one cell per round, and destroying material near the player is the only thing that pushes that nearest block away. The player is not fighting the field, they are fighting the front of it.

**The hit point curve.** Each generated layer is harder than the last, so the cost of removing the front of the field rises every round while the player's damage per ball stays fixed.

Put together: a player survives as long as they can keep clearing the nearest material, and the run ends when the newest layers are too expensive to clear before reaching them.

## The two scaling curves

| | Grows by | Cap |
| --- | --- | --- |
| **Player power** | One ball per round, plus one per ball pickup collected | None |
| **Field pressure** | Hit points per block in each new layer | None |

Damage per ball never increases. Ball count is the only power the player ever gains, and this is deliberate — it keeps the mental arithmetic of the game to one number.

Because both curves are unbounded and roughly linear, and because the field's cost is multiplied every tenth round, the player's power is always losing the race in the long run. That is the design: the question is never whether the run ends, only how far the player gets.

The player's side of the race is not just ball count. It is also aim, which is what makes the difference between a player who loses on round 15 and one who loses on round 40.

## Difficulty knobs

Use these in order. The first two are the interesting ones; the rest are emergency levers.

| Knob | Notes |
| --- | --- |
| **Layer hit point curve** | The fixed rule from [03-blocks-and-devices.md](./03-blocks-and-devices.md). This is the spine of the difficulty and should not be tuned away |
| **Layer gaps** | The most interesting dial. Denser layers are harder not because of hit points, but because fewer lines pass through them |
| **Block and device mix** | Swapping full cubes for cut cubes changes a layer more than adding hit points does |
| **Field depth** | More material between the player and the far side |
| **Advance rate** | One cell per round is standard. Two is a heavy escalation, use rarely |

Discipline: **difficulty should change the shape of the problem, not just the size of the numbers.** A layer with twice the hit points plays the same as the previous layer but slower. A layer with different gaps plays differently.

## Spike layers

The doubled layers on rounds 10, 20, 30 and so on are the pacing of the whole game.

- They are the reason a run has tempo rather than a smooth slide into the end.
- They must be visible several rounds before they arrive, so the player can decide whether to prepare or to spend that time clearing old material.
- A player who survives several spike layers has a story about the run. That is worth more than the score.

## Escalation schedule

| Rounds | Introduces | Design goal |
| --- | --- | --- |
| 1–4 | Full cubes only, generous gaps | Teach that a straight ball in a closed room comes back |
| 5–9 | Denser layers, first laser | Teach that the order of destruction matters more than the amount of it |
| 10 | First spike layer | Teach that the run has a schedule and the player has to plan around it |
| 11–19 | Coins, scramblers, tighter gaps | Teach that the field contains things that are not blocks |
| 20 | Second spike layer | The first round that is genuinely hard to survive |
| 21+ | Cut cubes, more devices, multi-axis lasers | The player has to route shots rather than pick them |

### Introducing something new

The first time a type or device appears in a run, give it its own beat: it arrives alone ahead of its layer, stops, and plays its own signature sound before joining the field.

No tutorial text and no popup. The player hears something new, looks at it, and will usually spend the next shot testing it.

A spike layer gets the same treatment, at a much larger scale. It is the game's only scheduled event and should feel like one.

## Losing

A block crosses the launch plane and the run ends immediately.

- No continue, no revive, no second chance.
- The loss is shown as the room stopping, not as a punishment. The room goes dark, the sound cuts, and the summary appears.
- The summary leads with rounds survived and the largest single-round damage, then the score. The player should leave with a measurement, not a verdict.
- Time from loss to the start of a new run: under three seconds.

## Scoring

Score exists to compare runs. It never appears during a round, and it does not buy anything.

| Source | Weight |
| --- | --- |
| Damage dealt | Base |
| Blocks destroyed | Modest bonus on top of damage |
| Lasers triggered | Large bonus |
| Rounds survived | Small, steady accumulation |

Two comparisons should be available: total score, and rounds survived. The second is the one experienced players will chase, because it is the one the field can never take away from them.

## Coins

Coins are a separate ledger from score and never affect it.

- Coins come from coin devices, which appear at random in generated layers and are collected by hitting them with a ball.
- Coins are banked at the end of the run and spent in the shop, see [08-shop-and-balls.md](./08-shop-and-balls.md).
- Every run also pays a small amount at the end, based on rounds survived, so that a run which finds no coins still makes progress. Coin devices exist to reward routing, not to gate the whole economy.
