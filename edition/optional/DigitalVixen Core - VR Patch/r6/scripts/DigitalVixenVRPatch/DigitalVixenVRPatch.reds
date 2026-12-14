
@if(ModuleExists("Codeware"))
public func DVVRLog(text: String) -> Void {
  if !DVVRDebugOn() {
    return;
  }
  ModLog(n"DigitalVixenVRPatch", text);
}

@if(!ModuleExists("Codeware"))
public func DVVRLog(text: String) -> Void {
}

@if(ModuleExists("Codeware"))
public func DVVRDebugOn() -> Bool {
  let slot: ref<ReflectionStaticFunc> = Reflection.GetGlobalFunction(n"GetVRSharedSlot");
  let args: array<Variant>;
  let ok: Bool;
  let value: Variant;
  if !IsDefined(slot) {
    return false;
  }
  ArrayPush(args, ToVariant(156));
  value = slot.Call(args, ok);
  if !ok {
    return false;
  }
  return FromVariant<Float>(value) > 0.5;
}

public func DVVROnOff(on: Bool) -> String {
  return on ? "on" : "off";
}

public class DVVRSettings extends ScriptableSystem {
  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Hand seen shots to the game")
  @runtimeProperty("ModSettings.description", "On (default): when an enemy can see V, the game aims its shot (DigitalVixen steps aside). Off: DigitalVixen aims every shot, as without this patch.")
  public let handToGame: Bool = true;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Aim at V's torso")
  @runtimeProperty("ModSettings.description", "On (default): shots handed to the game aim at the middle of V's torso. Off: at the game's own point, V's view camera.")
  public let aimTorso: Bool = true;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Rolled hits always fly at V")
  @runtimeProperty("ModSettings.description", "Off (default): the game's rule. On: a shot the hit roll made a hit flies at V even when the gunman's barrel points too far off (it would go straight down the barrel and miss).")
  public let hitsFly: Bool = false;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Sure hits up close")
  @runtimeProperty("ModSettings.description", "On (default): an enemy that can see you hits with every shot while you are within the sure-hit range, standing still and out in the open. Off: the hit roll decides every shot.")
  public let sureHits: Bool = true;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Sure-hit range (m)")
  @runtimeProperty("ModSettings.description", "How close a gunman must be for sure hits. Default 15 m.")
  @runtimeProperty("ModSettings.step", "1.0")
  @runtimeProperty("ModSettings.min", "2.0")
  @runtimeProperty("ModSettings.max", "50.0")
  public let sureRange: Float = 15.0;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Standing still: slower than (m/s)")
  @runtimeProperty("ModSettings.description", "Your body's speed under which you count as standing still. Default 1.0 m/s: walking or dashing breaks it, head and hand movement does not.")
  @runtimeProperty("ModSettings.step", "0.1")
  @runtimeProperty("ModSettings.min", "0.2")
  @runtimeProperty("ModSettings.max", "5.0")
  public let stillSpeed: Float = 1.0;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Sure hits need a clear line")
  @runtimeProperty("ModSettings.description", "On (default): sure hits only when no wall, cover or prop stands between the gun and you. Off: whenever the gunman can see you.")
  public let sureLine: Bool = true;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Blade deflects bullets from (deg off your view)")
  @runtimeProperty("ModSettings.description", "With a blade, Bullet Deflect and your guard up, bullets from enemies within this angle of where you look are deflected or blocked. The game's own is 45. Default 70: the whole headset view, corners included.")
  @runtimeProperty("ModSettings.step", "5.0")
  @runtimeProperty("ModSettings.min", "45.0")
  @runtimeProperty("ModSettings.max", "90.0")
  public let deflectCone: Float = 70.0;

  @runtimeProperty("ModSettings.mod", "DigitalVixen Core - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Test: enemy bullets as real projectiles")
  @runtimeProperty("ModSettings.description", "Off (default): the game's own bullets. On: enemies' shots at you use the bullet the game gives their gun in slow motion (a real projectile) at normal speed too. A test for shots that never reach you.")
  public let projectiles: Bool = false;

  private func OnAttach() -> Void {
    DVVRSettingsListen(this, true);
  }

  private func OnDetach() -> Void {
    DVVRSettingsListen(this, false);
  }

  public static func Get(game: GameInstance) -> ref<DVVRSettings> {
    return GameInstance.GetScriptableSystemsContainer(game).Get(n"DVVRSettings") as DVVRSettings;
  }
}

@if(ModuleExists("ModSettingsModule"))
public func DVVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
  if on {
    ModSettings.RegisterListenerToClass(settings);
  } else {
    ModSettings.UnregisterListenerToClass(settings);
  }
}

@if(!ModuleExists("ModSettingsModule"))
public func DVVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
}

public class DVVRShot {
  public let live: Bool;
  public let canForce: Bool;
  public let rolled: Bool;
  public let hit: Bool;
  public let coned: Bool;
  public let direct: Bool;
  public let forced: Bool;
  public let angle: Float;
  public let allowed: Float;
  public let sure: Bool;
  public let turned: Bool;
  public let sureForced: Bool;
  public let away: Bool;
  public let look: Float;
  public let projectile: Bool;
}

@addField(NPCPuppet)
public let m_dvvrShot: ref<DVVRShot>;

@addField(NPCPuppet)
public let m_dvvrLastDist: Float;

public abstract class DVVRAim {
  public static func Box(player: ref<PlayerPuppet>, slot: CName, out point: Vector4) -> Bool {
    let sc: ref<SlotComponent> = player.GetHitRepresantationSlotComponent();
    let wt: WorldTransform;
    if !IsDefined(sc) || !sc.GetSlotTransform(slot, wt) {
      return false;
    }
    point = WorldPosition.ToVector4(WorldTransform.GetWorldPosition(wt));
    return true;
  }

  public static func GameProvider(player: ref<PlayerPuppet>) -> ref<IPositionProvider> {
    let comp: ref<TargetingComponent> = player.GetPrimaryTargetingComponent();
    if IsDefined(comp) {
      return IPositionProvider.CreatePlacedComponentPositionProvider(comp);
    }
    return IPositionProvider.CreateSlotPositionProvider(player, n"Head");
  }

  public static func TorsoProvider(player: ref<PlayerPuppet>, aimingDelay: Float, out offset: Vector4, out point: Vector4) -> ref<IPositionProvider> {
    let slot: CName = RandF() < 0.5 ? n"dv_torso_upper" : n"dv_torso_lower";
    let inV: Vector4;
    if !DVVRAim.Box(player, slot, point) {
      return null;
    }
    inV = WorldPosition.ToVector4(WorldTransform.TransformPoint(WorldTransform.GetInverse(player.GetWorldTransform()), point));
    if AbsF(inV.X) > 2.0 || AbsF(inV.Y) > 2.0 || inV.Z < -0.5 || inV.Z > 3.0 {
      return null;
    }
    if aimingDelay > 0.0 {
      offset += point - player.GetWorldPosition();
    }
    return IPositionProvider.CreateEntityPositionProvider(player, Vector4.Vector4To3(inV));
  }

