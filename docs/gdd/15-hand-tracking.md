# 15 Hand Tracking

BBVR uses OpenXR hand tracking alongside its controller controls. The feature
turns a tracked bare hand into a physical cue in the play space and gives the
player a direct way to turn the cube container in the same way the thumbstick
does.

## The virtual hand

- The engine enables `XR_EXT_hand_tracking` when the runtime advertises the
  extension and creates trackers for the supported hands.
- Each active hand is drawn as a block-built palm and fifteen finger bones.
  The blocks follow the runtime's joint positions, so opening the fingers,
  curling them and rotating the wrist are visible in the scene.
- An open hand is unlit cyan so it remains legible against the dark circuit
  room. The whole block hand turns red as soon as BBVR recognises a pinch.
  It has no collider and cannot block a ball, laser, panel ray or menu.
- A hand is shown only while the runtime reports it active. Hand tracking and
  controller tracking may coexist; the controller-driven game remains
  available in the same session.
- When a tracked hand replaces the old off-hand marker, the marker cube is
  hidden so there is only one hand-shaped cue at that pose.

## Turning the container

- The gesture begins when the thumb tip and index fingertip touch or come close
  together. BBVR compares only those two joints against a threshold relative to
  the hand's palm-to-knuckle span. The middle, ring and little fingers are
  ignored, whether open or curled.
- Starting the pinch captures the wrist's current orientation.
- While the pinch remains closed, the frame-to-frame rotation delta is split into
  yaw and pitch. Yaw turns the container left/right and pitch tips it up/down,
  exactly as the two axes of a thumbstick do.
- Deltas are accumulated instead of being measured from the pinch's starting
  orientation. The container can therefore keep turning beyond ±180° without
  snapping back or stopping at a wrist-angle limit.
- The turn is incremental, not a replacement. It therefore composes with a
  simultaneous stick turn and never restores an old captured container angle.
- Separating the thumb and index fingertips releases the turn and leaves the
  container where it stands. The next pinch begins from the container's current
  orientation.
- Losing hand tracking releases the gesture immediately and leaves the container
  at its last valid rotation.
- The gesture is available during a run, matching the stick. With a menu,
  briefing, pause, failure or summary panel up the container holds still.
- The atmospheric room, user interface and player rig keep their existing
  relationship. `cube::update` places the rig from the container's new rotation
  later in the same frame.

## Reach and comfort

- The hand follows the full tracked stage pose and is not attached to the
  camera.
- The wrist rotation is one-to-one with the container rather than amplified, so
  the player can make small corrections without overshooting.
- Rotations smaller than the calibrated wrist-jitter deadzone are ignored.
- The gesture works with either hand. If both hands pinch, the left hand is the
  active turn until it releases; only one hand turns the container at a time.
