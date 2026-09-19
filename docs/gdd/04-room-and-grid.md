# 04 Room and Grid

## The room

- The room is a sealed rectangular chamber. A ball inside it can never leave.
- The room has no gravity, for anything. Balls travel in straight lines, and blocks and devices float on the grid.
- The player stands on the floor at the back of the room and moves by walking.
- There is nothing in the room except the field and the launch zone marking. No scenery, no props, no furniture.

The room is the game board. Its surfaces are what turn a straight line into a repeating path, and they are what make a bad shot merely inefficient rather than wasted.

## Dimensions

All dimensions are constants, listed in [10-tuning-values.md](./10-tuning-values.md). The table below describes what each one does rather than fixing it.

| Constant | Effect when increased |
| --- | --- |
| Room width | More cells across, so a layer holds more material |
| Room height | Same, vertically |
| Room depth | More rounds before the field reaches the launch plane |
| Cell size | Bigger openings, so balls pass through them more easily, and fewer cells overall |
| Field depth | More material between the player and the far side |
| Launch zone position | How much empty floor the player has in front of them before the run can end |

Two derived numbers matter more than the raw dimensions: how much material a layer holds, and how many advances the room supports before the field reaches the launch plane.

## The grid

- The field sits on a grid covering the room's full cross-section: floor to ceiling, wall to wall.
- There is no gap around the field and no need for one. The player never has to go around it, because it comes to the player.
- A cell is either empty, or holds one block, or holds one device.
- The plane of cells against the far wall is never populated, so the far end of the room always contains clear space.

## Player movement

- The player walks physically, in their real play space, mapped onto the room.
- There is no stick locomotion, no teleportation and no artificial turning.
- The walkable area is the near end of the room, from the back wall forward as far as the play space reaches.
- The player is not restricted to the launch zone. They may walk out of it, and they may walk forward into the field once the field has advanced close enough.

### Walking into the field

This is intended and should be supported, not prevented.

- Blocks and devices have no physical presence. The player can stand inside them.
- Balls have no physical presence either, and pass through the player without interacting.
- Standing inside the field is the best way to watch how a shot behaves, and to see the structure of the gaps from the inside.
- Any block or device within a short distance of the player's head fades out locally, so the player can never be blinded or enclosed by geometry.

### Why leaving the launch zone is worth doing

Stepping out of the launch zone costs the gun, so it costs the ability to fire. The return has to be real.

- **Lateral offset.** A couple of metres to the side changes what is visible through a gap by a meaningful amount.
- **Height.** Crouching and standing tall let the player look up into the underside of the field and down into the top of it.
- **Proximity.** As the field advances, the near face gets close enough to walk up to, and then into.

The value of leaving the launch zone grows through a run. In the first rounds the field is far away and stepping out is almost pointless. Once it is close, walking into it is the difference between guessing and knowing.

## The launch zone

- A marked rectangle on the floor at the back of the room.
- Marked with a floor pattern and a faint column of light so it is visible from anywhere in the walkable area, including from inside the field.
- The gun exists only while the player stands inside it.
- The **launch plane** is the front face of the launch zone. Blocks crossing it end the run. Balls crossing it travelling backwards are collected.

The launch plane is the single most important line in the room. It is the finish line, the collector, and the player's own boundary, all at once.

## The surfaces

- The far wall, the floor, the ceiling and both side walls are bounce surfaces.
- The back wall behind the player is not. No ball reaches it, because every ball is collected at the launch plane first.
- Bounce surfaces are identical in behaviour, and should be dark and matte so they do not compete with the field.
- The floor carries the launch zone marking. These are the only markings in the room.

## Cameras

There is no camera control for the player. The room is seen from wherever the player's head is, and that is the only view of it in the game.

An external spectator view exists only as an optional second-screen presentation of the same room.