  public static func GamePoint(player: ref<PlayerPuppet>, out point: Vector4) -> Bool {
    let provider: ref<IPositionProvider> = DVVRAim.GameProvider(player);
    return IsDefined(provider) && provider.CalculatePosition(point);
  }

  public static func Clear(game: GameInstance, from: Vector4, to: Vector4) -> Bool {
    let dir: Vector4 = to - from;
    let len: Float = Vector4.Length(dir);
    let a: Vector4;
    let b: Vector4;
    let hit: TraceResult;
    let sq: ref<SpatialQueriesSystem>;
    if len < 1.0 {
      return true;
    }
    dir = Vector4.Normalize(dir);
    a = from + dir * 0.3;
    b = to - dir * 0.6;
    sq = GameInstance.GetSpatialQueriesSystem(game);
    if !IsDefined(sq) {
      return true;
    }
    if sq.SyncRaycastByCollisionPreset(a, b, n"World Static", hit, true, false) {
      return false;
    }
    if sq.SyncRaycastByCollisionPreset(a, b, n"World Dynamic", hit, false, true) {
      return false;
    }
    return true;
  }

  public static func Look(player: ref<PlayerPuppet>, toward: Vector4) -> Float {
    let fwd: Vector4 = GameInstance.GetCameraSystem(player.GetGame()).GetActiveCameraForward();
    let to: Vector4 = toward - player.GetWorldPosition();
    if Vector4.IsZero(fwd) || (to.X == 0.0 && to.Y == 0.0) {
      return 0.0;
    }
    return AbsF(Vector4.GetAngleDegAroundAxis(to, fwd, player.GetWorldUp()));
  }

  public static func BodyTurn(player: ref<PlayerPuppet>) -> Float {
    let fwd: Vector4 = GameInstance.GetCameraSystem(player.GetGame()).GetActiveCameraForward();
    if Vector4.IsZero(fwd) {
      return 0.0;
    }
    return AbsF(Vector4.GetAngleDegAroundAxis(player.GetWorldForward(), fwd, player.GetWorldUp()));
  }

  public static func Speed(player: ref<PlayerPuppet>) -> Float {
    let v: Vector4 = player.GetVelocity();
    return SqrtF(v.X * v.X + v.Y * v.Y);
  }

  public static func FromView(player: ref<PlayerPuppet>, at: Vector4) -> Vector4 {
    let cam: Transform;
    let fwd: Vector4;
    let right: Vector4;
    let d: Vector4;
    let len: Float;
    if !GameInstance.GetCameraSystem(player.GetGame()).GetActiveCameraWorldTransform(cam) {
      return new Vector4(0.0, 0.0, 0.0, 0.0);
    }
    fwd = Transform.GetForward(cam);
    fwd.Z = 0.0;
    len = SqrtF(fwd.X * fwd.X + fwd.Y * fwd.Y);
    if len < 0.001 {
      return new Vector4(0.0, 0.0, 0.0, 0.0);
    }
    fwd.X = fwd.X / len;
    fwd.Y = fwd.Y / len;
    right = new Vector4(fwd.Y, 0.0 - fwd.X, 0.0, 0.0);
    d = at - Transform.GetPosition(cam);
    return new Vector4(d.X * fwd.X + d.Y * fwd.Y, d.X * right.X + d.Y * right.Y, d.Z, 0.0);
  }
}

@if(ModuleExists("Codeware"))
public func DVVRCrossed(player: ref<PlayerPuppet>, from: Vector4, to: Vector4, out names: String) -> Int32 {
  let fn: ref<ReflectionStaticFunc> = Reflection.GetGlobalFunction(n"VRBladeEdgeShapes");
  let comp: ref<HitRepresentationComponent>;
  let args: array<Variant>;
  let ok: Bool;
  let value: Variant;
  let pairs: array<CName>;
  let i: Int32;
  if !IsDefined(fn) || !IsDefined(player) {
    return -1;
  }
  comp = player.FindComponentByName(n"HitRepresentation") as HitRepresentationComponent;
  if !IsDefined(comp) {
    return -1;
  }
  ArrayPush(args, ToVariant(comp));
  ArrayPush(args, ToVariant(from));
  ArrayPush(args, ToVariant(to));
  value = fn.Call(args, ok);
  if !ok {
    return -1;
  }
  pairs = FromVariant<array<CName>>(value);
  i = 0;
  while i < ArraySize(pairs) {
    names += " " + NameToString(pairs[i]);
    i += 2;
  }
  return ArraySize(pairs) / 2;
}

@if(!ModuleExists("Codeware"))
public func DVVRCrossed(player: ref<PlayerPuppet>, from: Vector4, to: Vector4, out names: String) -> Int32 {
  return -1;
}

public class DVVRTally extends ScriptableSystem {
  private let m_start: Float;
  private let m_last: Float;
  private let m_shots: Int32;
  private let m_handed: Int32;
  private let m_unseen: Int32;
  private let m_smart: Int32;
  private let m_given: Int32;
  private let m_off: Int32;
  private let m_noBox: Int32;
  private let m_rollHit: Int32;
  private let m_rollMiss: Int32;
  private let m_hitsDirect: Int32;
  private let m_hitsBarrel: Int32;
  private let m_forced: Int32;
  private let m_angleSum: Float;
  private let m_angleMax: Float;
  private let m_allowedSum: Float;
  private let m_reached: Int32;
  private let m_reachedTorso: Int32;
  private let m_camN: Int32;
  private let m_camSum: Float;
  private let m_camMax: Float;
  private let m_torsoN: Int32;
  private let m_torsoUp: Float;
  private let m_torsoSide: Float;
  private let m_bursts: Int32;
  private let m_serial: Int32;
  private let m_firstSaid: Bool;
  private let m_said: String;
  private let m_near: Int32;
  private let m_nearStill: Int32;
  private let m_sure: Int32;
  private let m_turned: Int32;
  private let m_sureForced: Int32;
  private let m_blocked: Int32;
  private let m_headAim: Int32;
  private let m_hitNear: Int32;
  private let m_hitFar: Int32;
  private let m_reachedNear: Int32;
  private let m_reachedFar: Int32;
  private let m_faceShots: Int32;
  private let m_faceHit: Int32;
  private let m_faceMiss: Int32;
  private let m_faceReached: Int32;
  private let m_faceStopped: Int32;
  private let m_faceNull: Int32;
  private let m_awayShots: Int32;
  private let m_awayHit: Int32;
  private let m_awayMiss: Int32;
  private let m_awayReached: Int32;
  private let m_awayStopped: Int32;
  private let m_awayNull: Int32;
  private let m_awayTurnSum: Float;
  private let m_awayTurnMax: Float;
  private let m_awaySideSum: Float;
  private let m_awaySideN: Int32;
  private let m_faceSideSum: Float;
  private let m_faceSideN: Int32;
  private let m_hpN: Int32;
  private let m_hpFirst: Float;
  private let m_hpLow: Float;
  private let m_wideNow: Bool;
  private let m_wideStopped: Int32;
  private let m_wideOpen: Int32;
  private let m_bandShots: array<Int32>;
  private let m_bandHit: array<Int32>;
  private let m_bandReached: array<Int32>;
  private let m_bandStopped: array<Int32>;
  private let m_lineTested: array<Int32>;
  private let m_lineCross: array<Int32>;
  private let m_lineNoAsk: Int32;
  private let m_lineSamples: String;
  private let m_lineSampleN: Int32;
  private let m_meetSamples: String;
  private let m_meetN: Int32;
  private let m_meetFar: Int32;
  private let m_meetFarMax: Float;
  private let m_slowShots: Int32;
  private let m_slowHits: Int32;
  private let m_slowReached: Int32;
  private let m_projShots: Int32;

