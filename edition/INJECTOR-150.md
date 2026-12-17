# Healing injectors and pickup feedback · r150

This local build for Cyberpunk 2077 2.50 includes [the r149 pickup changes](PICKUP-149.md).

## Healing injector

1. Equip a healing injector. Squeeze grip near your neck and keep holding.
2. Approach your body or the opposite arm tip first. A pulse marks insertion. The tip stays at that spot as the body part moves slightly.
3. Squeeze trigger after contact to press the rear button. If you arrived with trigger held, release it first. A successful press uses one charge and plays the healing feedback. Further presses during the same insertion cannot spend another charge.
4. Pull straight back about 4.5 cm to remove it. Withdrawing before a successful press cancels the attempt. Release grip to drop the device.

The thumb moves against a fixed rear button. A large sideways movement frees the wrist, as does lost tracking. The game still checks charges, cooldown and healing restrictions. Retry a refused dose with a fresh squeeze when available.

The inhaler still uses trigger at the mouth. The separate health kit syringe still uses contact.

## Picking up a set-down item

Each free hand gets one 54 ms pulse on entering reach. Holding still, small tracking movements and overlapping pickup targets should stay quiet. Leave the area for at least 80 ms and return for another tap. Grip retrieves the item with its remaining portions.

## Verification

Automated checks cover both hands, early trigger presses, a refused dose, movement and withdrawal, grip release, lost tracking, adjacent pickup targets and repeated hover frames. Blender mesh checks cover the ready pose, the press and the thumb movement between them. Confirm the feel and alignment in a headset.
