# Cyberpunk VR 2.50 · Beta Patch r167

**[Download the r167 MO2 ZIP](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r167/CyberpunkVR-2.50-r167-MO2.zip)** · [Install and build instructions](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r167/edition/INSTALL.md) · [Full controls](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r167/edition/README.md#controls)

Use Cyberpunk 2077 PC **2.50** and [VR Port 0.2.8.5](https://github.com/dariulone/cyberpunk-vr-port/releases/tag/0.2.8.5). Keep your existing 2.50 loader. Install the ZIP as a fresh MO2 overlay with higher priority than the base port and disable older overlays.

## Wall running

1. With a Mantis Blade out, jump alongside the wall or climb until your feet are clear. Hold grip at the wall to plant one blade.
2. Add the same hand’s trigger. Look along the wall or pull the controller sideways opposite your direction of travel. You can also carry speed into the wall from a parallel jump.
3. Hold both controls to run for up to 3.52 seconds. Releasing trigger lets you return to a grip-only hold. Press Jump during the run or within 0.20 seconds of leaving it. Release grip before the next catch.

The run uses the 120% reference pace, checks the wall at three heights and looks ahead across short seams. A wall jump now gets a charged-strength push up and away immediately. Momentum carries through the descending half of the arc until landing or returning to takeoff height. Two-hand climbing launches and the existing ground and aerial dash controls remain separate.

## Hybrid mode

Install Mantis cyberware. Hold a gun or katana in one hand and leave the other free. Hold the free hand’s trigger and flick outward to deploy its blade. Hold trigger and flick inward to fold it. A climbing grip suppresses the toggle. The free blade can strike, parry, deflect, climb and run while the weapon remains equipped. The native paired blades retain their articulated wrist motion, with corrected motion axes and frame-rate-independent damping.

## Gesture finishers

With Bladerunner rank 3, draw a katana or Mantis Blades. Weaken a hostile until the finisher marker appears. Face that enemy within about two metres. Release **both triggers and both grips**. Start with your hands near your chest, then push both forward together.

During the slow-motion window, slash again to chain hits. Aim at an arm to sever it or strike the head to finish early. The default window ends after five follow-up strikes or four seconds. [Tuning options](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r167/edition/INSTALL.md#blade-controls-and-tuning) cover time scale, hit count, contact resistance, Hybrid mode and blade motion.

## Katanas and heat

The main ZIP includes an original eight-stage heated edge and three levels of blade staining. Standard, iconic and modded weapons classified as `Wea_Katana` use the katana contact, parry, deflection, blood and flick-cleaning paths without a Mantis implant. Heat and blood follow each item through holstering and hand changes, cooling and drying over time. Native thermal blades including Errata keep their own fire effect.

Friction heat can add thermal damage and an 8–35% ignition chance above the heat threshold. Hot blades evaporate blood with a steam cue. Water contact checks the tip and midpoint. The [optional visual companion](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/blob/cp2077-2.50-r167/edition/INSTALL.md#optional-blade-visuals) uses a separately obtained Blade Protocol 1.5.1 download for additional materials, blood effects and smoke. Custom weapon meshes can require their own visual mappings.

## Build and migration

The build remaps Rust and MSVC source paths, stores a portable symbol filename and checks plugin and package contents. Older installers have refreshed checksums. The fork’s release branch and tags were rebuilt to remove local paths. If you have an older checkout, save your changes and start with a fresh clone before contributing.

## Verification

The release candidate passed 52 native tests and the same in-game route with frame generation off and on. Each run checked wall contact, kicks, ledges, ceilings, leap targeting, intentional aerial takedowns, free-arm strikes with a gun or katana, one-arm wall running, both gesture finishers, the eight cooling stages, holster persistence, separate weapon instances and Errata’s heat exemption.

The game ran on PC 2.50 in an isolated MO2 profile with simulated OpenXR input. Heat was seeded for the cooling test. The game checked finisher eligibility and received controller motions for the gesture, with scripted follow-up hits to test the combo limit. Headset feel, individual modded weapon profiles, underwater behavior and the statistical ignition rate still need field testing. The 2.51 plugin was never loaded.

## Optional MO2 downloads

- [Clear-Screens-VR-Sights-Compatibility-r167.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r167/Clear-Screens-VR-Sights-Compatibility-r167.zip)
- [Drug-Dealer-VR-r167.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r167/Drug-Dealer-VR-r167.zip)
- [Enhanced-Kerenzikov-VR-r167.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r167/Enhanced-Kerenzikov-VR-r167.zip)
- [Neuralware-Sandevistan-Duration-r167.zip](https://github.com/OfficialHeyItsV/cyberpunk-vr-port/releases/download/cp2077-2.50-r167/Neuralware-Sandevistan-Duration-r167.zip)

## SHA-256

~~~text
85f894ab83d53d03017b54073d9fdf1b4e7959ce1a04dabec055358290e7630d  Clear-Screens-VR-Sights-Compatibility-r167.zip
db74a0bd744993eb484a4933116f932fd2ca0c1f8546ce0d0dc98d64dc2043ba  CyberpunkVR-2.50-r167-MO2.zip
1530c0d11095263254f89c098ead5ccfb3adff49c7cf11f007a38cd8a1b2fe8c  Drug-Dealer-VR-r167.zip
210863a2e44561d488b838023010fd9fc6268344089f57410def22fc91d5bf06  Enhanced-Kerenzikov-VR-r167.zip
158a4f886a82bad1697b6bdac5a00b80da434697fbc5fbb95fd5ef6c56af8b8a  Neuralware-Sandevistan-Duration-r167.zip
~~~