  public static func Get(game: GameInstance) -> ref<DVVRTally> {
    return GameInstance.GetScriptableSystemsContainer(game).Get(n"DVVRTally") as DVVRTally;
  }

  private func Now() -> Float {
    return EngineTime.ToFloat(GameInstance.GetEngineTime(this.GetGameInstance()));
  }

  public func Begin(settings: ref<DVVRSettings>) -> Void {
    let now: Float = this.Now();
    let said: String = DVVRTally.Settings(settings);
    if !this.m_firstSaid || NotEquals(said, this.m_said) {
      this.m_firstSaid = true;
      this.m_said = said;
      DVVRLog(said);
    }
    if this.m_shots > 0 && (now - this.m_last > 3.0 || now - this.m_start > 20.0) {
      this.Tell();
    }
    if this.m_shots == 0 {
      this.m_start = now;
    }
    this.m_last = now;
    this.m_shots += 1;
    this.m_serial += 1;
    DVVRAfterQuiet(this.GetGameInstance(), this, this.m_serial);
  }

  public static func Settings(settings: ref<DVVRSettings>) -> String {
    let line: String = "DVA-01: on. Seen shots at V go to the game: " + DVVROnOff(!IsDefined(settings) || settings.handToGame) + "; aimed at V's torso: " + DVVROnOff(!IsDefined(settings) || settings.aimTorso) + "; rolled hits always fly at V: " + DVVROnOff(IsDefined(settings) && settings.hitsFly);
    line += ". DVA-02: sure hits up close: " + DVVROnOff(!IsDefined(settings) || settings.sureHits) + " (within " + FloatToStringPrec(DVVRTally.Range(settings), 1) + " m, V slower than " + FloatToStringPrec(DVVRTally.Still(settings), 1) + " m/s, clear line needed: " + DVVROnOff(!IsDefined(settings) || settings.sureLine) + ")";
    line += ". DVA-04: the blade stops bullets from within " + FloatToStringPrec(DVVRTally.Cone(settings), 0) + " deg of V's view (the game's own: 45)";
    line += ". DVA-07 test: enemy bullets as real projectiles: " + DVVROnOff(IsDefined(settings) && settings.projectiles);
    return line;
  }

  public static func Range(settings: ref<DVVRSettings>) -> Float {
    return IsDefined(settings) ? ClampF(settings.sureRange, 2.0, 50.0) : 15.0;
  }

  public static func Still(settings: ref<DVVRSettings>) -> Float {
    return IsDefined(settings) ? ClampF(settings.stillSpeed, 0.2, 5.0) : 1.0;
  }

  public static func Cone(settings: ref<DVVRSettings>) -> Float {
    return IsDefined(settings) ? ClampF(settings.deflectCone, 45.0, 90.0) : 70.0;
  }

  public func CountNear(near: Bool, still: Bool, blocked: Bool, headAim: Bool, shot: ref<DVVRShot>) -> Void {
    if near {
      this.m_near += 1;
      if still {
        this.m_nearStill += 1;
      }
    }
    if blocked {
      this.m_blocked += 1;
    }
    if headAim {
      this.m_headAim += 1;
    }
    if !IsDefined(shot) {
      return;
    }
    if shot.sure {
      this.m_sure += 1;
      if shot.turned {
        this.m_turned += 1;
      }
      if shot.sureForced {
        this.m_sureForced += 1;
      }
    }
    if shot.rolled && shot.hit {
      if near {
        this.m_hitNear += 1;
      } else {
        this.m_hitFar += 1;
      }
    }
  }

  public func Quiet(serial: Int32) -> Void {
    if serial == this.m_serial && this.m_shots > 0 {
      this.Tell();
    }
  }

  public func Count(kind: Int32, shot: ref<DVVRShot>) -> Void {
    switch kind {
      case 0: this.m_handed += 1; break;
      case 1: this.m_unseen += 1; break;
      case 2: this.m_smart += 1; break;
      case 3: this.m_given += 1; break;
      case 4: this.m_off += 1; break;
      default: this.m_noBox += 1; break;
    }
    if !IsDefined(shot) || !shot.rolled {
      return;
    }
    if !shot.hit {
      this.m_rollMiss += 1;
      return;
    }
    this.m_rollHit += 1;
    if !shot.coned {
      return;
    }
    if shot.forced {
      this.m_forced += 1;
    }
    if shot.direct {
      this.m_hitsDirect += 1;
    } else {
      this.m_hitsBarrel += 1;
      this.m_angleSum += shot.angle;
      this.m_angleMax = MaxF(this.m_angleMax, shot.angle);
      this.m_allowedSum += shot.allowed;
    }
  }

  public func Measure(player: ref<PlayerPuppet>, torso: Vector4, hasTorso: Bool) -> Void {
    let head: Vector4;
    let cam: Vector4;
    let feet: Vector4 = player.GetWorldPosition();
    let provider: ref<IPositionProvider> = DVVRAim.GameProvider(player);
    let d: Float;
    if IsDefined(provider) && DVVRAim.Box(player, n"dv_head", head) && provider.CalculatePosition(cam) {
      d = Vector4.Distance(cam, head);
      this.m_camN += 1;
      this.m_camSum += d;
      this.m_camMax = MaxF(this.m_camMax, d);
    }
    if hasTorso {
      this.m_torsoN += 1;
      this.m_torsoUp += torso.Z - feet.Z;
      this.m_torsoSide += SqrtF((torso.X - feet.X) * (torso.X - feet.X) + (torso.Y - feet.Y) * (torso.Y - feet.Y));
    }
  }

