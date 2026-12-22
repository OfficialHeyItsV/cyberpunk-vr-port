# Feature register

The first 176 entries come from the r123 native build checklist. Later entries include the script bridge and item changes through r150. See [r177](RELEASE-177.md) for current changes, [r170](RELEASE-170.md) for movement and finishers and [r160](RELEASE-160.md) for leap targeting, directional gestures, overhead climbing, sights and alignment, [r159](RELEASE-159.md) for climbing changes, [r158](RELEASE-158.md) for optics, scanner and Blade Protocol integration, and [r149–r157](RELEASE-157.md) for earlier updates. A recorded feature or a binary marker is not evidence of a headset test.

| Feature | Introduced or revised | Behaviour |
| --- | --- | --- |
| DLL-01 | 0.2.5.9 | Check the port plugin and its native interface. |
| HOL-01 | v259-r57 | Restore holsters after a load or death and rebuild missing pieces. |
| HOL-02 | v259-r57 | A weapon picked from the wheel comes off the body. |
| OPT-01 | v259-r57 | The laser goes out while a sight is aimed through. |
| OPT-01b | v259-r63 | The laser goes out through a gun's built-in sight too (the Ajax's), not only a fitted scope or a sniper rifle. |
| DRV-01 | v259-r57 | Crash and bump haptics while driving, with a switch and a strength slider. |
| LOOT-01 | v259-r57 | Holstered, pointing the controller at a container or body loots it. |
| LOOT-02 | v259-r57 | Holding the trigger shows a laser and keeps the choice open. |
| LOOT-03 | v259-r57 | Recognize pointing anywhere on a locker or wardrobe. |
| LOOT-04 | v259-r57 | Holstered, only pointing opens loot. Pointing back reopens it. |
| LOOT-05 | v259-r57 | A body the trigger's laser meets is outlined and kept. |
| GRP-01 | v259-r57 | Every weapon's grip held by the hand, the trigger finger on the trigger (finger tracking). |
| RLD-01 | v259-r57 | Retain per-item hand poses and magazine cover support through the r102 rebase. |
| GRP-02 | v259-r57 | Preserve alignment across quick swaps. |
| DOT-01 | v259-r59 | Weapon laser dot fixed to the barrel in every frame. |
| DOT-02 | v259-r59 | Laser – a wrong zoom value facing north no longer squeezes the laser to the middle. |
| SMK-01 | v259-r59 | Cigarette and lighter – mouth, light, throw (the lighter tossed with the grip). |
| SMK-02 | v259-r59 | Landing cigarettes throw bright streak sparks (r42 stronger) – the DLL side. The sparks archive is its own install. |
| SHD-02 | v259-r59 | Reading a shard no longer blurs the world. |
| SHD-03 | v259-r59 | A data shard appears in a free hand and must go in at the neck before it is read. Only then the world pauses. |
| SHD-04 | v259-r59 | The shard sits in the closed hand. The ports at the ears, a pulse there. |
| SHD-05 | v259-r59 | Insert with a press and release at the neck. A second shard after a save load works. |
| SHD-06 | v259-r59 | The left stick or D-pad scrolls shard text. |
| SHD-07 | v259-r59 | Opening a shard with a weapon drawn holsters the weapon and puts the shard in that hand. |
| HUD-07 | v259-r59 | The HUD no longer sticks in scanner mode after a quick scan, a shard or a car exit. |
| FOV-01 | v259-r59 | Track the sharp region with gaze and configurable offsets. From r90 onward the upstream foveation path handles calibration. |
| FOV-02 | v259-r59 | Peripheral shading (VRS) that follows the eyes. |
| FOV-01b | v259-r62 | Foveated DLSS part b – the round sharp centre, rings (Zones 3 and 4) each at its own resolution, Ultra performance and Extreme, Show zones. The moved centre keeps its history. |
| FOV-02b | v259-r62 | Peripheral shading (VRS) follows the foveated rings – each ring its own shading rate. |
| SCN-01 | v259-r59 | Scanner – gaze targeting, trigger hold with lock outline. |
| HUD-01 | v259-r59 | Clean HUD (F10 > HUD) – prompts, crouch icon, quick slots and stamina bar hidden. The rest when it matters or looked at. |
| HUD-01b | v259-r63 | Turning the clean HUD on no longer crashes the game (the phone's button read from its own reference). |
| HUD-02 | v259-r59 | Ammo counter on the right wrist, on the skin (default). Option – by the gun, shown when looking down the sights. |
| HUD-04 | v259-r59 | Left forearm readout (the tattoo) – health, the stamina bar under it, RAM, buffs. Its sliders. |
| KEEP-01 | v259-r59 | vrport.ini lines no key of this build takes are kept as they were and written back at each save. |
| RCH-01 | v259-r59 | The reach leaves the link's and the shard's hands alone – each add-on claims the hands it holds (VRHandClaim, a 250 ms lease) and the port's reach honours the claim. |
| NAT-01 | v259-r59 | The natives the CET add-ons call – SetVRHapticPulse (one pulse on one hand) and VRHandClaim (a hand an add-on holds something in). |
| HUD-05 | v259-r60 | Phone on the right hand, cropped to its screen. Holocalls keep their projection. The car and radio lists in the hand. |
| SHD-01 | v259-r60 | Data shards read on the right hand like the phone. |
| HUD-03 | v259-r60 | Watch on the left wrist – minimap, quest tracker, wanted stars, phone, car and radio prompts. |
| MAP-01 | v259-r60 | The map opens only once the palm is rolled up 45 degrees or more, and closes under 35. |
| DOT-03 | v259-r60 | The map no longer vanishes from the wrist mid-fight (a show lost while its place changed hands). |
| SCN-01c | v259-r60 | Scanner – the port's own circle at the target and its depth. |
| PUD-01 | v259-r60 | Puddles and wet surfaces right in each eye (r41's three shader twins in shaders\stereo_eye, the ones 0.2.5.9 lacks. Upstream's own 6ceb2ea336059978 kept). |
| INP-03 | v259-r64 | Left stick click + right stick = D-pad can be turned off (F10 > Controls. Off by default. The old key xr_stick_dpad_chord). |
| SCN-01f | v259-r64 | Scanner – the right trigger's hold stays on its object when the eyes or the head go to another target, until the trigger lets go or the object dies or despawns. |
| SCN-01d | v259-r64 | Scanner – D-pad left / right pick the next target on that side (people, devices, vehicles within 40 m in sight. The line outline. The eyes moving 9 degrees away give the scan back). |
| SCN-01e | v259-r64 | Scanner – while scanning on foot the D-pad does nothing else (left / right pick. Up / down taken too, except that they page the quickhack list while it is up). |
| PUD-02a | v259-r64 | The shader twins' loader logs what each folder gave (files / taken / bad), and each group's first twin built, its first failures and its first bind (to find the tunnel's reflections). |
| HUD-02b | v259-r64 | The ammo counter by the gun is the old one (10 cm, 7.5 cm above the weapon hand, shown while looking down the sights) – F10 > HUD > Ammo counter > By the gun. |
| RLD-10 | v259-r64 | The revolver's cylinder shuts by a flick as before the update, a sideways snap or a wrist roll, with F10 > Physical reload > Revolver flick-close sensitivity. |
| PUD-02b | v259-r64 | F10 > Stereo > Per-eye shader fixes (test) – each per-eye shader fix switchable for the session, to find a one-eye difference in place. |
| GLS-01 | v259-r65 | Glass the same in both eyes with ReFRACT 1.5.1 and Blur Begone 2.6.0 on (the tunnel glass's one-eye shadow) – the corrected copies of the two mods' 162 glass shaders in shaders\screen_fx, each with the mods' seen-from-behind test placed by its own eye's numbers (F10 > Stereo > Per-eye shader fixes > Screen effects switches them). |
| GLS-02 | v259-r66 | No hitch the first time a kind of glass is drawn – the corrected glass shaders of shaders\screen_fx (GLS-01) are built with their pipelines, when the game makes them, not at their first draw (the port's log says once which shader folders are built that way). |
| SUN-01 | v259-r67 | Sun shadows that hold still as the head turns, in the headset and on a flat screen (a building's face that lit up when looked at off-centre. Sunlight showing indoors at the edge of view) – every sun shadow range is fitted from the camera outwards, so the port's by-distance pick never reads a part the game left empty (the port's log says so once). |
| CAM-01 | v259-r68 | The view holds still when a weapon fires, in the headset (Archangel's fanning shoved the view back and forth through a burst. Every gun's shot pushed it back, from 3.5 cm for a pistol to 12 cm for a revolver and 16 cm for a double-barrel shotgun) – while a shot's animation plays, the camera's bone is kept where it stood before the round, forward and sideways, for every weapon and both hands, then eased back. Its height stays the body's, and a slide, a jump, a ladder or getting in or out of a vehicle lets go at once (the port's log says so once, and once per burst how far the shots would have moved the view). |
| CAM-02 | v259-r69 | The game's camera kick stays off for every gun after a death or a loaded save, in the headset (every gun's kick came back after any load in the same run of the game, until a restart) – the kick is set off again on each gun in hand every second and after every load, on the gun's item and on the gun itself (the port's log says so once, once per gun after each load, and once if the game still turns the view on a round). |
| MEL-01 | v259-r71 | Melee strikes are physical, by how hard the swing is (PLANCK-style) – a light tap does a quarter of the weapon's damage, a full swing its own, a very hard one up to 1.6 times. The blow's force (the hand's speed times the weapon's weight, more with both hands) asks the game for a flinch, a hit, a stagger or a knockdown, within the game's own limits. A blow that kills or knocks out sends the body along the swing, a swing through a body on the ground moves it. The hands' vibration grows with the force (F10 > Controls > PHYSICAL MELEE, each with its switch. The port's log says so once and for the first hits). |
| MEL-02 | v259-r71 | A melee weapon stops on bodies, and a fast swing carries through (the weapon phased through people with no reaction) – a club, a hammer or a blade in the hand stops on a person's body as the empty hand does, and the hit lands where the hand is. A swing at the carry-through speed or faster (3.5 m/s at first) catches on the body for 40 to 90 ms, then goes through. A blade thrust tip first still goes in, so stabbing and a lodged blade work as before (F10's two switches and a slider. The port's log says so once and for the first contacts). |
| MEL-03 | v259-r71 | The struck body part reacts to the blow – the arm, leg, head or chest a melee hit lands on is knocked along the swing and comes back within 0.45 s, further the harder the blow (an arm up to 20 cm, the head or the chest 11 cm, a leg 8 cm), on top of the enemy's own reaction. A hand that takes hold of that person takes over at once (F10's switch and strength slider. The port's log says so once and for the first hits). |
| MEL-04 | v259-r71 | A melee hit counts on the body part the weapon crossed – a club's or a fist's hit keeps only the hit shape nearest the path the weapon swept (head, arm, leg or torso), as a blade's already did, so its damage, the reaction and a wound go there. A protection layer in front of it keeps every shape, as before (F10's switch. The port's log says so for the first hits it changes). |
| PORT-26 | v26-r72 | Every feature above runs on the port's 0.2.6 (our r57 to r71 stages, r70's left out, carried onto 0.2.6's source and built from it – 0.2.6's own new parts in the DLL too). |
| SUN-03-OUT | v26-r72 | Restore stock sun shadow depth and remove the experimental adjustment. |
| FOV-02c | v26-r72 | Peripheral shading that follows the eyes (FOV-02) keeps working on 0.2.6 – while it is on, its map shades the engine stereo frame and 0.2.6's new rate foveation stands aside. With it off, 0.2.6's rate foveation runs (the port's log says which, on each change). |
| MEL-05 | v26-r72 | A touch is not a strike – a melee weapon that touches or leans on someone attacks them only at the strike speed or faster (2 m/s at first. A slower touch only touches). F10 > Controls > PHYSICAL MELEE has its switch, a slider and a count of touches too slow to strike. The port's log says so for the first few. |
| MEL-06 | v26-r72 | An enemy staggers along the blow – a hit from their left side staggers them to their right and the other way round (the game turned the reaction by the combo step's record, not by the way the arm swung). F10's switch, and the last blow's way. The port's log says so for the first hits. |
| MEL-07 | v26-r72 | A melee hit that lands plays its own sound, a blade's or a blunt weapon's, on flesh or on metal (robots, drones, mechs), louder the harder the blow, never a swing through the air – four slots, the files blade_flesh, blade_metal, blunt_flesh and blunt_metal (.mp3, .ogg or .wav, up to six takes each) in cyberpunkvrport\lua\CyberpunkVRPort_MeleeSounds. MP3 through Windows' own Media Foundation. F10's switch, volume, the files found and a button to look again. The port's log lists the files once and the first hits. |
| MEL-08 | v26-r73 | Every melee hit that lands is heard and felt – a hit the game reports with its attack as another object (the effect's copy, which r72 matched by an address a later copy could take) or on a second person the swing met finds its swing again by the person struck, so its sound, its vibration, its force's reaction, the stagger along the blow and its push all happen (r72 dropped such hits silently). F10 > Controls > PHYSICAL MELEE has its switch and a count. The port's log says so for the first few and every two minutes. |
| MEL-09 | v26-r73 | A stronger hit vibration and a louder hit sound – the vibration 0.45 to full for 60 to 180 ms by the blow's force (r71 – 0.3 to full for 30 to 100 ms), times F10's Hit vibration strength (0.25 to 2). The game's own hit sound played a second time on V so it stands out (F10's switch). The hit sound files' volume up to twice their own level (1 at first). |
| MEL-10 | v26-r73 | A blow throws a body a quarter as far – the push strength starts at 0.5 (r71 – 1. A thrown body's travel grows with the square of the push, and Ragdoll Physics Overhaul passes the port's push on whole to every part in reach), and a blow pushes once – the swing going on through the body it just took down adds nothing (r71 and r72 pushed it twice). F10's slider and a count. The port's log says so for the first few. |
| MNT-01 | v26-r74 | The Mantis Blades slide out as the arm straightens and back in as it bends, like the game's own telescoping blades – by the angle at the elbow (upper arm to forearm, 180 a straight arm), the game's idle length (about 31 cm from the hinge) at 45 degrees or less, full length (the attack's, about 57 cm, where r59 to r73 always held them) from 135 degrees on, in proportion between. F10 > Controls > MANTIS BLADES has the switch (off – always full length, as before), both angles and each blade's length now. The port's log says so once a session. |
| MNT-02 | v26-r74 | Finger tracking poses the hands with the Mantis Blades out – the tracked fingers (the gloves' layer, which posed the player's base pass only) are put on again in the arm cyberware's pose, and the blades' skinned finger chain takes them, which it did only with the controllers' gestures (r59 to r73 kept the game's grip). Not for a hand holding something. F10 > Controls > MANTIS BLADES has its switch and says which hands are tracked now. The port's log says so once a session. |
| MNT-03 | v26-r75 | The Mantis Blades' two hinges open with the arm's reach. |
| MNT-04 | v26-r75 | The game's block with the Mantis Blades (its melee state Block or Deflect, reported each frame) folds the hinges to the guard and slides the blade's sections all the way out, as the game's own block has it, eased in and out over 0.15 s. F10 > Controls > MANTIS BLADES has the switch (off – the block changes nothing) and says whether the game's block is on. The port's log says so the first time in a session. |
| MEL-11 | v26-r76 | Use body contact at low swing speeds when the physical melee setting is enabled. |
| MEL-12 | v26-r76 | A barely moving blade does not strike and a slow push does not stab – a short contact stroke's speed is the blade's motion no faster than the hand's own (a turn of the wrist swung a katana's tip past the strike speed and struck), and a blade pushed tip first is a thrust (its boxes off people, so it goes in) only from the strike speed (2.0 m/s at first. It was 0.8 m/s), so a slower push stops on the body. F10 has the switch (off – the blade tip's speed and 0.8 m/s, as before). The port's log tells the first ten pushes. |
| MEL-13 | v26-r76 | Restore the original game audio with per-event volume control and layered impacts. |
| MEL-14 | v26-r76 | F10 > Controls > PHYSICAL MELEE kept between launches – every switch and slider of the section (16 switches, 9 sliders, the volumes among them) written to cyberpunkvrport\config\physical_melee.ini when one changes (at most once a second) and read at launch. A button puts the section back to its defaults. Never vrport.ini. The port's log says what was read and saved. |
| MEL-15 | v26-r77 | A blow throws a body a quarter as far again. |
| MEL-16 | v26-r77 | A downed enemy can be finished. |
| MEL-17 | v26-r78 | Dead bodies can be struck. |
| MNT-05 | v26-r79 | The Mantis Blades' reach comes from the real hand's distance to the body. |
| MEL-18 | v26-r80 | The Mantis Blades stop on bodies as a melee weapon in hand does. |
| MEL-19 | v26-r80 | Both Mantis blades strike at once, each hit matched to its own arm. |
| MEL-20 | v26-r80 | The knife throw is kept and followed to its launch. |
| MNT-06 | v26-r81 | The Mantis Blades' reach measures the hands against the arm saved in vrik_calibration.ini from launch (r80's play – MNT-05 never ran, 'no calibrated arm length yet', though the file held a 58.1 cm arm, because its load never marked the arm measured. So the drawn arm's elbow, held back at a body by the physics hand, drove the blades) – MNT-05 takes the arm a T-pose or a height gave this session, else the saved one, at launch and after every load. Only MNT-05 reads it (the port's arm-bone scaling is as before). F10 > Controls > MANTIS BLADES says (saved arm) in the hands' readout, and the port's log names which arm measured the hand (or that there is none, neither saved nor given this session). |
| MNT-07 | v26-r81 | The Mantis blade's visible tip and back for its hit boxes. |
| MEL-21 | v26-r82 | Steady against dead bodies. |
| MEL-22 | v26-r82 | The melee and the knife throw start over after a load or a death's reload. |
| MEL-23 | v26-r82 | The Mantis Blades never pass through bodies. |
| MEL-24 | v26-r82 | The whole Mantis blade that is out is its hit box. |
| MEL-25 | v26-r82 | A weapon pressed on someone moves the part it presses. |
| MNT-08 | v26-r83 | The Mantis Blades go by the elbow's bend from launch. |
| MEL-26 | v26-r84 | A thrown knife flies until it hits something. |
| MEL-27 | v26-r84 | V is not shaken by strokes on a dead body. |
| CAM-03 | v26-r85 | A strike on a dead body does not shake the view. |
| LOOT-06 | v26-r85 | No loot pointer while driving. |
| MEL-28 | v26-r85 | The thrown knife's log tells true distances (r84's play gave every knife 2634 to 2668 m out, its distance from the world's origin) – each throw's knife is followed from where it was let go (the throw's own origin), its first hit told by its distance from there, and a projectile put away at the world's origin ends the flight instead of counting as a place it flew to. |
| CAM-04 | v26-r86 | The view stays steady on dead-body strikes after a death and every load. |
| MEL-29 | v26-r86 | No automatic counter attack after a deflect. |
| MEL-30 | v26-r87 | The deflect's slow motion without its counter attack. |
| MEL-31 | v26-r88 | The deflect's counter attack refused for V every time. |
| HUD-05b | v26-r88 | The hook slots for every hook again (HUD-05's car and radio lists in the hand among them) – the port's script hooks had 256 slots, all taken since r84, so r84 left BaseModalListPopupGameController.Close unhooked and r86 its OnPlayerAttach too (the log's "no slot left"). Now 512, and the port's log tells how many are in use once the hooks are in. A play's log has no "no slot left" line. |
| MEL-32 | v26-r88 | The deflect's and counter attack's log lines only with the launcher's DEBUG. |
| LOG-01 | v26-r89 | The laser's zoom lines and the watch buttons' list only with the launcher's DEBUG. |
| DOT-02b | v26-r89 | The zoom's fields looked for, only with the launcher's DEBUG – DOT-02 reads MAIN's field of view at ctx+0x90 and its projection scale at ctx+0x214, offsets that no longer hold them (every view refused in every play log from r63 to r87, "0 taken", so the zoom stays not known). With DEBUG ticked the view that passes for MAIN is written to the log whole (its first 1,536 bytes as 32-bit words, in one line through the plugin's log, which the stereo log's 1,023-byte cut does not touch) with the camera's own zoom (shared[28]) and whether MAIN is pinned by identity, when the camera's zoom moves by more than 0.05 and every 10 s otherwise, at most 120 times a launch. It changes nothing (r90 reads the zoom from what it finds). |
| PORT-27 | v27-r90 | Every feature above runs on the port's 0.2.7. |
| TKD-01 | v27-r90 | Takedown mod's button prompt is back – CET mods hear the player load (OnGameAttached / OnDetach) again. |
| FOV-03 | v27-r91 | Foveated DLSS runs again with DLSS Dynamic. |
| DOT-02c | v27-r92 | The laser's zoom read where the game keeps it now. |
| SCN-01g | v27-r93 | The scanner follows the eyes as it did before 0.2.7. |
| MEL-33 | v27-r94 | No crash at the first strike after a load or a death's reload. |
| LOAD-01 | v27-r95 | No crash as the world unloads at a load or a death's reload. |
| GPU-01 | v27-r95 | The overlay's GPU monitor survives a graphics driver reset. |
| BOOT-01 | v27-r97 | No crash at boot when a module goes away while the port reads it. |
| VEH-01 | v27-r97 | Align the view with the seat on vehicle entry. |
| VEH-01b | v27-r98 | The enter animation ends on the seat's eyes. |
| CLD-02 | v27-r100 | Correct the left eye cloud composite view ray and prevent a cloudless strip. |
| LOG-02 | v27-r101 | The port writes the lines of play only with the launcher's DEBUG. |
| PORT-285 | v285-r102 | Carry the local features onto the upstream 0.2.8.5 base. |
| SLO-01 | v285-r103 | Both Mantis blades strike in the Sandevistan. |
| CAM-05 | v285-r103 | No body shake when the Mantis blades strike in the Sandevistan. |
| MAP-02 | v285-r103 | The VR menu's 3D map does not crash the game when its view has no settings record (after the map's camera switch) – the game's read of the record is guarded. |
| MAP-03 | v285-r104 | The VR menu's 3D map does not crash the game in its 3D view. |
| CMP-01 | v285-r105 | On a computer in use the game's cursor follows the main hand's ray. |
| CMP-02 | v285-r105 | A white laser from the pointing hand while a computer is in use. |
| CMP-03 | v285-r105 | The pointing hand's trigger is the click on a computer's screen. Every other control stays. |
| CMP-04 | v285-r105 | A computer's screen is kept painted at its finest level while a script asks. |
| CMP-05 | v285-r106 | The hand's laser and pointer also work while a scene has V's body pose suspended. |
| CMP-06 | v285-r106 | On a computer's screen the game's cursor is at the laser's end. |
| CMP-07 | v285-r106 | Every use of a computer writes a start line and an end line to the port's log without the launcher's DEBUG (two lines a use, every use. Every other line of play stays DEBUG only, as LOG-02 has it) – the start line names the device (class and entity id), its screen (terminalui) with the hit shape's vertex count, the bound mesh (class and path hash) and the table's row, the window's size, maxInteractionDistance as stored and its override flag, the picking limit, V's scene tier, whether the view pose is written (view fresh yes or no) and so the ray's source (the arms, or the controller on the game's camera), and the menu mode. The end line has r105's counts (frames with the laser, frames on the screen, cursor answers written, the last refusal, trigger clicks) with the screen updates held painted (CMP-04), the frames by the ray's source, the picks by picker, the cursors moved and the largest move, and the first and the last sample on the screen (the pick's kind, the ray's source, origin and direction, the contact, the hit uv, the cursor as picked and as written, the window's size and the row applied). |
| WHL-02 | v285-r106 | Computer Anywhere's computer is on the VR weapon wheel, right of the cigarette. |
| WHL-03 | v285-r107 | The computer chosen on the VR weapon wheel opens Computer Anywhere's screen in front of the head without the tablet scene, the arms free. |
| MEL-34 | v285-r108 | Flash and Thunderclap (and the Relic) leap work with physical melee, from the port's 0.2.9 (#397), on game 2.50. |
| INP-04 | v285-r108 | Clicking the left stick (L3) while the off-hand holds a two-handed foregrip or carries a weapon no longer drops the two-handed grip, from 0.2.9. |
| CHD-01 | v285-r108 | The cyberware chord (L3 + left grip) triggers the Sandevistan / Iconic cyberware and combat gadgets reliably, from 0.2.9. |
| CAM-06 | v285-r108 | A turret on a moving vehicle (Act 2 "Lightning Breaks", q104, Panam's car) turns with the vehicle instead of drifting opposite to its heading, from 0.2.9. |
| VEH-02 | v285-r108 | Getting back on a bike after a crash or a fall no longer faces V backwards, from 0.2.9. |
| RLD-11 | v285-r108 | LMG drum magazines (Defender, MA70) no longer disappear from the hands during a reload, from 0.2.9. |
| WPN-01 | v285-r108 | Lexington recoil and haptics retuned for its rapid automatic fire, from 0.2.9. |
| FG-01 | v285-r108 | Frame generation fixes from 0.2.9 (#412), on game 2.50. |
| RLD-12 | v285-r109 | The revolver's rounds stay in the open cylinder as the gun moves. |
| MEL-35 | v285-r110 | The Flash/Thunderclap (and Relic) leap lands on the enemy, not in front of it. |
| MEL-36 | v285-r110 | While blocking with a blade and the Reflexes perk Bullet Deflect, a faint white dot shows where deflected bullets go. |
| MEL-37 | v285-r111 | Deflected bullets and the deflect dot go along the headset's straight-ahead line, where the eye-tracker calibration dot is drawn. |
| GRD-02 | v285-r112 | Enemies' bullets hit V again when nothing is blocking. |
| SHOT-01 | v285-r112 | Add diagnostic logging for damage that did not register. |
| MEL-38 | v285-r113 | Really fast melee swings strike. |
| MEL-39 | v285-r113 | A melee hit's sound plays in a long fight. |
| MEL-40 | v285-r113 | Every melee hit that does damage is felt. |
| EKV-02 | v285-r114 | The left stick's click, held, is published for scripts. |
| FOV-04 | v285-r116 | The eye-tracked sharp centre keeps up with the eyes with frame generation on. |
| LOG-03 | v285-r117 | All logging off unless the launcher's DEBUG is on, but for failures and crashes. |
| PACE-01 | v285-r118 | The game's own Maximum FPS no longer holds the game while the port does. |
| PACE-02 | v285-r118 | Align tracking predictions for head and hands to whole display periods between game ticks. |
| PACE-03 | v285-r118 | Preserve SteamVR frame order when frame generation is disabled. |
| PACE-04 | v285-r119 | The frames' wait for their display cycle is let out again after SteamVR passes a cycle over. |
| CON-01 | v285-r120 | Draw supported items into the correct hand with a model-specific grip. |
| CON-02 | v285-r120 | Advance one stage per mouth approach, apply effects on first contact, and deduct one inventory unit on completion. |
| CON-03 | v285-r120 | Replace consumed geometry or lower the liquid level after each portion. |
| CON-04 | v285-r120 | Stow via wheel or press grip to drop a carried item. A recoverable item retains its remaining portions. |
| CON-05 | v285-r120 | Food and drink from vendors and bars, and what a scene gives V, come into V's hand. |
| CON-06 | v285-r120 | Draw a healing device at the neck with grip. Activate an inhaler at the mouth with trigger, or seat the injector and squeeze trigger as described in CON-58. |
| WHL-04 | v285-r120 | The VR wheel's arc has food and drinks between the cigarette and the computer, each opening a second arc of what V carries. |
| NEU-01 | v285-r120 | A draw on the VR cigarette asks the Neuralware add-on for neural capacity. |
| CON-08 | v285-r121 | Food that is eaten looks bitten into and eaten down, never smaller. |
| CON-09 | v285-r121 | What is left of a bitten food has its bitten side at the mouth. |
| CON-11 | v285-r122 | A drink's hole lies over the thumb. |
| CON-12 | v285-r122 | Alcohol a vendor serves is held as its glass. |
| CON-13 | v285-r122 | Every food and drink is held as the thing its inventory picture shows. |
| CON-15 | v285-r123 | Use the Blender and WolvenKit item collection, including separate packaging, label and finish materials. |
| CON-16 | v285-r123 | Containers have a separate liquid surface and the liquid level decreases with every sip. Clear glass, ice, a snake pick and a lime wedge. Larger, more translucent ice in the three cocktails. |
| CON-17 | v285-r123 | Expose food as packaging opens. Reduce the serving after each bite and leave an empty tray or container when appropriate. See [credits](CREDITS.md). |
| CON-18 | v285-r123 | Take both prototype pills or all three other pills together with one final item action. Items 201, 202, 203 and 206. |
| CON-19 | v285-r123 | Updates CON-06. Grip at neck, grasp the barrel. Inhaler needs a fresh trigger near the mouth. A tip-first press seats the injector. See CON-58 for the new trigger action. Game charges, cooldown and restrictions still apply. |
| CON-20 | v285-r123 | Recover a dropped item with a compatible free hand. Keep its stage and effects. Unfinished items leave inventory on expiry. |
| CON-07 | r120–r124 | VRConsume bridges inventory actions, vendor events and staged consumption. |
| CON-21 | r124 | Confirm entry with one pulse per target. Use trigger to open or take food, grip to take the syringe and grip again to release a carried item. |
| CON-22 | r125 | Squeeze and release grip to drop a carried item. Pickup, pause and changing items cancel pending drops. Detached covers follow trigger release. Stronger item pulses distinguish proximity from activation. |
| CON-23 | r126 | An entry cue and a pulse at each button edge. The first release keeps detached objects in hand. Repeat with the same button to release them. |
| CON-24 | r126 | Grasp zones for 171 designs, separate medical contact targets, plunger travel and the health monitor effect on successful injection. |
| CON-25 | r126 | Native liquid volumes for 94 containers and an original opening sound for 24 tabbed cans. |
| CON-26 | r127 | Hold grip continuously for equipped neck devices. Entry, draw and first release each pulse. The Health Booster syringe keeps the two-cycle rule. |
| CON-27 | r127 | Rest the kit across the palm. Use joint limits for consumable thumb poses and seat the syringe thumb pad on the moving plunger. |
| CON-28 | r127 | Integrate liquid with the walls on 48 models. Allow extra wave and wall clearance on all 94 liquid volumes. |
| CON-29 | r127 | Play a single opening sound for each can, crown, stopper or screw-top bottle. |
| CON-30 | r128 | Fit the palm and fingers of both hands to 244 catalog entries, two healing devices, 92 parts and 87 changing grips. Support both plunger positions. |
| CON-31 | r128 | Use trigger to take the kit syringe. Use grip to transfer carried items or recover resting items and detached portions. Preserve progress and effects. |
| CON-32 | r128 | Select enclosed liquid geometry by gravity and remaining volume. Keep coffee and latte colors distinct behind glass. |
| CON-33 | r128 | Start short haptic events on the first available output frame and skip unused intervals across the port. |
| CON-34 | r129 | Charge one unit on the first accepted portion. Keep later sips, bites and served sushi pieces on the same physical item through transfers and recovery. |
| CON-35 | r129 | Resolve 169 named records to dedicated world entities and use the catalog models for matching purchases. Preserve generic fallback behavior for unknown items. |
| CON-36 | r130 | Keep 20 original world appearances. Use the approved VR models for 149 records, including the newly wrapped bars. |
| CON-37 | r130 | Detach 14 bar seals, extract two Moonchies treats and sip Omniflave after removing the right tab. |
| CON-38 | r130 | Fit moving fills to 124 vessel interiors. Hold seven lidded surfaces still. Keep the Hooch shell consistent and remove baked coffee foam. |
| CON-39 | r130 | Correct Toomato reverse print, Soulhiker portrait and all four pizza rims across three stages each. |
| CON-40 | r131 | Use reverse faces on opaque hand surfaces and continuous split buns on all five hot dog variants. Keep local game resources in a separate private archive. |
| CON-41 | r131 | Tear open Shwabshwab and take three termite gummies separately. Tear a Burrito XXL wrapper with the right trigger and transfer the food to the right hand. Keep the wrapper discardable. |
| CON-42 | r131 | Select matching grain and liquid geometry for each Trailerbrew angle at all three volumes. Darken Kopi Kadal. |
| CON-43 | r131 | Center the Pitorro bars and resize the Pingo Pálido artwork. Update Baalbek Arak and all three booster labels. Give Capacity Booster metallic red lettering. |
| CON-44 | r132 | Play one opening sound per successful tear or cap removal. Use the first crunch for each accepted pepper chip, with a fallback to the normal eating cue. |
| CON-45 | r133 | Remove Hot Roddy’s cap, or tear the SOOP and SynthSnack tabs. Check the direction and position of the exposed spout for each sip. |
| CON-46 | r133 | Play the health monitor effect and the game’s inhaler sound after successful Black Lace, AssKick and Oxy Booster use. |
| CON-47 | r133 | Draw a supported world item with Eat, Drink or Consume. Spend a unit on first use. Keep ordinary pickup intact. |
| CON-48 | r134 | Build and verify the private texture archive for 21 cans, three coffee cups and eight bottle labels. |
| CON-49 | r134 | Face the opening toward the player when grasping a drink. Align the sleeve print with the can tab and add sip lids for Matapang and Coffee. |
| CON-50 | r134 | Use translucent amber bottle glass and a dark brown wet surface for all three 21st Stout volumes. |
| CON-51 | r135 | Present printed food and medication packaging in either hand. Keep tear ends accessible and the grip fixed to the hand after pickup. |
| CON-52 | r136 | Use fitted contacts for each hand and stage. Preserve orientation and input state when removing a wrapper. Select the closest supported turn on pickup. |
| CON-53 | r137 | Separate liquid color from shell tint for Bolshevik and Ab-Synth. Use opaque fills with smooth glass at every sip and while set down. |
| CON-54 | r138 | Remove patterned reflections from 31 translucent liquid materials and from the inside walls of 24 matching bottles. Preserve the exterior glass color and printed artwork. |
| CON-55 | r147 | Ship 38 updated drinks with their labels, glass, openings and liquid stages. The patch supplies all 39 replacement textures. |
| CON-56 | r148 | Riveted pull tabs on 24 cans, a hinged drinking panel and a recessed finger rest. |
| CON-57 | r148 | Refresh 30 labels including four NiColas, both Spunky Monkey flavors and both Broseph wraps. |
| CON-58 | r150 | Seat the healing injector, press trigger for one dose, then pull away to remove it. The thumb follows the press. |
| CON-59 | r150 | Give one short pulse per hand on entering pickup range. Leave and return to feel it again. |

## Mantis Blade traversal in r159

- Each deployed blade can hold the wall independently. A planted blade adjusts its angle and extension while the controller moves.
- Pull down to climb, alternate hands and catch a ledge when there is headroom. Retraction, tracking loss and grip release clear the corresponding hold.
- Move along a wall with one hand or slide with both. A quick push and release jumps away from the wall. A stronger push while looking away can trigger the optional backflip.
- For an aerial dive, look down while airborne, hold grip and thrust the blade on that side downward. A blocked dive that times out far from its target cannot deliver a remote impact.

## Changes in r160

- The weapon trigger locks Flash and Thunderclap onto a visible enemy with a gold chest marker and a single pulse. The leap preserves the selected target through release.
- The direction of a trigger-held flick controls whether each Mantis Blade opens or folds. The two hinges animate in sequence without scaling the skinned joints.
- Grip alone plants a blade. Add trigger on the same hand while off the ground to run. Entry momentum, a sideways pull or your gaze chooses the direction. Jump steers with your head, banking an inward aim away from the wall. Slide detection requires sustained movement. Overhead grips support wall-to-ceiling transfers and hand-over-hand travel.
- The VR port initializes attachment reticles independently of trigger pressure and keeps strict body alignment during interruptions in locomotion tracking.

See the [controls, technical changes and verification](RELEASE-160.md).

## Changes in r161 through r166

- Blade contact uses tracked hand motion and retains a single hit per stab. A flick clears katana blood. Trigger input drives sword blocking, knife grip changes and throw preparation.
- Mantis traversal adds wall kicks, a 3.52-second run, hand-driven climbing depth, planted feet, two-arm launches and ledge clearance checks. A deliberate two-arm pose guards against attacks.
- Flash and Thunderclap can target unaware enemies and use distance-aware arcs. The port guards against automatic landings taking control and restores heading after scripted scenes.
- Injectors lock to the contact site and require a fresh press. The VR input layer reports a continuous left stick click to Enhanced Kerenzikov.
- World UI projection and settings persistence work with 2.50. Overlay fence checks and GPU telemetry handle device loss. Optional integrations address job markers, charge extensions and melee gore.

See the [release notes, downloads and known limitations](RELEASE-166.md).

## Changes in r167 through r169

- [r167](RELEASE-167.md) added a free-arm Mantis Blade alongside a gun or katana, wall kicks, persistent heat and blood, and gesture finishers.
- [r168 and r169](RELEASE-169.md) restore one air jump after a wall kick and add a curved katana glow. Gesture finishers protect the player and hold the target in place for up to four seconds. They support repeated stabs, arm cuts, a one-hit head finish and up to eight strikes.
- [Controls and settings](INSTALL.md#blade-controls-and-tuning) cover gesture speed, hit count, contact resistance and Hybrid mode.

## Changes in r170

- [Gesture finishers](RELEASE-170.md#gesture-finishers) allow up to ten strikes over five seconds. Hybrid is disabled even when an older settings file enables it.
- Look toward your next landing as you press Jump. Wall runs follow shallow bends and use the body’s distance from the wall. Long locked leaps leave more space between you and the target.

## Changes in r171

- Shoulder stow feedback no longer repeats after a momentary tracking loss. Releasing the grip without a tracked hand cannot stow an item.
- Interrupted gesture finishers release their reservation on living targets. The same five-second and ten-hit limits apply.
- See [session, rendering and test changes](RELEASE-171.md).

## Changes in r172

- [Executions](RELEASE-172.md#executions) default to half speed. The physical knife finisher shares the protected combo with the paired katana and Mantis Blade gesture. Confirmed strikes use the melee impact sounds for the equipped blade.

## Changes in r173

- A long frame during physical movement updates the body baseline. Pausing against a wall retires unspent motion without pushing the player forward on resume.
- Fast katana return swings can use matching tracked samples when the game tick is shorter than the actual motion. The contact and target checks remain in force.
- [Session cleanup and rendering safeguards](RELEASE-173.md#engineering) protect against late callbacks, interrupted executions and reuse of a capture still being read.

## Changes in r174

- A fast katana swing can finish a glancing cut if the first contact did not land. A successful cut still consumes that swing’s claim on the target.
- Physical hand blending counts elapsed time once across closely spaced animation updates. Motion along a wall is kept separate from pushing into it.
- Turning off the in-game VR menu frees the two stick clicks for gameplay. Closing the separate settings panel still waits for the controls to return to neutral.
- World registration handles callbacks during setup. The photo and save-thumbnail hook preserves the processor flags returned by the game.

## Changes in r175

- [Katana executions](RELEASE-175.md#executions) start on a confirmed trigger-held slash or stab. The opening hit counts as the first strike and can finish immediately on head contact. Bladerunner rank 3 still applies.
- Only Mantis Blades can open the combo with a two-handed forward thrust. Knife controls and thrown finishers are unchanged.

## Changes in r176

- [Physical shards](RELEASE-176.md#physical-shards) supersede the earlier wrist reader. The box is in the left hand, the shard in the right. Messages use the port's reader after insertion. Money and skill rewards wait until loading finishes.
- Pick up a dropped box with left grip and a used shard with right trigger. Reloading the same spent shard cannot repeat a reward.
- Thirteen distinct case designs identify messages, encrypted data, money, Solo, Headhunter, Netrunner, Shinobi, Engineer, perk points, attribute points, cyberware capacity, carrying capacity and other training.

## Changes in r177

- [Wrist link](RELEASE-177.md#wrist-link) uses the socket position and orientation on supported access points. The two side-mounted antenna ports and the underside of the large router now seat the plug along the visible connector. Unknown models keep the existing slot placement logic.

## Changes in r178

- [Mantis wallrunning](RELEASE-178.md#wallrunning) keeps the running hand in control through lighter grip pressure, contact with the other blade and outward wall bends. Look toward your landing to steer a wall jump.
