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
| Ball flight lifetime | 12 s, after which the ball is collected anyway |
| Ball fade before collection | 1 s |
| Aim line reflections shown | 4 |
| Aim line thickness | 7 mm |
| Aim line starts | 25 cm in front of the muzzle |
| Magazine on the gun | Up to 12 balls on a 3-wide rack, one mesh each, drained as the stream fires |
| Balls in flight | Up to 16 markers in a row on the launch pad, 7.5 cm apart, one lit per ball still out |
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
| Cut cubes | From layer 21, 30% of a layer's blocks |
| Slice plane | Through the three corners next to the cut one, so one corner of the cell is gone |
| Solo entrance | 1.6 s for the first cut cube, laser, coin or scrambler of a run |
| Spike layer entrance | 2.4 s, and the announcement plays slower and lower |
| Solo entrance stands | 2 cells in front of the field, in its own column, then joins it |

## Devices

| Constant | Value |
| --- | --- |
| Laser rate | Roughly 1 every 3–5 layers |
| Scrambler rate | Roughly 1 every 8–10 layers |
| Coin rate | Roughly 1 every 2 layers, at random |
| Laser beam sweep time | 0.3 s |
| Coin cells | A coin occupies a cell, so no block spawns there |

## Sound

| Constant | Value |
| --- | --- |
| Impact sounds started per frame | 4 |
| Rising phrase step | +4.5% pitch per successive impact |
| Phrase resets after | 0.35 s without an impact |
| Clips | Impact, shatter, advance, laser, pickup, coin, loss, a flat tone for a round that dealt no damage |

## Material

| Constant | Value |
| --- | --- |
| Impact families | Cheap (1–7 hit points), mid (8–15), dense (16–30), heavy (31 and up) |
| Family voice | A dry click, a wooden knock, a hard dull thud, a heavy low ring, each with its own shatter |
| Spike register | 0.72× the pitch of the same material elsewhere |
| Spike shade | The tier colour at 0.55 / 0.60 / 0.80, so a spike band reads from rounds away |
| Ball appearances | Standard pale blue, Pebble mint, Drift amber, Dart violet, Cannon steel |

## Feedback

| Constant | Value |
| --- | --- |
| Impact flash | 0.14 s on the struck block and at the impact point |
| Impact lights | 4, one per impact, 1.6 m reach |
| Gun pulse | One per impact, not per shot |
| Ball trail | 8 puffs behind each ball, 0.45 of its radius |
| Scrambled ball | Head and trail change colour for the rest of the ball's life |
| Laser beam | 0.05 m thick, fades over 0.2 s after the sweep |
| Collected pickup / coin | Flies to the player at 7 m/s, shrinking over the last two thirds, and lands 0.35 m in front of the head |

## Player options

Set from the settings panel — left controller menu button, or `O` in the desktop preview — and saved with the profile. None of them changes a rule.

| Option | Values |
| --- | --- |
| Aim line | Reflected (the default) or a short 3 m ray with no reflections |
| Line width | 4 mm / 7 mm / 13 mm |
| Line brightness | 0.45× / 1.0× / 1.7× on the line's colour |
| Laser sweep | Standard 0.3 s, or 0.4× that for a calmer sweep |
| Room light | The light a laser and an impact add, at 1.0× or 0.2× |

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

## Session

| Constant | Value |
| --- | --- |
| Target run length | 20–40 rounds |
| Restart time after a loss | Under 3 s |
| Round length | 10–20 s of shot, plus untimed aiming |
| Coin payout per round survived | 1 |
| Space check | One clear-the-area screen before the first round of a sitting, answered once |
