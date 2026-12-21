# Revision history

These are development milestones. Later changes supersede earlier controls. Use the [current controls](README.md) for r173. See [the r173 release notes](RELEASE-173.md). The repository history starts at the upstream base, with the accumulated project changes grouped into source, asset and runtime commits.

| Revision | Change |
| --- | --- |
| [r173](RELEASE-173.md) | Preserve body alignment after hitches and blocked motion, follow fast katana reversals and guard world and renderer handoffs. |
| [r172](RELEASE-172.md) | Execute with a held knife, hear blade impacts during protected combos and use half-speed timing by default. Reduce brightness changes in screen-space reflections during head turns. |
| [r171](RELEASE-171.md) | Keep shoulder feedback stable over brief tracking loss. Release interrupted finisher targets, guard session cleanup and verify frame resource ownership. |
| [r170](RELEASE-170.md) | Extend gesture executions to five seconds and ten hits. Disable Hybrid. Steer wall jumps with head direction, follow wall bends and land long lunges farther from the target. |
| [r169](RELEASE-169.md) | Extend gesture reach to 3 meters. Add player protection, a new sound and up to eight hits at 15% world speed. One head hit ends the combo. |
| [r168](RELEASE-169.md#what-changed-since-r167) | Restore the air jump after a wall kick, rebuild the katana glow, stabilize the finisher target, support repeated stabs and arm cuts, and add native Berserk visuals. Included in r169. |
| [r167](RELEASE-167.md) | Introduce Hybrid mode, wall kicks, gesture finishers, persistent katana heat and blood, and portable builds. |
| [r166](RELEASE-166.md) | Double wall-run time, add a Jump kick and two-arm boosts, improve ceiling depth and ledge catches, refine the climbing stance and allow locks on unaware enemies. |
| r165 | Protect charged leap landings, restore heading, validate katana follow-through, reverse knife spin direction and animate wall running and climbing. |
| r164 | Increase blade retention, open the hand during knife turns, extend the leap search and arc, use the native charge sound and restrict hybrid blades. |
| r163 | Improve trigger-driven knife grips, injector seating and Mantis reach. Add the new lock graphic, charge cue, Neuralware duration patch and GPU safeguards. |
| r162 | Restore stick-hold cancellation and sword blocking, refine Mantis guarding and traversal, gate injector activation and add HUD and melee compatibility work. |
| r161 | Verify blade penetration and withdrawal on both hands, prevent duplicate damage and stop continuous katana blood effects. |
| [r160](RELEASE-160.md) | Lock Flash and Thunderclap to a visible enemy, animate directional blade gestures, support ceiling traversal, refine wall runs and slides, restore attachment reticles and stabilize head alignment. |
| [r159](RELEASE-159.md) | Plant the visible Mantis Blade tips, stabilize hand-over-hand climbing and slides, and improve jumps, ledge catches and aerial dives. |
| [r158](RELEASE-158.md) | Backport compatible changes through 0.3.1.5, integrate Blade Protocol, improve scanner controls, protect occupied hands and align native sight marks. |
| [r157](SCANNER-157.md) | Select by gaze, recover head aim after tracking loss and handle brief scanner report gaps. |
| [r156](SCANNER-156.md) | Use scanner locks through security cameras, vehicle seats and remote cars. Separate driving from scan inputs. |
| [r155](SCANNER-155.md) | Keep the scanner, outline and quickhack list on the same target and cycle through overlapping targets. |
| [r154](CONTACT-154.md) | Move the hammer grip lower, track the head through turns, separate strikes per hand and scale melee damage and recoil with speed. |
| [r153](CONTACT-153.md) | Recover fast katana cuts using per-hand XR history between game updates, including cyberware slow motion. |
| [r152](CONTACT-152.md) | Match delayed blade poses to tracked wrist turns and distinguish return cuts from tracking jumps. |
| [r151](CONTACT-151.md) | Improve katana contact, weapon wheel pointing, physical crouching, Pitorro stowing and permanent food upgrades. |
| [r150](INJECTOR-150.md) | Seat the neck-slot injector and press trigger for a dose. Give one pulse when each hand enters pickup range. |
| [r149](PICKUP-149.md) | Equip pulled consumables, stow unused items over either shoulder and let loose objects and shots move dropped consumables. |
| [r148](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r148) | Rebuild 24 can lids, revise 30 labels and integrate both Broseph portraits into one wrap per bottle. |
| [r147](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/tag/cp2077-2.50-r147) | Bundle the new artwork for 38 drinks and update their models and liquid stages. |
| [r143](CONTACT-143.md) | Check the katana through its swing arc at every roll angle and add local recoil to confirmed blade contacts. |
| [r142](SWIPES-142.md) | Register fast return swipes, improve full-length sword contact and refresh the laser after the game updates the weapon. |
| [r141](FALLS-141.md) | Restore immediate physics and address overlapping death callbacks and premature resting poses in slow motion. |
| [r140](INTERACTION-140.md) | Revise wheel selection, aiming overlays and contact timing. The temporary animation delay was removed in r141. |
| [r139](BACKPORT-030.md) | Backport compatible port features to game 2.50 and revise room-scale body alignment. |
| r138 | Remove the reflective liquid textures from 31 drink bottles. Smooth the glass on 24 and the transparent backing behind 11 labels. Preserve sip levels and bottle tints. |
| r137 | Give Bolshevik clear glass and a smooth opaque amber-brown fill. Restore translucent green glass on Ab-Synth and make its green liquid visible. |
| r136 | Refit both hands against the item meshes, including open wrappers, shrinking bags, loose portions, the healing devices and the syringe. Limit pickup rotation to tested positions. |
| r135 | Orient food and medication labels on pickup and transfer. Correct left-hand wrapper and tube grips and refit Moonchies and Burrito XXL packages. The local 3D viewer now shows both hands using the runtime poses. |
| r134 | Bundle locally verified drink maps, align openings and labels on pickup, add two sip lids and separate 21st Stout’s dark beer from its amber glass. Check the installed archives against the active profile. |
| r133 | Route world Eat, Drink and Consume choices through the wheel’s physical handoff. Add a removable angled coffee cap, tearable SOOP and SynthSnack tabs and directional sip checks. Add healing feedback to the three inhaled medications. |
| r132 | Give 40 tearable packages a tear sound, five metal crowns a bottle-opening sound and 21 caps and lids a short pop. Use the first crunch for each accepted pepper chip. Keep can tabs and fitted stoppers unchanged. |
| r131 | Add three Shwabshwab and three Burrito XXL packages with left-hand support and right-trigger opening. Use 155 VR world appearances and keep 14 original. Add reverse faces to opaque surfaces, connect the split hot dog rolls, center the Pitorro gauge, adjust Pingo Pálido and redraw Baalbek, Capacity Booster, RAM Jolt and Stamina Booster. Darken Kopi Kadal coffee. Synchronize Trailerbrew grain with the liquid surface. |
| r130 | Select 149 VR world appearances and preserve 20 vanilla models. Add 14 tearable wrappers with new Sojasil and Mr. Whitey prints. Extract Sour Planet or Moonchies Original from separate pouches. Add Omniflave’s tear tab and five flavor tabs. Update Toomato and Soulhiker, close all pizza crusts, contour moving liquids through three fills and hold lidded drinks static. |
| r129 | Run the full game action on the first accepted bite or sip. Keep the remaining portions on the physical item independently of inventory. Use catalog models for vendor purchases and 169 named world item records. |
| r128 | Fitted both hands across the full catalog and separate parts. Added trigger pickup for the syringe, hand transfers and nearby recovery without a timer. Let portions keep their parent item while it rests. Changed the controller pulse timing for short events. Replaced displaced fills with enclosed, gravity-selected volumes for 131 vessels at all sip levels. |
| r127 | Changed equipped neck healing to hold-to-use. Reoriented the kit on the left palm and the syringe across the curled fingers. Constrained thumb poses and tracked the plunger with the thumb pad. Rebuilt liquid geometry and glass ordering. Replaced the can recording and added distinct stopper, metal crown and twist-cap sounds. |
| r126 | Added two-cycle handling and distinct press and release pulses. Adjusted grips across the catalogue and added device finger targets, injector feedback, a can crack and 94 liquid volumes. |
| r125 | Carried items drop on grip release after a fresh squeeze. The pickup grip keeps the item in hand. Caps still fall on trigger release. Strengthened item cues for proximity, pickup, opening, use and release. |
| r124 | Added per-hand trigger edges, grip toggles, contact cues, palm and fingertip checks, independent medkit and syringe handling, and one-shot feedback for each interaction zone. Included VRConsume in the main patch. |
| r123 | Replaced inventory-picture props with 502 packed mesh stages across 171 designs. Added ten physical medications, two-handed Pitorro, staged openers, separate ice and liquid, first-contact effects, six-piece sushi trays, body contact and recovery of dropped props. See [item catalogue](CATALOG.md). |
| r122 + r122a | Every named food and drink is held as a model made from its wheel picture (CON-13). A can's opening sits over the thumb (CON-11). Alcohol bought from a vendor is held in its glass, from the wheel as its bottle (CON-12). The new archive (CON-14). |
| r121 + r121a | Food looks bitten and eaten down instead of shrinking (CON-08). The bitten side turns to the mouth (CON-09). 19 eaten-stage meshes in a new archive (CON-10). |
| r120 | VR eating and drinking – food and drink on the wheel (WHL-04), held in the hand (CON-01), three bites or sips with the item's effect (CON-02), visibly consumed (CON-03), put away or thrown (CON-04), vendors, bars and scenes put the item in the hand (CON-05), inhaler or injector taken from the neck (CON-06), a cigarette draw gives Neuralware capacity (NEU-01). Plus script mods convr2 (CON-07) and neuvr2 (NEU-02), section 8. |
| r119 | Frame queue drain with frame generation – frames no longer pile up behind a cycle SteamVR holds (PACE-04). Off switch – an empty file `cvr_no_queue_drain.txt` beside the game exe. |
| r118 | Sporadic judder fixes – the game's Max FPS set 10 % above the headset rate while the port paces (PACE-01, so it shows 66 with frame gen at 120 Hz). Hand aim stepped in whole display periods (PACE-02). Frames taken in order without frame gen (PACE-03). |
| r117 | With DEBUG off the DLL writes only failure and crash lines (LOG-03). The matching script round logvr1b went in at 1:12 PM (section 8). |
| r116 | The eye-tracked sharp DLSS centre re-reads the gaze at the DLSS evaluate, so it keeps up with the eyes with frame gen on (FOV-04). |
| r115 | Enemy shots land on male V with Phantom Liberty from every side – a new archive with the game's real bullet-catch capsule for that player body (HIT-01). No DLL change. |
| r114 | A held left stick click is published in shared slot 176 for scripts, and a click held 0.25 s or more in slow motion does not sprint on release (EKV-02). Used by the Kerenzikov patch (section 8). |
| r113 | Very fast melee swings count (MEL-38). Hit sounds keep voices in long fights (MEL-39). Every damaging melee hit is felt (MEL-40). |
| r112 | A stuck IsBlocking or IsDeflecting stat is taken off V, so enemy bullets hurt again when nothing is blocking (GRD-02). A log of why shots at V did no harm (SHOT-01). |
| r111 | Deflected bullets and the deflect dot follow the headset's straight ahead, not the lowered aim ray (MEL-37). |
| r110 | The Flash or Thunderclap leap ends 0.35 m from the enemy (MEL-35). A faint white deflect dot while blocking with Bullet Deflect (MEL-36). |
| r109 | Revolver rounds ride the open cylinder instead of lagging a frame (RLD-12). |
| r108 | Fixes from the official 0.2.9 (which needs game 2.51) backported to 2.50 – the Flash, Thunderclap and Relic leap with physical melee (MEL-34), L3 keeps the two-handed grip (INP-04), the cyberware chord uses the game's own activation (CHD-01), vehicle turrets turn with the vehicle (CAM-06), no backwards bike after a crash (VEH-02), LMG drums stay in the hand (RLD-11), Lexington recoil (WPN-01), frame generation recreate fixes #412 (FG-01). Left out because they need 2.51 – Smart-Link brackets and assist, the ricochet line. |
| r107 | The computer picked on the VR wheel opens like the hub entry – the screen in front, no tablet animation (WHL-03), with script round ddvr16 (ANY-05). |
| r106 | The hand laser and pointer on every computer, also while a scene holds V's pose (CMP-05). The cursor where the laser meets the drawn picture (CMP-06). A start and end line per computer use (CMP-07). Computer Anywhere on the VR wheel (WHL-02). |
| r105 | A white laser from the main hand moves the cursor on in-world computers and the trigger clicks (CMP-01 to CMP-03). A screen a script asks for is kept at full detail (CMP-04). |
| r104 | The 3D map's other unchecked reads of its view settings guarded (MAP-03). |
| r103 | Both Mantis Blades strike in the Sandevistan (SLO-01). View held through melee hits in slow motion (CAM-05). The VR menu's 3D map crash (MAP-02). |
| r102 | **Rebase onto the port's 0.2.8.5** (PORT-285). Every feature of ours kept, the port's version kept where both had one. Base mod becomes CyberpunkVRPort-0.2.8.5 with its loader in a Root Builder root folder. |
| r101 | The port's play lines and probe files only with the launcher's Debug on (LOG-02). |
| r100 | The weather patch's cloud fix moved into Beta patch UPDATED – no cloudless band around the sky when the head tilts (CLD-02). |
| r99 | Trial cloud tile fix CLD-01, reverted before CLD-02. |
| r98 | Vehicle view recentred as V starts getting in, so the animation ends at the seat's eyes (VEH-01b). |
| r97 | Rare crash at game start in the XInput import patch (BOOT-01). View settled on the seat in vehicles (VEH-01). |
| r96 | Added the independent CyberFall wall-jump menu. |
| r95 | No crash as the world unloads at a reload (LOAD-01). The NVIDIA monitor survives a driver reset (GPU-01). |
| r94 | No crash at the first strike after a load or death (MEL-33). |
| r92 + r93 | Laser zoom read at the game's new offsets (DOT-02c). Scanner eye gaze at the frame's target time (SCN-01g). |
| r91 | Eye-tracked foveation back with DLSS Dynamic (FOV-03). Base mod becomes 0.2.7. |
| r90 | **Rebase onto 0.2.7** (PORT-27), plus a quieter log (LOG-01, DOT-02b) and the takedown prompt fix (TKD-01). |
| r89 | First 0.2.7 attempt. Its parts went into r90. |
| r88 | Deflect counter attack always refused (MEL-31). 512 script hook slots (HUD-05b). Counter log lines DEBUG-only (MEL-32). |
| r87 | The deflect's slow motion alone, without the counter (MEL-30). |
| r86 | Dead bodies steady after a load (CAM-04). No automatic counter after a deflect (MEL-29). |
| r85 | View held through strikes on dead bodies (CAM-03). No loot pointer while driving (LOOT-06). Knife throw log (MEL-28). |
| r83 + r84 | Mantis Blades by elbow bend (MNT-08). Thrown knife flies until it hits (MEL-26). V not shaken by strokes on a body (MEL-27). |
| r81 + r82 | Mantis reach from the saved calibration arm (MNT-06), blade tip and back hit boxes (MNT-07). Steady against bodies (MEL-21), melee after a reload (MEL-22), blades never pass through bodies (MEL-23), whole blade is the hit box (MEL-24), pressed weapon moves the part it presses (MEL-25). |
| r79 + r80 | Mantis reach from the real hand's distance (MNT-05). Blades stop on bodies (MEL-18), both blades at once (MEL-19), knife throw kept (MEL-20). |
| r78 | Dead bodies can be struck (MEL-17). |
| r77 | Push halved again (MEL-15). Downed enemies can be finished (MEL-16). |
| r75 + r76 | Mantis hinges open with reach (MNT-03, MNT-04). Slow weapons stop on bodies (MEL-11), strike from arm speed (MEL-12), the game's own 241 melee sounds (MEL-13), F10 melee settings kept (MEL-14). |
| r74 | Mantis Blades extend with arm reach (MNT-01). Finger tracking with blades out (MNT-02). |
| r73 | Every landed melee hit heard and felt (MEL-08), stronger vibration and louder hits with F10 settings (MEL-09), quarter push (MEL-10). |
| r72 | Moved to 0.2.6 (PORT-26), carried MEL-05 through MEL-07 and FOV-02c, and removed SUN-03. |
| r71 | Physical melee – weapons stop on bodies, force sets damage and reaction (MEL-01 to MEL-04). |
| r70 | Sun shadow depth per head direction (SUN-03). |
| r69 | Camera kick off on every gun after any load (CAM-02). |
| r68 | View held still when a weapon fires (CAM-01). |
| r67 | Sun shadow ranges fitted from the camera out (SUN-01). |
| r66 | Corrected glass shaders built at pipeline creation (no first-draw hitch). |
| r65 | 162 corrected glass shaders of ReFRACT and Blur Begone, same in both eyes (GLS-01). |
| r64 | Scanner D-pad picks and steady hold, revolver flick-close slider, link plug square to side ports, F10 switches for the tunnel shadow. |
| r63 (with r62) | Foveated rendering part b, the HUD crash fix, the laser off through built-in sights. |
| r61 | The add-ons in Beta patch UPDATED – the personal link (VRLink) and shard box (VRShardBox) as Cyber Engine Tweaks mods with their scripts and archives, and the smoking archive (31 items). |
| r60 | 7 more DLL items, r41's per-eye puddle shaders. |
| r59 | 20 of our old features rebuilt in the 0.2.5.9 DLL. |
| r57 | **First install of the Rust port setup** – our own build of 0.2.5.9 in the new mod Beta patch UPDATED, with the holster, driving haptics, sight laser, loot, grip and reload rebuilt in Rust (14 items, DLL-01 to GRP-02). |
| r58 | The right stick click must be held 0.4 s to look behind while driving, so racking a slide no longer turns the view (INP-01, the rear-view hold input file). |
| r56 | No orange magazine left floating after a quick weapon switch. |
| r55 | Reload by hand while driving. |
| r53 | The data link cable drawn smooth instead of visible cylinders. |
| r54 | The revolver cylinder in the right place during a manual reload. |
| r52 | Link vibration, plug and shard box holds, an option to hide the game's "Jack In" prompt. |
| r51 | Nine headset findings in the link and the shards. |
| r50 | The personal link and the shards by hand made to work. |
| r49 | **First install through the gate** (checklist 93 items) – link and shard Lua files. |

## Early builds

The pre-r49 Lua work included holster recovery (r37), stereo puddles (r41), landing sparks (r42), grip alignment (r43–44), per-item manual reload poses (r45), sight-dependent laser visibility (r46), the physical personal link (r47) and shard insertion (r48). Earlier releases lack an individual change register. See the [feature register](FEATURES.md) for the surviving runtime features.