  public func CountLook(shot: ref<DVVRShot>, turn: Float, torso: Vector4, hasTorso: Bool, feet: Vector4) -> Void {
    let side: Float;
    if !IsDefined(shot) {
      return;
    }
    if hasTorso {
      side = SqrtF((torso.X - feet.X) * (torso.X - feet.X) + (torso.Y - feet.Y) * (torso.Y - feet.Y));
    }
    if shot.away {
      this.m_awayShots += 1;
      this.m_awayTurnSum += turn;
      this.m_awayTurnMax = MaxF(this.m_awayTurnMax, turn);
      if hasTorso {
        this.m_awaySideSum += side;
        this.m_awaySideN += 1;
      }
      if shot.rolled {
        if shot.hit {
          this.m_awayHit += 1;
        } else {
          this.m_awayMiss += 1;
        }
      }
    } else {
      this.m_faceShots += 1;
      if hasTorso {
        this.m_faceSideSum += side;
        this.m_faceSideN += 1;
      }
      if shot.rolled {
        if shot.hit {
          this.m_faceHit += 1;
        } else {
          this.m_faceMiss += 1;
        }
      }
    }
  }

  public func Health(player: ref<PlayerPuppet>) -> Void {
    let hp: Float = GameInstance.GetStatPoolsSystem(player.GetGame()).GetStatPoolValue(Cast<StatsObjectID>(player.GetEntityID()), gamedataStatPoolType.Health, true);
    if this.m_hpN == 0 {
      this.m_hpFirst = hp;
      this.m_hpLow = hp;
    } else {
      this.m_hpLow = MinF(this.m_hpLow, hp);
    }
    this.m_hpN += 1;
  }

  public func ReachedLook(away: Bool, stopped: Bool, nullified: Bool) -> Void {
    if away {
      this.m_awayReached += 1;
      if stopped {
        this.m_awayStopped += 1;
      }
      if nullified {
        this.m_awayNull += 1;
      }
    } else {
      this.m_faceReached += 1;
      if stopped {
        this.m_faceStopped += 1;
      }
      if nullified {
        this.m_faceNull += 1;
      }
    }
  }

  public func Reached(torso: Bool, near: Bool) -> Void {
    this.m_reached += 1;
    if torso {
      this.m_reachedTorso += 1;
    }
    if near {
      this.m_reachedNear += 1;
    } else {
      this.m_reachedFar += 1;
    }
  }

  public static func Band(look: Float) -> Int32 {
    if look < 5.0 {
      return 0;
    }
    if look < 15.0 {
      return 1;
    }
    if look < 45.0 {
      return 2;
    }
    if look < 135.0 {
      return 3;
    }
    if look < 165.0 {
      return 4;
    }
    return 5;
  }

  private func BandsReady() -> Void {
    if ArraySize(this.m_bandShots) != 6 {
      ArrayResize(this.m_bandShots, 6);
      ArrayResize(this.m_bandHit, 6);
      ArrayResize(this.m_bandReached, 6);
      ArrayResize(this.m_bandStopped, 6);
      ArrayResize(this.m_lineTested, 6);
      ArrayResize(this.m_lineCross, 6);
    }
  }

  public func CountLine(look: Float, crossed: Int32, names: String) -> Void {
    let b: Int32;
    if crossed < 0 {
      this.m_lineNoAsk += 1;
      return;
    }
    if look < 0.0 {
      return;
    }
    this.BandsReady();
    b = DVVRTally.Band(look);
    this.m_lineTested[b] = this.m_lineTested[b] + 1;
    if crossed > 0 {
      this.m_lineCross[b] = this.m_lineCross[b] + 1;
    }
    if this.m_lineSampleN < 4 && look > 45.0 {
      this.m_lineSamples += " [gunman " + FloatToStringPrec(look, 0) + " deg: " + IntToString(crossed) + " shape(s)" + names + "]";
      this.m_lineSampleN += 1;
    }
  }

  public func CountSlow(slow: Bool, shot: ref<DVVRShot>) -> Void {
    if slow {
      this.m_slowShots += 1;
      if shot.rolled && shot.hit {
        this.m_slowHits += 1;
      }
    }
    if shot.projectile {
      this.m_projShots += 1;
    }
  }

  public func MeetHit(player: ref<PlayerPuppet>, hitEvent: ref<gameHitEvent>, look: Float, slow: Bool) -> Void {
    let at: Vector4 = hitEvent.hitPosition;
    let feet: Vector4 = player.GetWorldPosition();
    let box: CName;
    let off: Vector4;
    let side: Float;
    if slow {
      this.m_slowReached += 1;
    }
    if ArraySize(hitEvent.hitRepresentationResult.hitShapes) > 0 {
      box = hitEvent.hitRepresentationResult.hitShapes[0].hitShapeName;
      if Vector4.IsZero(at) {
        at = hitEvent.hitRepresentationResult.hitShapes[0].result.hitPositionEnter;
      }
    }
    if Vector4.IsZero(at) {
      return;
    }
    side = SqrtF((at.X - feet.X) * (at.X - feet.X) + (at.Y - feet.Y) * (at.Y - feet.Y));
    if side > 1.0 {
      this.m_meetFar += 1;
    }
    this.m_meetFarMax = MaxF(this.m_meetFarMax, side);
    if this.m_meetN < 4 {
      off = DVVRAim.FromView(player, at);
      this.m_meetSamples += " [gunman " + FloatToStringPrec(look, 0) + " deg, " + NameToString(box) + ", " + FloatToStringPrec(off.X, 2) + " m ahead / " + FloatToStringPrec(off.Y, 2) + " m right / " + FloatToStringPrec(off.Z, 2) + " m up of the camera, " + FloatToStringPrec(side, 2) + " m from V's feet]";
      this.m_meetN += 1;
    }
  }

  public func CountBand(shot: ref<DVVRShot>) -> Void {
    let b: Int32;
    if !IsDefined(shot) || shot.look < 0.0 {
      return;
    }
    this.BandsReady();
    b = DVVRTally.Band(shot.look);
    this.m_bandShots[b] = this.m_bandShots[b] + 1;
    if shot.rolled && shot.hit {
      this.m_bandHit[b] = this.m_bandHit[b] + 1;
    }
  }

