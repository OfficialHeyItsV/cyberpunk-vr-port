# r149 local gameplay build for Cyberpunk 2077 2.50

The public r148 release is the baseline. This build changes the plugin DLL and `r6/scripts/VRConsume/VRWorldConsume.reds` together. It keeps the existing consumable art, wheel choices, bindings, first-use effects and inventory rules.

## Controls

- Aim an empty hand at loose consumable loot, grip and flick toward yourself. The receiving hand uses the same model, fitted pose, opening steps and bite or sip stages as a wheel draw. A short grip can end during flight. Grabbing nearby consumable loot also uses the physical draw.
- Move an unused item behind either shoulder. A strong pulse marks entry. Release grip there to stow it. If you already released the pickup grip, squeeze again and release over the shoulder. Moving out of the zone before letting go keeps normal drop controls.
- The first bite or sip spends the inventory unit. A partly consumed item can be put down and picked back up. Empty containers, loose portions, spent items and neck healing devices cannot create inventory by crossing a shoulder.
- A grip on a nearby dropped item retrieves the same portion. Moving loose props, other thrown consumables and player gunfire can push or spin it while it is down.

## Implementation

Reach checks the item ID at arrival. The transaction moves one unit from an addressable loot owner. For drops with no transaction stock it asks for the native Take action once, only on a matching owner or an identified interaction hub. A denial ends the request. A player quantity increase is required before drawing. A despawned source can still complete an outstanding receipt. A blocked interaction, expired receipt or player change cannot equip a stale item. If the hand becomes unavailable after a successful transfer the item remains in inventory.

The same inventory record can have only one unspent physical representation. A matching unspent unit already held or set down prevents a second pull. Opened inventory-backed items preserve their opened state when stowed. A hand that already holds a weapon, a second part, or a different item cannot accept a new catch.

Shoulder detection uses controller offset from tracked eye height and player body yaw with view fallback. Exit hysteresis suppresses repeated vibration near the edge. No GiveItem or consume action runs on stow.

The shot hook uses the firing weapon's sight-corrected muzzle ray. A bounded queue passes it to the existing toss simulation. The nearest oriented item box responds if a hard world surface does not block the shot. The simulation uses current stage bounds, a lighter response mass for empties, bounded linear and angular impulses, and continuous box sweeps. The hand physics thread publishes numerical bounds for nearby loose props only while targets exist. Their movement can knock a dropped item away. Between two dropped consumables the impulse is reciprocal.

This is a local interaction approximation. A shot uses a single muzzle ray. NPC fire, pellet-by-pellet spread, ricochets, material penetration, breakage and full two-way PhysX contact with every world actor are outside this implementation.

## Verification and rollback

Run these from the repository root with the working Rust compiler on PATH.

```powershell
py -3 -B edition/tests/exercise.py
py -3 -B edition/tests/pickup.py
py -3 -B edition/tests/impacts.py
py -3 -B edition/tests/interaction.py
py -3 -B edition/tests/swipes.py
py -3 -B edition/tests/digits.py
py -3 -B edition/tests/beverages.py
```

The installed-profile REDscript compilation and death hook bytecode check were also run. Automated tests use deterministic game doubles. Actual headset tracking, haptic feel, live loot prompts and physical responses in gameplay still need an in-game check.

For a headset check, pull a can in each hand, try both shoulders, turn your head while stowing and verify one inventory unit. Open a can, take a sip, drop and recover it, then finish and shoot it. Try a second can behind cover and throw a loose prop at the empty. Confirm that a grip near a shoulder with no consumable still draws equipment normally.

To roll back, close the game and restore both changed files from the r148 backup of the same mod. The complete prior MO2 folder was saved before deployment.
