# 14 Tutorial

The tutorial is the first option on the mode-selection screen, before arcade and
endless. It teaches the one-volley loop with fixed fields rather than a generated
run. It has no saved progress and never uses either scored run slot.

## Presentation

Every instruction is a text HUD using the same centred world panel and 3 s hold
as the arcade objective. While an instruction is up, the container and its
panels step aside through the normal interface fade; the equipped gun remains
in hand. The panel is locked 1.2 m ahead and 18 cm below eye level so its centre
matches the headset's perceived screen centre; the text remains geometrically
centred within the panel. When the instruction finishes, the authored field
fades back in. Its
top panel no longer carries the mode, round, timer, score, smashed count or
container fill during the tutorial: those values are hidden and the current
lesson text fills the panel instead, remaining readable throughout the step.
The operation panel still appears only for the lessons that use it.
When a lesson ends, the container keeps that lesson's text for its whole
fade-out. The next lesson, retry, or completion text reaches the top panel only
after the container is hidden and the replacing centred HUD starts fading in,
so the outgoing container never previews the next instruction.

The tutorial uses the ball equipped in the gallery. Each lesson supplies its own
magazine and devices, so gallery device settings do not change the lesson.

## Lessons

| Lesson | Instruction | Field | Pass and retry |
| --- | --- | --- | --- |
| Fire | `使用扳机键开火击碎方块` / `PULL THE TRIGGER TO SHATTER THE BLOCK` | Top tutorial panel only; 10 balls; one 10-HP block | Break the block and let the volley come home. A shot that leaves the block standing restores the same field and 10 balls |
| Pickup | `射击+1以获得额外小球` / `SHOOT THE +1 TO EARN AN EXTRA BALL` | Top tutorial panel only; 1 ball; one `+1` pickup | The pickup and shot ball must both reach the gun. Then the pickup is replaced by one 2-HP block and the magazine becomes 2, without another instruction |
| Extra ball | Same trigger lesson, read from the pickup result | Top tutorial panel only; 2 balls; one 2-HP block | Both balls hit and break the block in one volley. A miss restores the field and 2 balls |
| Bounce | `使用摇杆旋转容器` / `TURN THE CONTAINER WITH THE STICK` | Top tutorial panel plus the operation panel; 10 balls; two 10-HP blocks on a diagonal in one depth plane, about two cells apart | Turn the container for a steep side-face rebound that crosses both targets. Both blocks must break in one volley; otherwise the failure sequence restores them and the 10-ball magazine |
| Laser | `紫色激光会攻击光路上的所有方块` / `THE PURPLE LASER STRIKES EVERY BLOCK IN ITS PATH` | Top tutorial panel plus the operation panel; 10 balls; one three-axis laser; four 10-HP blocks on its X/Y paths | A ball must reach the laser, and all four blocks must break before the volley ends. A miss restores the field and 10 balls |
| Scrambler | `散射器会使小球分散` / `THE SCRAMBLER SCATTERS THE BALLS` | Top tutorial panel plus the operation panel; 10 balls; one scrambler | Reach the scrambler and let every ball come home. The tutorial uses a narrower 45° cone, keeping scattered balls closer to the entry normal so they leave promptly |

The pickup lesson waits for the reward ball as well as the shot. The next block
appears only after both are at the gun, so the extra ball is visibly earned
before it is used.

## Ending

After the scrambler's volley returns, the container and both panels step aside
and the completion HUD says `已完成所有教程 / 解锁新球：细石球 / 可在展馆中切换小球` /
`TUTORIAL COMPLETE / NEW BALL UNLOCKED: PEBBLE / SWITCH BALLS IN THE GALLERY`.
It holds for 3 s, then fades
out and the main menu returns. The completion is saved with the profile, so the
Pebble stays unlocked after a restart.

Every passed lesson plays one positive chime once its full condition is met. A
failed fixed-field condition plays the short refusal knock first, then hides the
container behind `本步骤需要一次射击打碎所有方块` / `CLEAR ALL TARGETS IN ONE SHOT
TO CONTINUE` for 3 s, and only then restores the same field and magazine. The
player can try another line. Pausing still holds the live tutorial; leaving
through the pause menu returns to the title and abandons the tutorial.

## Round rules

Tutorial rounds use the normal aim, trigger, ball flight, device, damage,
rebound and return rules. They differ at the round boundary:

- No field scatter follows a tutorial round.
- No arcade or endless save is written.
- The anti-loop scrambler intervention is disabled, so a lesson only contains
  the devices it explicitly teaches.
- The next field is chosen by the tutorial sequence, not the run generator.