  public func ReachedBand(look: Float, stopped: Bool) -> Void {
    let b: Int32;
    this.BandsReady();
    b = DVVRTally.Band(look);
    this.m_bandReached[b] = this.m_bandReached[b] + 1;
    if stopped {
      this.m_bandStopped[b] = this.m_bandStopped[b] + 1;
    }
  }

  public func WideClear() -> Void {
    this.m_wideNow = false;
  }

  public func Widened() -> Void {
    this.m_wideNow = true;
  }

  public func WideAfter(stopped: Bool) -> Void {
    if this.m_wideNow {
      if stopped {
        this.m_wideStopped += 1;
      } else {
        this.m_wideOpen += 1;
      }
    }
    this.m_wideNow = false;
  }

  public func Tell() -> Void {
    let line: String;
    let faceSide: Float;
    let awaySide: Float;
    let span: Float = this.m_last - this.m_start;
    this.m_bursts += 1;
    line = s"DVA-01: burst \(this.m_bursts): \(this.m_shots) shot(s) at V in \(FloatToStringPrec(span, 1)) s: \(this.m_handed) handed to the game, \(this.m_unseen) with V unseen (DigitalVixen's), \(this.m_given) with an aim from another mod, \(this.m_smart) smart, \(this.m_off) with the option off, \(this.m_noBox) without V's torso box";
    line += s"; rolls: \(this.m_rollHit) hit, \(this.m_rollMiss) miss; of the hits \(this.m_hitsDirect) fired at the aim, \(this.m_hitsBarrel) straight down the barrel";
    if this.m_hitsBarrel > 0 {
      line += s" (barrel \(FloatToStringPrec(this.m_angleSum / Cast<Float>(this.m_hitsBarrel), 1)) deg off on average, at most \(FloatToStringPrec(this.m_angleMax, 1)); the game's cone allowed \(FloatToStringPrec(this.m_allowedSum / Cast<Float>(this.m_hitsBarrel), 1)))";
    }
    if this.m_forced > 0 {
      line += s", \(this.m_forced) of them sent at V anyway (Rolled hits always fly at V)";
    }
    line += s"; ranged hits that reached V: \(this.m_reached) (\(this.m_reachedTorso) in a torso box)";
    if this.m_camN > 0 {
      line += s"; V's view camera \(FloatToStringPrec(this.m_camSum / Cast<Float>(this.m_camN), 2)) m from the middle of V's head box (at most \(FloatToStringPrec(this.m_camMax, 2)))";
    }
    if this.m_torsoN > 0 {
      line += s"; torso aim \(FloatToStringPrec(this.m_torsoUp / Cast<Float>(this.m_torsoN), 2)) m over V's feet, \(FloatToStringPrec(this.m_torsoSide / Cast<Float>(this.m_torsoN), 2)) m to the side of them";
    }
    line += s"; DVA-02: \(this.m_near) shot(s) from within the sure-hit range (\(this.m_nearStill) with V standing still), \(this.m_sure) sure hit(s) (\(this.m_turned) turned from a missed roll, \(this.m_sureForced) sent at V instead of down the barrel); line to V blocked by the world: \(this.m_blocked), aimed at V's head for a blocked torso: \(this.m_headAim); rolled hits from close up \(this.m_hitNear), reached V \(this.m_reachedNear); from farther \(this.m_hitFar), reached V \(this.m_reachedFar)";
    line += s"; DVA-03 where V looked: facing the gunman (within 45 deg of V's view) \(this.m_faceShots) shot(s), rolls \(this.m_faceHit) hit / \(this.m_faceMiss) miss, reached V \(this.m_faceReached) (\(this.m_faceStopped) deflected or blocked, \(this.m_faceNull) damage nullified); looking away \(this.m_awayShots) shot(s), rolls \(this.m_awayHit) hit / \(this.m_awayMiss) miss, reached V \(this.m_awayReached) (\(this.m_awayStopped) deflected or blocked, \(this.m_awayNull) damage nullified)";
    if this.m_awayShots > 0 {
      line += s"; looking away V's body faced \(FloatToStringPrec(this.m_awayTurnSum / Cast<Float>(this.m_awayShots), 0)) deg from the view on average (at most \(FloatToStringPrec(this.m_awayTurnMax, 0)))";
    }
    if this.m_faceSideN > 0 {
      faceSide = this.m_faceSideSum / Cast<Float>(this.m_faceSideN);
    }
    if this.m_awaySideN > 0 {
      awaySide = this.m_awaySideSum / Cast<Float>(this.m_awaySideN);
    }
    if this.m_faceSideN > 0 || this.m_awaySideN > 0 {
      line += s"; torso box to the side of V's feet: facing \(FloatToStringPrec(faceSide, 2)) m, away \(FloatToStringPrec(awaySide, 2)) m";
    }
    if this.m_hpN > 0 {
      line += s"; V's health at the burst's first shot \(FloatToStringPrec(this.m_hpFirst, 0)) %, lowest at a shot \(FloatToStringPrec(this.m_hpLow, 0)) %";
    }
    line += s"; DVA-04: hits the blade stopped only through the wider cone: \(this.m_wideStopped), in the wider cone with V not blocking: \(this.m_wideOpen)";
    this.BandsReady();
    line += s"; DVA-05 by the gunman's angle off V's view (seen shots / rolled hits / reached V / stopped by the blade): 0-5 deg \(this.m_bandShots[0])/\(this.m_bandHit[0])/\(this.m_bandReached[0])/\(this.m_bandStopped[0]), 5-15 \(this.m_bandShots[1])/\(this.m_bandHit[1])/\(this.m_bandReached[1])/\(this.m_bandStopped[1]), 15-45 \(this.m_bandShots[2])/\(this.m_bandHit[2])/\(this.m_bandReached[2])/\(this.m_bandStopped[2]), 45-135 \(this.m_bandShots[3])/\(this.m_bandHit[3])/\(this.m_bandReached[3])/\(this.m_bandStopped[3]), 135-165 \(this.m_bandShots[4])/\(this.m_bandHit[4])/\(this.m_bandReached[4])/\(this.m_bandStopped[4]), 165-180 \(this.m_bandShots[5])/\(this.m_bandHit[5])/\(this.m_bandReached[5])/\(this.m_bandStopped[5])";
    line += s"; DVA-06 rolled hits whose line crosses V's hit shapes (as the port reads them), crossed/tested: 0-5 deg \(this.m_lineCross[0])/\(this.m_lineTested[0]), 5-15 \(this.m_lineCross[1])/\(this.m_lineTested[1]), 15-45 \(this.m_lineCross[2])/\(this.m_lineTested[2]), 45-135 \(this.m_lineCross[3])/\(this.m_lineTested[3]), 135-165 \(this.m_lineCross[4])/\(this.m_lineTested[4]), 165-180 \(this.m_lineCross[5])/\(this.m_lineTested[5]), not asked \(this.m_lineNoAsk)" + this.m_lineSamples;
    line += s"; DVA-06 hits that reached V: \(this.m_meetFar) landed more than 1 m from V's feet (farthest " + FloatToStringPrec(this.m_meetFarMax, 2) + " m)" + this.m_meetSamples;
    line += s"; DVA-06 slow motion: \(this.m_slowShots) seen shot(s), \(this.m_slowHits) rolled hit(s), \(this.m_slowReached) hit(s) reached V; DVA-07 sent as projectiles: \(this.m_projShots)";
    DVVRLog(line + " (DVA-01)");
    ArrayClear(this.m_bandShots);
    ArrayClear(this.m_bandHit);
    ArrayClear(this.m_bandReached);
    ArrayClear(this.m_bandStopped);
    ArrayClear(this.m_lineTested);
    ArrayClear(this.m_lineCross);
    this.m_lineNoAsk = 0;
    this.m_lineSamples = "";
    this.m_lineSampleN = 0;
    this.m_meetSamples = "";
    this.m_meetN = 0;
    this.m_meetFar = 0;
    this.m_meetFarMax = 0.0;
    this.m_slowShots = 0;
    this.m_slowHits = 0;
    this.m_slowReached = 0;
    this.m_projShots = 0;
    this.m_shots = 0;
    this.m_near = 0;
    this.m_nearStill = 0;
    this.m_sure = 0;
    this.m_turned = 0;
    this.m_sureForced = 0;
    this.m_blocked = 0;
    this.m_headAim = 0;
    this.m_hitNear = 0;
    this.m_hitFar = 0;
    this.m_reachedNear = 0;
    this.m_reachedFar = 0;
    this.m_faceShots = 0;
    this.m_faceHit = 0;
    this.m_faceMiss = 0;
    this.m_faceReached = 0;
    this.m_faceStopped = 0;
    this.m_faceNull = 0;
    this.m_awayShots = 0;
    this.m_awayHit = 0;
    this.m_awayMiss = 0;
    this.m_awayReached = 0;
    this.m_awayStopped = 0;
    this.m_awayNull = 0;
    this.m_awayTurnSum = 0.0;
    this.m_awayTurnMax = 0.0;
    this.m_awaySideSum = 0.0;
    this.m_awaySideN = 0;
    this.m_faceSideSum = 0.0;
    this.m_faceSideN = 0;
    this.m_hpN = 0;
    this.m_wideStopped = 0;
    this.m_wideOpen = 0;
    this.m_handed = 0;
    this.m_unseen = 0;
    this.m_smart = 0;
    this.m_given = 0;
    this.m_off = 0;
    this.m_noBox = 0;
    this.m_rollHit = 0;
    this.m_rollMiss = 0;
    this.m_hitsDirect = 0;
    this.m_hitsBarrel = 0;
    this.m_forced = 0;
    this.m_angleSum = 0.0;
    this.m_angleMax = 0.0;
    this.m_allowedSum = 0.0;
    this.m_reached = 0;
    this.m_reachedTorso = 0;
    this.m_camN = 0;
    this.m_camSum = 0.0;
    this.m_camMax = 0.0;
    this.m_torsoN = 0;
    this.m_torsoUp = 0.0;
    this.m_torsoSide = 0.0;
  }
}

