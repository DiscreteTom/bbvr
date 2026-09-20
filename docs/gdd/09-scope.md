# 09 Scope

## First playable build

The goal of the first build is to answer one question: **is aiming a single locked line into a three-dimensional field of blocks actually interesting?**

In:

- The room, the launch zone, the gun, and the gun appearing only inside the zone.
- Aiming, the aim line, one trigger pull firing the whole magazine, and the locked direction.
- Ball flight with no gravity, no energy loss and no ball-to-ball collision.
- Ball collection at the launch plane or at the end of the ball's flight lifetime, and the round ending when the last ball returns.
- The endless field: everything advances one cell per round, one generated layer per round, gaps in every layer, an always-empty far plane.
- The round-based hit point curve, including spike layers.
- Full cubes, and cut cubes once the design brings them in.
- One device: the laser, all three variants.
- Coins and scramblers as generated field content, and the guaranteed ball pickup in every layer.
- The anti-loop scrambler intervention.
- Synthesised sound: impacts with a rising phrase, the advance thud, lasers, pickups, coins and the loss tone, panned by position.
- Score, the loss, and a restart in under three seconds.
- A temporary HUD line standing in for the readouts that have no physical form yet.
- Cut cubes: one corner sliced off, and the ball deflected at an angle when it reaches the cut.
- The shop, ball sizes and speeds, and the coins that pay for them.
- Ball trails, and a scrambled ball that changes colour for the rest of its life.
- A laser's beam sweeping the lines it cleared, and a collected pickup or coin flying to the player.
- A clear-the-area screen before the first round of a sitting.
- Either hand can aim the gun.
- A settings panel for the aim line (reflected or short), its width and brightness, the laser sweep time, and how much light the room's events add.
- The solo entrance a new type gets: one of them arrives alone ahead of its layer, stops, and joins the field, with a spike layer staged at a larger scale.
- Four material families, each with its own impact and shatter, spike material one register lower, and a look of its own for every ball type.
- A physical readout for balls in flight: a row of markers on the launch pad, one per ball still out.

Out:

- Blocks that print their own hit points.

## Third phase

- Additional device types.
- More ball appearances and impact sound families beyond the first catalogue.

## Constraints that apply to every phase

- No win condition is ever added. The game is endless by design.
- Nothing ever retreats. The field only moves toward the player.
- Damage per impact stays at 1 forever.
- The magazine has no maximum.
- No artificial movement is ever added to the player.
- Nothing may be added that makes the player want to dodge.
- No other game title appears in the build, the store page, or these documents.
