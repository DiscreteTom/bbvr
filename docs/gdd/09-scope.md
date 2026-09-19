# 09 Scope

## First playable build

The goal of the first build is to answer one question: **is aiming a single locked line into a three-dimensional field of blocks actually interesting?**

In:

- The room, the launch zone, the gun, and the gun appearing only inside the zone.
- Aiming, the aim line, one trigger pull firing the whole magazine, and the locked direction.
- Ball flight with no gravity, no energy loss and no ball-to-ball collision.
- Ball collection at the launch plane, and the round ending when the last ball returns.
- The endless field: everything advances one cell per round, one generated layer per round, gaps in every layer, an always-empty far plane.
- The round-based hit point curve, including spike layers.
- Full cube blocks only.
- One device: the laser, all three variants.
- The anti-loop scrambler intervention.
- Score, the loss, and a restart in under three seconds.
- The advance sound and basic impact feedback.

Out:

- Cut cubes.
- Coins, the shop and ball types; the first build uses one standard ball.
- Scramblers as field content, and ball pickups beyond the guaranteed one per layer.
- Balls passing the player, and the whoosh.
- The solo entrance beat for new block types.
- Anything that carries between runs.

## Second phase

- Cut cubes, and the readability rules that go with them.
- Coins and coin devices.
- Scramblers as generated field content.
- The shop: coins, the end-of-run payout, and buying and equipping balls.
- Ball size and speed variants, and the first set of appearances.
- The solo entrance beat for new block types.

## Third phase

- Balls passing the player, with the directional whoosh.
- A larger catalogue of ball appearances and impact sound families.
- Additional device types.
- An optional spectator view of the room for a second screen.

## Constraints that apply to every phase

- No win condition is ever added. The game is endless by design.
- Nothing ever retreats. The field only moves toward the player.
- Damage per impact stays at 1 forever.
- The magazine has no maximum.
- No artificial movement is ever added to the player.
- Nothing may be added that makes the player want to dodge.
- No other game title appears in the build, the store page, or these documents.