@if(ModuleExists("Codeware"))
public class DVVRQuiet extends DelayCallback {
  public let tally: wref<DVVRTally>;
  public let serial: Int32;

  public func Call() -> Void {
    let t: ref<DVVRTally> = this.tally;
    if IsDefined(t) {
      t.Quiet(this.serial);
    }
  }
}

@if(ModuleExists("Codeware"))
public func DVVRAfterQuiet(game: GameInstance, tally: ref<DVVRTally>, serial: Int32) -> Void {
  let cb: ref<DVVRQuiet> = new DVVRQuiet();
  cb.tally = tally;
  cb.serial = serial;
  GameInstance.GetDelaySystem(game).DelayCallback(cb, 3.5, false);
}

@if(!ModuleExists("Codeware"))
public func DVVRAfterQuiet(game: GameInstance, tally: ref<DVVRTally>, serial: Int32) -> Void {
}

@wrapMethod(AIWeapon)
public final static func Fire(weaponOwner: wref<GameObject>, weapon: wref<WeaponObject>, const timeStamp: Float, tbhCoefficient: Float, requestedTriggerMode: gamedataTriggerMode, opt targetPosition: Vector4, opt target: ref<GameObject>, opt rangedAttack: TweakDBID, opt maxSpreadOverride: Float, opt aimingDelay: Float, opt offset: Vector4, opt shouldTrackTarget: Bool, opt predictionTime: Float, opt posProviderOverride: ref<IPositionProvider>, opt muzzleOffset: Vector4, opt weaponCustomEvent: CName) -> Void {
  let player: ref<PlayerPuppet> = target as PlayerPuppet;
  let npc: ref<NPCPuppet> = weaponOwner as NPCPuppet;
  let settings: ref<DVVRSettings>;
  let tally: ref<DVVRTally>;
  let senses: ref<SenseComponent>;
  let provider: ref<IPositionProvider>;
  let shotOffset: Vector4;
  let torso: Vector4;
  let hasTorso: Bool;
  let kind: Int32;
  let shot: ref<DVVRShot>;
  let seen: Bool;
  let near: Bool;
  let still: Bool;
  let blocked: Bool;
  let headAim: Bool;
  let sure: Bool;
  let dist: Float;
  let from: Vector4;
  let head: Vector4;
  let spread: Float;
  let turn: Float;
  let aim: Vector4;
  let names: String;
  let slow: Bool;
  if !IsDefined(player) || !IsDefined(npc) || !IsDefined(weapon) {
    wrappedMethod(weaponOwner, weapon, timeStamp, tbhCoefficient, requestedTriggerMode, targetPosition, target, rangedAttack, maxSpreadOverride, aimingDelay, offset, shouldTrackTarget, predictionTime, posProviderOverride, muzzleOffset, weaponCustomEvent);
    return;
  }
  settings = DVVRSettings.Get(npc.GetGame());
  tally = DVVRTally.Get(npc.GetGame());
  senses = npc.GetSensesComponent();
  provider = posProviderOverride;
  shotOffset = offset;
  if shouldTrackTarget {
    kind = 2;
  } else {
    if IsDefined(posProviderOverride) {
      kind = 3;
    } else {
      if !IsDefined(senses) || !senses.IsAgentVisible(player) {
        kind = 1;
      } else {
        if IsDefined(settings) && !settings.handToGame {
          kind = 4;
        } else {
          if !IsDefined(settings) || settings.aimTorso {
            provider = DVVRAim.TorsoProvider(player, aimingDelay, shotOffset, torso);
            hasTorso = IsDefined(provider);
          }
          if IsDefined(provider) {
            kind = 0;
          } else {
            provider = DVVRAim.GameProvider(player);
            kind = (!IsDefined(settings) || settings.aimTorso) ? 5 : 0;
          }
        }
      }
    }
  }
  spread = maxSpreadOverride;
  seen = kind == 0 || kind == 3 || kind == 5;
  if seen {
    dist = Vector4.Distance(npc.GetWorldPosition(), player.GetWorldPosition());
    npc.m_dvvrLastDist = dist;
    near = dist <= DVVRTally.Range(settings);
    still = DVVRAim.Speed(player) < DVVRTally.Still(settings);
    from = weapon.GetWorldPosition();
    if hasTorso {
      if !DVVRAim.Clear(npc.GetGame(), from, torso) {
        if DVVRAim.GamePoint(player, head) && DVVRAim.Clear(npc.GetGame(), from, head) {
          provider = DVVRAim.GameProvider(player);
          shotOffset = offset;
          if aimingDelay > 0.0 {
            shotOffset += head - player.GetWorldPosition();
          }
          hasTorso = false;
          headAim = true;
        } else {
          blocked = true;
        }
      }
    } else {
      if DVVRAim.GamePoint(player, head) && !DVVRAim.Clear(npc.GetGame(), from, head) {
        blocked = true;
      }
    }
    sure = (!IsDefined(settings) || settings.sureHits) && near && still && !StatusEffectSystem.ObjectHasStatusEffectWithTag(npc, n"Blind") && (!blocked || (IsDefined(settings) && !settings.sureLine));
    if sure {
      spread = 0.01;
    }
  }
  if IsDefined(tally) {
    tally.Begin(settings);
    tally.Health(player);
    if kind == 0 || kind == 5 {
      tally.Measure(player, torso, hasTorso);
    }
  }
  shot = new DVVRShot();
  shot.look = -1.0;
  shot.live = true;
  shot.canForce = (kind == 0 || kind == 3 || kind == 5) && IsDefined(provider) && IsDefined(settings) && settings.hitsFly;
  shot.sure = sure;
  if seen {
    shot.away = DVVRAim.Look(player, npc.GetWorldPosition()) > 45.0;
    shot.look = DVVRAim.Look(player, npc.GetWorldPosition());
    turn = DVVRAim.BodyTurn(player);
  }
  npc.m_dvvrShot = shot;
  slow = GameInstance.GetTimeSystem(npc.GetGame()).IsTimeDilationActive();
  wrappedMethod(weaponOwner, weapon, timeStamp, tbhCoefficient, requestedTriggerMode, targetPosition, target, rangedAttack, spread, aimingDelay, shotOffset, shouldTrackTarget, predictionTime, provider, muzzleOffset, weaponCustomEvent);
  shot.live = false;
  npc.m_dvvrShot = null;
  if IsDefined(tally) {
    tally.Count(kind, shot);
    if seen {
      tally.CountNear(near, still, blocked, headAim, shot);
      tally.CountLook(shot, turn, torso, hasTorso, player.GetWorldPosition());
      tally.CountBand(shot);
      tally.CountSlow(slow, shot);
      if shot.rolled && shot.hit && IsDefined(provider) && provider.CalculatePosition(aim) && !Vector4.IsZero(aim) && !Vector4.IsZero(from) && Vector4.Distance(aim, from) > 0.5 {
        tally.CountLine(shot.look, DVVRCrossed(player, from, aim + Vector4.Normalize(aim - from) * 1.5, names), names);
      }
    }
  }
}

