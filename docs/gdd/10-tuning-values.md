# 10 Tuning Values

Every tunable number in these documents, in one place. Change the value here and in the document that explains it.

## Room

| Constant | Value |
| --- | --- |
| Room width | 3.6 m |
| Room height | 3.0 m |
| Room depth | 7.2 m |
| Cell size | 30 cm |
| Grid | 12 wide × 10 high × 24 deep |
| Far plane always empty | 1 cell |

## Launch zone

| Constant | Value |
| --- | --- |
| Launch zone size | 1.2 × 1.2 m |
| Launch plane distance from back wall | 1.2 m |
| Advances before loss if nothing is destroyed | ~16 |

## Balls

| Constant | Value |
| --- | --- |
| Starting magazine | 1 |
| Magazine growth per round | +1 |
| Ball pickup bonus | +1, permanent |
| Ball pickups per generated layer | 1, guaranteed |
| Maximum magazine | None |
| Damage per impact | 1, never changes |
| Stream interval | 0.15 s between balls |
| Aim line reflections shown | 4 |
| Ball diameter, small / standard / large | 12 / 18 / 26 cm |
| Ball speed, slow / standard / fast | 8 / 12 / 18 m/s |

## Field

| Constant | Value |
| --- | --- |
| Field depth | 6 layers |
| Hit points per block | The round number |
| Spike layer | Every 10th round, hit points doubled |
| Layers generated per round | 1 |
| Advance per round | 1 cell |

## Devices

| Constant | Value |
| --- | --- |
| Laser rate | Roughly 1 every 3–5 layers |
| Scrambler rate | Roughly 1 every 8–10 layers |
| Coin rate | Roughly 1 every 2 layers, at random |
| Laser beam sweep time | 0.3 s |
| Coin cells | A coin occupies a cell, so no block spawns there |

## Anti-loop intervention

| Constant | Value |
| --- | --- |
| Trigger | No ball has hit anything for 5 s |
| Response | Spawn one scrambler on the path of a ball in flight |
| Repeat | Spawn another if it happens again |
| Spawned scrambler lifetime | Until the end of the round |
| Randomised direction | Forward hemisphere only, never toward the launch plane |

## Player

| Constant | Value |
| --- | --- |
| Minimum walkable area | 2.0 × 1.5 m |
| Recommended standing area | 2.5 × 2.0 m |
| Head fade radius | 0.5 m |
| Play reminder | After 30 minutes, dismissible, not repeated |

## Session

| Constant | Value |
| --- | --- |
| Target run length | 20–40 rounds |
| Restart time after a loss | Under 3 s |
| Round length | 10–20 s of shot, plus untimed aiming |
