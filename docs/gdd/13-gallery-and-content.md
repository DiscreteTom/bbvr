# 13 Gallery and Content

## Why there is a gallery

The gun and the room stay the same from one run to the next; the content that
goes into them is earned by playing. The **gallery** is the title screen's
collection and loadout view. It shows every ball, gun, and device in the
catalogue, whether it is unlocked, and what the player currently has equipped or
switched on.

## The exhibition wall

- The gallery is opened from the mode-selection screen.
- It stands where the title interface stood and returns there when closed.
- The displays form a shallow concave arc in front of the player, like a small
  exhibition wall rather than a flat list.
- Every display is one recessed cell with a world-space model in it and the
  same one-hit-point cube control used by the rest of the menu below it.
- Balls, guns, and devices share the wall. The first row is the ball catalogue;
  the second row holds the guns followed by the devices.
- The gun's laser doubles as the hover readout. Pointing it at an item shows its
  name, description, current state, and either how to unlock it or the action
  its cube performs.
- Ball entries also show their exact diameter and speed. Locked items remain
  visible but are dimmed.
- A cube under a locked item does nothing when struck; the readout names the
  condition instead.
- A ball or gun cube equips that item. A laser or scrambler cube toggles it on
  or off. The guaranteed `+1` pickup is always enabled and has no switch.

## Balls

All balls deal one hit point per impact. They differ in model, size, speed, and
the description shown in the gallery.

| Ball | Diameter | Speed | Character | Unlock |
| --- | --- | --- | --- | --- |
| White | 42 mm | 1.8 m/s | The balanced default ball | Available from the first launch |
| Pebble | 26 mm | 1.8 m/s | Small enough to thread one-cell gaps | Finish 1 arcade run |
| Drift | 50 mm | 1.2 m/s | Large, slow, and easy to follow | Finish 2 arcade runs |
| Dart | 34 mm | 3.0 m/s | Small and fast; rounds resolve quickly | Finish 3 arcade runs |
| Cannon | 98 mm | 1.6 m/s | Wider than a cell; needs two-cell openings | Finish 5 arcade runs |
| Draclyn | 46 mm | 2.3 m/s | Black engine ball with cyan axis rails | Break every block in the title's `BBVR` |

The equipped ball is used for the next run and for the recalled pickup's return
flight.

## Guns

Gun choice is cosmetic. It does not change the muzzle, the shot, the magazine,
or any rule.

| Gun | Character | Unlock |
| --- | --- | --- |
| Standard | The compact dark starting gun | Available from the first launch |
| Draclyn | A long gun with cyan rails and a dark engine grip | Break every block in the title's `BBVR` |

The gun in the player's hand and the translucent marker left at a shot's origin
both use the equipped model.

## Devices

Devices are unlocked by finished arcade runs. The first launch has only the
guaranteed `+1` pickup.

| Device | Character | Unlock | Switch |
| --- | --- | --- | --- |
| `+1` ball | White ball; worth one more ball from the next round | Available from the first launch | Always enabled |
| Laser | Fires along one, two, or all three axes | Finish 1 arcade run | Can be enabled or disabled |
| Scrambler | Scatters a ball within an 80-degree cone | Finish 2 arcade runs | Can be enabled or disabled |
| Golden mystery ball | Rare future-content placeholder | Future update | Locked placeholder |

An unlocked device is enabled when it is first earned. Its gallery switch can
turn it off again, and that choice persists. Disabled lasers and scramblers are
not generated in either mode. The `+1` pickup and the anti-loop intervention are
not affected by these switches.

## The white pickup

- The pickup is the same white as the standard ball.
- It keeps the `+1` marker that says what it gives.
- When struck, the pickup leaves the cell and becomes a dimmed copy of the
  player's currently equipped ball model. That recalled-looking copy flies home
  to the gun.
- The arrival still adds one ball to the next round's magazine.

## The title's BBVR

- The word `BBVR` above the floating menu is built from small one-hit-point
  blocks rather than a text label.
- The menu ball can strike and remove each block. The title blocks are also
  valid targets for the menu laser and aim highlight.
- Breaking the final block permanently unlocks the Draclyn ball and gun for the
  profile.
- The unlock is independent of arcade finish count and survives a restart.

## The golden mystery ball

- It is a gold device reserved for a future random ball or gun reward.
- It has a 0.01% chance to appear in a round's scatter.
- Reaching it consumes it and plays the mystery discovery placeholder. No
  reward is granted in this build.
- The roll is independent of whether optional lasers and scramblers are enabled.