@wrapMethod(TargetShootComponent)
public final func HandleBeingShot(weaponOwner: wref<GameObject>, weapon: wref<WeaponObject>, shootAtPoint: Vector4, maxSpread: Float, coefficientMultiplier: Float, out miss: Bool) -> Vector4 {
  let result: Vector4 = wrappedMethod(weaponOwner, weapon, shootAtPoint, maxSpread, coefficientMultiplier, miss);
  let npc: ref<NPCPuppet> = weaponOwner as NPCPuppet;
  let shot: ref<DVVRShot>;
  let owner: ref<GameObject>;
  if IsDefined(npc) && IsDefined(npc.m_dvvrShot) && npc.m_dvvrShot.live {
    shot = npc.m_dvvrShot;
    shot.rolled = true;
    if miss && shot.sure {
      miss = false;
      result = new Vector4(0.0, 0.0, 0.0, 0.0);
      owner = this.GetEntity() as GameObject;
      if IsDefined(owner) {
        this.SetLastHitTime(EngineTime.ToFloat(GameInstance.GetSimTime(owner.GetGame())));
        if owner.IsPlayer() {
          this.InsertRecentHitter(weaponOwner);
        }
      }
      shot.turned = true;
    }
    shot.hit = !miss;
  }
  return result;
}

@wrapMethod(AIActionHelper)
public final static func ShouldShootDirectlyAtTarget(weaponOwner: wref<GameObject>, weapon: wref<WeaponObject>, targetPosition: Vector4) -> Bool {
  let direct: Bool = wrappedMethod(weaponOwner, weapon, targetPosition);
  let npc: ref<NPCPuppet> = weaponOwner as NPCPuppet;
  let shot: ref<DVVRShot>;
  let to: Vector4;
  if !IsDefined(npc) || !IsDefined(npc.m_dvvrShot) || !npc.m_dvvrShot.live || !IsDefined(weapon) {
    return direct;
  }
  shot = npc.m_dvvrShot;
  shot.coned = true;
  shot.direct = direct;
  if !Vector4.IsZero(targetPosition) {
    to = targetPosition - weapon.GetWorldPosition();
    shot.angle = AbsF(Vector4.GetAngleDegAroundAxis(to, weapon.GetWorldForward(), weaponOwner.GetWorldUp()));
    shot.allowed = MinF(3.0 * Vector4.Length(to), 15.0);
  }
  if !direct && shot.canForce && shot.rolled && shot.hit && !Vector4.IsZero(targetPosition) {
    shot.forced = true;
    shot.direct = true;
    return true;
  }
  if !direct && shot.sure && !Vector4.IsZero(targetPosition) {
    shot.sureForced = true;
    shot.direct = true;
    return true;
  }
  return direct;
}

