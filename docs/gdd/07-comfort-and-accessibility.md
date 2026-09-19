# 07 Comfort and Accessibility

## The comfort position

The game has no artificial movement of any kind.

- The player moves by walking, in their real play space, mapped onto the room.
- There is no stick locomotion, no teleportation, no snap turn, no smooth turn, no camera shake and no forced camera movement.
- The camera is never moved by the game. Not for the advance, not for a laser, not for the loss.

This removes the entire class of discomfort that comes from moving the world while the player stands still, and it is the reason the room is designed around the field coming to the player rather than the player going to the field.

## Nothing has a physical presence except the player

- Blocks, devices and balls have no collision with the player. The player can stand inside a block and a ball can pass through the player's body.
- Nothing pushes, blocks, slows or nudges the player.
- The player never needs to duck, weave, lunge or step back.
- Any block or device within about 0.5 m of the player's head fades out locally, so the player can never be blinded by geometry passing through them.

The intent is that the player can stand still, hold a pose and keep their attention on the field. A game that teaches the player to flinch has also taught them to lose their balance, which matters more in a game where the player is free to walk forward into the action.

### Balls passing the player

A ball passing through the player is expected and allowed. It is a strong sensation and it is one of the reasons the room is worth standing in.

- There is no reaction from the game beyond a short directional whoosh, and that is a later polish item.
- There must be no screen shake, no blur, no hit flinch and no sound that implies the player was struck.
- The game must never suggest, mechanically or through feedback, that the player should get out of the way.

## Aiming safety

- The gun can only be aimed into the room's forward hemisphere. Pointing it back into the player's own space is not possible.
- There is no physical action other than holding a pose. The game never asks for a throw, a swing or a fast movement.
- Nothing depends on how hard the player moves, or how fast they react. All difficulty comes from spatial judgement.

The game therefore has no arm fatigue budget and no fitness ceiling. The physical demand is limited to standing and holding the gun steady, which is the lowest demand a VR action game can have while still being about the body.

## Play space

| Requirement | Value |
| --- | --- |
| Minimum walkable area | 2.0 × 1.5 m |
| Standing space, recommended | 2.5 × 2.0 m |
| Seated | Playable, with reduced access to scouting |

- The walkable area matches the player's real play space, so the player cannot walk into anything they cannot see.
- Space setup should be confirmed before the first round of a session, not buried in a settings menu.
- Clear-the-area guidance should be one short screen, not a list the player will click through.

## Seated play

- Fully supported, with no reduction in difficulty.
- Scouting is limited to turning and leaning. This is a real restriction, but a small one: the launch zone is small and the field is in front of the player for the whole run.
- Walking into the field is not possible seated, so the seated player simply loses an informational advantage, not any mechanical access.

## Input variants

| Variant | Notes |
| --- | --- |
| Left or right handed | The gun, the magazine rack and the room's markings mirror |
| One-handed | The gun is aimed with one hand. Two-handed aiming is steadier but never required |
| Alternative aiming input | Aiming by gaze or pointer with the trigger firing, for players who cannot hold a steady pose. It preserves the full game and its difficulty; it only replaces the way the line is chosen |

## Perception variants

- **Colour blindness.** Hit points are carried by the number and by a shape or texture cue, never by colour alone. The game must be playable in monochrome.
- **Low vision.** Block numbers scale with distance rather than being fixed in size, and the aim line's thickness and brightness are adjustable.
- **Hearing.** Every sound that carries gameplay information has a visual equivalent, because sound is a primary information channel here. The advance, the laser trigger, the ball pickup and the loss all need a visible signal.
- **Motion sensitivity.** There is no artificial movement to reduce. The available adjustments are the aim line, the beam sweep duration, and the intensity of the room's lighting changes.

## Session length

- A run is 20–40 rounds. Round length is most of what decides how long that is, so slow ball types produce longer sessions than fast ones.
- There are no forced breaks, no timers and no interruptions between rounds.
- A run can be left between rounds and resumed later. Leaving mid-run does not cost the player anything except the round in progress.
- Coins already collected are banked even if the player quits before losing.
- A single low-key reminder after 30 minutes of continuous play, dismissible, not repeated for the rest of the session.