@wrapMethod(DamageSystem)
private final func ModifyHitData(hitEvent: ref<gameHitEvent>) -> Void {
  let tally: ref<DVVRTally>;
  let box: CName;
  let shooter: ref<NPCPuppet>;
  let player: ref<PlayerPuppet>;
  let data: ref<AttackData>;
  let wide: ref<DVVRTally>;
  if IsDefined(hitEvent) && IsDefined(hitEvent.target) && hitEvent.target.IsPlayer() {
    wide = DVVRTally.Get(hitEvent.target.GetGame());
    if IsDefined(wide) {
      wide.WideClear();
    }
  }
  wrappedMethod(hitEvent);
  if !IsDefined(hitEvent) || !IsDefined(hitEvent.target) || !hitEvent.target.IsPlayer() || !IsDefined(hitEvent.attackData) {
    return;
  }
  shooter = hitEvent.attackData.GetInstigator() as NPCPuppet;
  if !IsDefined(shooter) || NotEquals(hitEvent.attackData.GetAttackType(), gamedataAttackType.Ranged) {
    return;
  }
  tally = DVVRTally.Get(hitEvent.target.GetGame());
  if !IsDefined(tally) {
    return;
  }
  if ArraySize(hitEvent.hitRepresentationResult.hitShapes) > 0 {
    box = hitEvent.hitRepresentationResult.hitShapes[0].hitShapeName;
  }
  tally.Reached(Equals(box, n"torso_upper") || Equals(box, n"torso_lower"), shooter.m_dvvrLastDist > 0.0 && shooter.m_dvvrLastDist <= DVVRTally.Range(DVVRSettings.Get(hitEvent.target.GetGame())));
  player = hitEvent.target as PlayerPuppet;
  data = hitEvent.attackData;
  if IsDefined(player) {
    tally.ReachedLook(DVVRAim.Look(player, shooter.GetWorldPosition()) > 45.0, data.HasFlag(hitFlag.WasBulletDeflected) || data.HasFlag(hitFlag.WasBulletParried) || data.HasFlag(hitFlag.WasBulletBlocked) || data.HasFlag(hitFlag.WasBlocked) || data.HasFlag(hitFlag.WasDeflected), data.HasFlag(hitFlag.DamageNullified));
    tally.WideAfter(data.HasFlag(hitFlag.WasBulletDeflected) || data.HasFlag(hitFlag.WasBulletParried) || data.HasFlag(hitFlag.WasBulletBlocked));
    tally.ReachedBand(DVVRAim.Look(player, shooter.GetWorldPosition()), data.HasFlag(hitFlag.WasBulletDeflected) || data.HasFlag(hitFlag.WasBulletParried) || data.HasFlag(hitFlag.WasBulletBlocked) || data.HasFlag(hitFlag.WasBlocked));
    tally.MeetHit(player, hitEvent, DVVRAim.Look(player, shooter.GetWorldPosition()), GameInstance.GetTimeSystem(player.GetGame()).IsTimeDilationActive());
  }
}

@wrapMethod(DamageManager)
private final static func CanBlockBullet(hitEvent: ref<gameHitEvent>) -> Bool {
  let player: ref<PlayerPuppet>;
  let weapon: ref<WeaponObject>;
  let cam: Vector4;
  let cone: Float;
  let tally: ref<DVVRTally>;
  if wrappedMethod(hitEvent) {
    return true;
  }
  if !IsDefined(hitEvent) || !IsDefined(hitEvent.attackData) {
    return false;
  }
  player = hitEvent.target as PlayerPuppet;
  if !IsDefined(player) {
    return false;
  }
  cone = DVVRTally.Cone(DVVRSettings.Get(player.GetGame()));
  if cone <= 45.0 {
    return false;
  }
  weapon = GameObject.GetActiveWeapon(player);
  if !IsDefined(weapon) || !weapon.IsBlade() {
    return false;
  }
  if !AttackData.IsRangedOnly(hitEvent.attackData.GetAttackType()) {
    return false;
  }
  if PlayerDevelopmentSystem.GetData(player).IsNewPerkBought(gamedataNewPerkType.Reflexes_Right_Milestone_2) < 2 {
    return false;
  }
  cam = GameInstance.GetCameraSystem(player.GetGame()).GetActiveCameraForward();
  if Vector4.IsZero(cam) || Vector4.IsZero(hitEvent.hitDirection) {
    return false;
  }
  if Vector4.GetAngleBetween(hitEvent.hitDirection, cam) <= 180.0 - cone {
    return false;
  }
  if AbsF(Vector4.GetAngleDegAroundAxis(player.GetWorldForward(), cam, player.GetWorldUp())) > TweakDBInterface.GetFloat(t"player.melee.maxLookbackDefendAngle", 150.0) {
    return false;
  }
  tally = DVVRTally.Get(player.GetGame());
  if IsDefined(tally) {
    tally.Widened();
  }
  return true;
}

@wrapMethod(AIWeapon)
public final static func SetAttackBasedOnTimeDilation(owner: wref<GameObject>, weapon: wref<WeaponObject>, opt overrideRangedAttack: TweakDBID) -> Void {
  let npc: ref<NPCPuppet>;
  let settings: ref<DVVRSettings>;
  let pack: wref<RangedAttackPackage_Record>;
  let attack: wref<RangedAttack_Record>;
  let projectile: wref<Attack_Projectile_Record>;
  wrappedMethod(owner, weapon, overrideRangedAttack);
  npc = owner as NPCPuppet;
  if !IsDefined(npc) || !IsDefined(weapon) || !IsDefined(npc.m_dvvrShot) || !npc.m_dvvrShot.live {
    return;
  }
  settings = DVVRSettings.Get(npc.GetGame());
  if !IsDefined(settings) || !settings.projectiles {
    return;
  }
  if GameInstance.GetTimeSystem(npc.GetGame()).IsTimeDilationActive() {
    return;
  }
  if StatusEffectSystem.ObjectHasStatusEffect(npc, t"BaseStatusEffect.SuicideWithWeapon") {
    return;
  }
  if IsDefined(GameInstance.GetTransactionSystem(weapon.GetGame()).GetItemInSlot(weapon, t"AttachmentSlots.DamageMod")) {
    return;
  }
  if TDBID.IsValid(overrideRangedAttack) {
    attack = TweakDBInterface.GetRangedAttackRecord(overrideRangedAttack);
  } else {
    pack = weapon.GetCurrentRangedAttack();
    if IsDefined(pack) {
      attack = pack.DefaultFire();
    }
  }
  if !IsDefined(attack) {
    return;
  }
  projectile = attack.NPCTimeDilated();
  if !IsDefined(projectile) {
    return;
  }
  if weapon.SetAttack(projectile.GetID()) {
    npc.m_dvvrShot.projectile = true;
  }
}
