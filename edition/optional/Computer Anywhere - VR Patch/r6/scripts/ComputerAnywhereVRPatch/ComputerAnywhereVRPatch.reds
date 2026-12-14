module ComputerAnywhereVRPatch

@if(ModuleExists("Codeware"))
public func CAVRLog(text: String) -> Void {
  if !CAVRDebugOn() {
    return;
  }
  ModLog(n"ComputerVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func CAVRDebugOn() -> Bool {
  let slot: ref<ReflectionStaticFunc> = CAVRPortFind(n"GetVRSharedSlot");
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

@if(ModuleExists("Codeware"))
public func CAVRFail(text: String) -> Void {
  ModLog(n"ComputerVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func CAVRYes(value: Bool) -> String {
  return value ? "yes" : "no";
}

@if(ModuleExists("Codeware"))
public struct CAVRPose {
  public let pos: Vector4;
  public let rot: Quaternion;
}


@if(ModuleExists("Codeware"))
public func CAVRFileMask() -> Uint64 {
  return 15ul;
}

@if(ModuleExists("Codeware"))
public func CAVRScreenMask() -> Uint64 {
  return 4ul;
}

@if(ModuleExists("Codeware"))
public func CAVRScreenWide() -> Float {
  return 0.2338;
}

@if(ModuleExists("Codeware"))
public func CAVRScreenMiddle() -> Vector4 {
  return Vector4(0.0049, -0.09745, 0.0077, 0.0);
}


@if(ModuleExists("Codeware"))
public func CAVRVec(x: Float, y: Float, z: Float) -> Vector4 {
  return Vector4(x, y, z, 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRPoint(at: Vector4) -> Vector4 {
  return Vector4(at.X, at.Y, at.Z, 1.0);
}

@if(ModuleExists("Codeware"))
public func CAVRAdd(a: Vector4, b: Vector4) -> Vector4 {
  return Vector4(a.X + b.X, a.Y + b.Y, a.Z + b.Z, 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRSub(a: Vector4, b: Vector4) -> Vector4 {
  return Vector4(a.X - b.X, a.Y - b.Y, a.Z - b.Z, 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRTimes(a: Vector4, f: Float) -> Vector4 {
  return Vector4(a.X * f, a.Y * f, a.Z * f, 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRLen(a: Vector4) -> Float {
  return SqrtF(a.X * a.X + a.Y * a.Y + a.Z * a.Z);
}

@if(ModuleExists("Codeware"))
public func CAVRFar(a: Vector4, b: Vector4) -> Float {
  return CAVRLen(CAVRSub(a, b));
}

@if(ModuleExists("Codeware"))
public func CAVRDir(a: Vector4) -> Vector4 {
  let length: Float = CAVRLen(a);
  if length < 0.000001 {
    return Vector4(0.0, 0.0, 0.0, 0.0);
  };
  return CAVRTimes(a, 1.0 / length);
}

@if(ModuleExists("Codeware"))
public func CAVRUnit(q: Quaternion) -> Quaternion {
  let u: Quaternion;
  let length: Float = SqrtF(q.i * q.i + q.j * q.j + q.k * q.k + q.r * q.r);
  if length < 0.000001 {
    u.i = 0.0;
    u.j = 0.0;
    u.k = 0.0;
    u.r = 1.0;
    return u;
  };
  u.i = q.i / length;
  u.j = q.j / length;
  u.k = q.k / length;
  u.r = q.r / length;
  return u;
}

@if(ModuleExists("Codeware"))
public func CAVRMul(a: Quaternion, b: Quaternion) -> Quaternion {
  let q: Quaternion;
  q.r = a.r * b.r - a.i * b.i - a.j * b.j - a.k * b.k;
  q.i = a.r * b.i + a.i * b.r + a.j * b.k - a.k * b.j;
  q.j = a.r * b.j - a.i * b.k + a.j * b.r + a.k * b.i;
  q.k = a.r * b.k + a.i * b.j - a.j * b.i + a.k * b.r;
  return q;
}

@if(ModuleExists("Codeware"))
public func CAVRConj(a: Quaternion) -> Quaternion {
  let q: Quaternion;
  q.i = 0.0 - a.i;
  q.j = 0.0 - a.j;
  q.k = 0.0 - a.k;
  q.r = a.r;
  return q;
}

@if(ModuleExists("Codeware"))
public func CAVRTurn(q: Quaternion, v: Vector4) -> Vector4 {
  let cx: Float = q.j * v.Z - q.k * v.Y;
  let cy: Float = q.k * v.X - q.i * v.Z;
  let cz: Float = q.i * v.Y - q.j * v.X;
  let dx: Float = q.j * cz - q.k * cy;
  let dy: Float = q.k * cx - q.i * cz;
  let dz: Float = q.i * cy - q.j * cx;
  return Vector4(v.X + 2.0 * (q.r * cx + dx), v.Y + 2.0 * (q.r * cy + dy), v.Z + 2.0 * (q.r * cz + dz), 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRFromAxes(x: Vector4, y: Vector4, z: Vector4) -> Quaternion {
  let q: Quaternion;
  let s: Float;
  let trace: Float = x.X + y.Y + z.Z;
  if trace > 0.0 {
    s = SqrtF(trace + 1.0) * 2.0;
    q.r = 0.25 * s;
    q.i = (y.Z - z.Y) / s;
    q.j = (z.X - x.Z) / s;
    q.k = (x.Y - y.X) / s;
    return CAVRUnit(q);
  };
  if x.X > y.Y && x.X > z.Z {
    s = SqrtF(1.0 + x.X - y.Y - z.Z) * 2.0;
    q.r = (y.Z - z.Y) / s;
    q.i = 0.25 * s;
    q.j = (y.X + x.Y) / s;
    q.k = (z.X + x.Z) / s;
    return CAVRUnit(q);
  };
  if y.Y > z.Z {
    s = SqrtF(1.0 + y.Y - x.X - z.Z) * 2.0;
    q.r = (z.X - x.Z) / s;
    q.i = (y.X + x.Y) / s;
    q.j = 0.25 * s;
    q.k = (z.Y + y.Z) / s;
    return CAVRUnit(q);
  };
  s = SqrtF(1.0 + z.Z - x.X - y.Y) * 2.0;
  q.r = (x.Y - y.X) / s;
  q.i = (z.X + x.Z) / s;
  q.j = (z.Y + y.Z) / s;
  q.k = 0.25 * s;
  return CAVRUnit(q);
}

@if(ModuleExists("Codeware"))
public func CAVRPoseOf(pos: Vector4, rot: Quaternion) -> CAVRPose {
  let p: CAVRPose;
  p.pos = Vector4(pos.X, pos.Y, pos.Z, 0.0);
  p.rot = CAVRUnit(rot);
  return p;
}

@if(ModuleExists("Codeware"))
public func CAVRCompose(a: CAVRPose, b: CAVRPose) -> CAVRPose {
  let p: CAVRPose;
  p.rot = CAVRUnit(CAVRMul(a.rot, b.rot));
  p.pos = CAVRAdd(a.pos, CAVRTurn(a.rot, b.pos));
  return p;
}

@if(ModuleExists("Codeware"))
public func CAVRInverse(a: CAVRPose) -> CAVRPose {
  let p: CAVRPose;
  p.rot = CAVRConj(a.rot);
  p.pos = CAVRTimes(CAVRTurn(p.rot, a.pos), -1.0);
  return p;
}

@if(ModuleExists("Codeware"))
public func CAVRMeshAt(middle: Vector4, heading: Vector4, scale: Float) -> CAVRPose {
  let p: CAVRPose;
  let x: Vector4 = Vector4(0.0 - heading.Y, heading.X, 0.0, 0.0);
  let y: Vector4 = Vector4(0.0, 0.0, -1.0, 0.0);
  let z: Vector4 = Vector4(0.0 - heading.X, 0.0 - heading.Y, 0.0, 0.0);
  p.rot = CAVRFromAxes(x, y, z);
  p.pos = CAVRSub(middle, CAVRTurn(p.rot, CAVRTimes(CAVRScreenMiddle(), scale)));
  return p;
}

@if(ModuleExists("Codeware"))
public func CAVREntityAt(meshAt: CAVRPose, inEntity: CAVRPose) -> CAVRPose {
  return CAVRCompose(meshAt, CAVRInverse(inEntity));
}

@if(ModuleExists("Codeware"))
public func CAVRLocalFor(entity: CAVRPose, parentInEntity: CAVRPose, meshAt: CAVRPose) -> CAVRPose {
  return CAVRCompose(CAVRInverse(CAVRCompose(entity, parentInEntity)), meshAt);
}

@if(ModuleExists("Codeware"))
public func CAVRAlike(a: Quaternion, b: Quaternion) -> Float {
  return AbsF(a.i * b.i + a.j * b.j + a.k * b.k + a.r * b.r);
}

@if(ModuleExists("Codeware"))
public func CAVRWithin(value: Float, low: Float, high: Float, usual: Float) -> Float {
  if value >= low && value <= high {
    return value;
  };
  if value < low {
    return low;
  };
  if value > high {
    return high;
  };
  return usual;
}


@if(ModuleExists("Codeware"))
public func CAVRNum(value: Float) -> String {
  return FloatToStringPrec(value, 4);
}

@if(ModuleExists("Codeware"))
public func CAVRAt(at: Vector4) -> String {
  return "(" + CAVRNum(at.X) + ", " + CAVRNum(at.Y) + ", " + CAVRNum(at.Z) + ")";
}

@if(ModuleExists("Codeware"))
public func CAVRQuat(q: Quaternion) -> String {
  return "(i " + FloatToStringPrec(q.i, 5) + " j " + FloatToStringPrec(q.j, 5) + " k " + FloatToStringPrec(q.k, 5)
    + " r " + FloatToStringPrec(q.r, 5) + ")";
}

@if(ModuleExists("Codeware"))
public func CAVRPoseText(p: CAVRPose) -> String {
  return CAVRAt(p.pos) + " " + CAVRQuat(p.rot);
}

@if(ModuleExists("Codeware"))
public func CAVRScaleText(scale: Vector3) -> String {
  return "(" + CAVRNum(scale.X) + ", " + CAVRNum(scale.Y) + ", " + CAVRNum(scale.Z) + ")";
}


@if(ModuleExists("Codeware"))
public func CAVRIsTablet(device: wref<Device>) -> Bool {
  return IsDefined(device) && device.GetTemplatePath() == r"base\\quest\\deceptious_quests\\tablet_computer.ent";
}

@if(ModuleExists("Codeware"))
public func CAVRModThere() -> Bool {
  return IsDefined(TweakDBInterface.GetPropRecord(t"Props.distance_tester"));
}

@if(ModuleExists("Codeware"))
public func CAVRHudWindow() -> Vector2 {
  let ink: ref<inkSystem> = GameInstance.GetInkSystem();
  if IsDefined(ink) {
    let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkHUDLayer");
    if IsDefined(layer) {
      let window: wref<inkVirtualWindow> = layer.GetVirtualWindow();
      if IsDefined(window) {
        return window.GetSize();
      };
    };
  };
  return Vector2(0.0, 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVROneEye(window: Vector2) -> Bool {
  if window.Y < 1.0 {
    return false;
  };
  let shape: Float = window.X / window.Y;
  return shape >= 0.85 && shape <= 1.15;
}

@if(ModuleExists("Codeware"))
public func CAVRMeshPose(mesh: wref<MeshComponent>) -> CAVRPose {
  let world: Matrix = mesh.GetLocalToWorld();
  let p: CAVRPose;
  let at: Vector4 = Matrix.GetTranslation(world);
  p.pos = Vector4(at.X, at.Y, at.Z, 0.0);
  p.rot = CAVRFromAxes(CAVRDir(Matrix.GetAxisX(world)), CAVRDir(Matrix.GetAxisY(world)), CAVRDir(Matrix.GetAxisZ(world)));
  return p;
}

@if(ModuleExists("Codeware"))
public func CAVRAxes(mesh: wref<MeshComponent>) -> Vector4 {
  let world: Matrix = mesh.GetLocalToWorld();
  return Vector4(CAVRLen(Matrix.GetAxisX(world)), CAVRLen(Matrix.GetAxisY(world)), CAVRLen(Matrix.GetAxisZ(world)), 0.0);
}

@if(ModuleExists("Codeware"))
public func CAVRFieldPose(mesh: wref<MeshComponent>) -> CAVRPose {
  let field: WorldTransform = mesh.worldTransform;
  return CAVRPoseOf(WorldPosition.ToVector4(WorldTransform.GetWorldPosition(field)), WorldTransform.GetOrientation(field));
}

@if(ModuleExists("Codeware"))
public func CAVRGameTurn(mesh: wref<MeshComponent>) -> Quaternion {
  return CAVRUnit(Matrix.ToQuat(mesh.GetLocalToWorld()));
}

@if(ModuleExists("Codeware"))
public func CAVRPlacedPose(part: wref<IPlacedComponent>) -> CAVRPose {
  let world: Matrix = part.GetLocalToWorld();
  let p: CAVRPose;
  let at: Vector4 = Matrix.GetTranslation(world);
  p.pos = Vector4(at.X, at.Y, at.Z, 0.0);
  p.rot = CAVRFromAxes(CAVRDir(Matrix.GetAxisX(world)), CAVRDir(Matrix.GetAxisY(world)), CAVRDir(Matrix.GetAxisZ(world)));
  return p;
}


@if(ModuleExists("Codeware"))
public class CAVRSettings extends ScriptableSystem {
  @runtimeProperty("ModSettings.mod", "Computer Anywhere - VR Patch")
  @runtimeProperty("ModSettings.category", "Projection")
  @runtimeProperty("ModSettings.displayName", "Computer screen as a projection")
  @runtimeProperty("ModSettings.description", "On: the computer you take out anywhere is a large screen standing in front of you. Off: the tablet in V's hands, as without this patch. Read each time the computer comes out.")
  public let projection: Bool = true;

  @runtimeProperty("ModSettings.mod", "Computer Anywhere - VR Patch")
  @runtimeProperty("ModSettings.category", "Projection")
  @runtimeProperty("ModSettings.displayName", "Distance")
  @runtimeProperty("ModSettings.description", "How far in front of your head the screen stands, in metres. A wall nearer than that brings it closer and makes it smaller.")
  @runtimeProperty("ModSettings.step", "0.05")
  @runtimeProperty("ModSettings.min", "0.6")
  @runtimeProperty("ModSettings.max", "1.6")
  public let distance: Float = 1.0;

  @runtimeProperty("ModSettings.mod", "Computer Anywhere - VR Patch")
  @runtimeProperty("ModSettings.category", "Projection")
  @runtimeProperty("ModSettings.displayName", "Width")
  @runtimeProperty("ModSettings.description", "How wide the screen is, in metres. It is 9/16 as high.")
  @runtimeProperty("ModSettings.step", "0.05")
  @runtimeProperty("ModSettings.min", "0.6")
  @runtimeProperty("ModSettings.max", "2.0")
  public let width: Float = 1.25;

  @runtimeProperty("ModSettings.mod", "Computer Anywhere - VR Patch")
  @runtimeProperty("ModSettings.category", "Pointer (all computers)")
  @runtimeProperty("ModSettings.displayName", "Point with the hand")
  @runtimeProperty("ModSettings.description", "On: while you use any computer, a white laser from your main hand is the cursor on its screen and the trigger clicks. Off: the cursor in the middle of your view and X, as before. Needs VR port r105 or later.")
  public let pointer: Bool = true;

  private func OnAttach() -> Void {
    CAVRSettingsListen(this, true);
    let port: ref<CAVRPort> = CAVRPort.Get();
    if IsDefined(port) {
      port.Pointer();
    };
  }

  private func OnDetach() -> Void {
    CAVRSettingsListen(this, false);
  }

  public static func Get() -> ref<CAVRSettings> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"ComputerAnywhereVRPatch.CAVRSettings") as CAVRSettings;
  }
}

@if(ModuleExists("Codeware") && ModuleExists("ModSettingsModule"))
public func CAVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
  if on {
    ModSettings.RegisterListenerToClass(settings);
  } else {
    ModSettings.UnregisterListenerToClass(settings);
  };
}

@if(ModuleExists("Codeware") && ModuleExists("ModSettingsModule"))
public func CAVRModSettingsThere() -> Bool {
  return true;
}

@if(ModuleExists("Codeware") && !ModuleExists("ModSettingsModule"))
public func CAVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
}

@if(ModuleExists("Codeware") && !ModuleExists("ModSettingsModule"))
public func CAVRModSettingsThere() -> Bool {
  return false;
}


@if(ModuleExists("Codeware"))
public func CAVRPortFind(name: CName) -> ref<ReflectionStaticFunc> {
  return Reflection.GetGlobalFunction(name);
}

@if(ModuleExists("Codeware"))
public func CAVRPortCall(name: CName, on: Bool, out found: Bool, out made: Bool) -> Bool {
  found = false;
  made = false;
  let target: ref<ReflectionStaticFunc> = CAVRPortFind(name);
  if !IsDefined(target) {
    return false;
  };
  found = true;
  let args: array<Variant>;
  ArrayPush(args, ToVariant(on));
  let status: Bool = false;
  let answer: Variant = target.Call(args, status);
  made = status;
  if !status {
    return false;
  };
  return FromVariant<Bool>(answer);
}

@if(ModuleExists("Codeware"))
public func CAVRTrue(value: Bool) -> String {
  return value ? "true" : "false";
}

@if(ModuleExists("Codeware"))
public class CAVRPort extends ScriptableSystem {
  private let m_saidFound: Bool;
  private let m_saidPointerOn: Bool;
  private let m_saidPointerOff: Bool;
  private let m_saidKeepOn: Bool;
  private let m_saidKeepOff: Bool;

  public static func Get() -> ref<CAVRPort> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"ComputerAnywhereVRPatch.CAVRPort") as CAVRPort;
  }

  private func OnAttach() -> Void {
    this.Pointer();
  }

  private func Found() -> Void {
    if this.m_saidFound {
      return;
    };
    this.m_saidFound = true;
    let pointer: Bool = IsDefined(CAVRPortFind(n"VRComputerPointer"));
    let keep: Bool = IsDefined(CAVRPortFind(n"VRComputerScreenKeep"));
    CAVRLog(s"ANY-04 VRComputerPointer found: \(CAVRYes(pointer)), VRComputerScreenKeep found: \(CAVRYes(keep)) (the VR port's two functions, r105 and later, looked up by their names; one that is not found is never called; said once a session)");
  }

  public func Pointer() -> Void {
    this.Found();
    let settings: ref<CAVRSettings> = CAVRSettings.Get();
    let on: Bool = true;
    if IsDefined(settings) {
      on = settings.pointer;
    };
    let found: Bool;
    let made: Bool;
    let answer: Bool = CAVRPortCall(n"VRComputerPointer", on, found, made);
    if !found || (on ? this.m_saidPointerOn : this.m_saidPointerOff) {
      return;
    };
    if on {
      this.m_saidPointerOn = true;
    } else {
      this.m_saidPointerOff = true;
    };
    CAVRLog(s"ANY-04 VRComputerPointer(\(CAVRTrue(on))) called, returned \(CAVRTrue(answer)) (the call was made: \(CAVRYes(made)); true: the pointer is on and the port's hooks for it are in). Said at the first call with this value in a session");
  }

  public func Keep(on: Bool) -> Void {
    this.Found();
    let found: Bool;
    let made: Bool;
    let answer: Bool = CAVRPortCall(n"VRComputerScreenKeep", on, found, made);
    if !found || (on ? this.m_saidKeepOn : this.m_saidKeepOff) {
      return;
    };
    if on {
      this.m_saidKeepOn = true;
    } else {
      this.m_saidKeepOff = true;
    };
    CAVRLog(s"ANY-04 VRComputerScreenKeep(\(CAVRTrue(on))) called, returned \(CAVRTrue(answer)) (the call was made: \(CAVRYes(made)); true: it is asked for and the port's hooks for it are in). Said at the first call with this value in a session");
  }
}


@if(ModuleExists("Codeware"))
public class CAVRLook extends DelayCallback {
  public let projection: wref<CAVRProjection>;
  public let use: Int32;

  public func Call() -> Void {
    if IsDefined(this.projection) {
      this.projection.Look(this.use);
    };
  }
}

@if(ModuleExists("Codeware"))
public class CAVRFrame extends DelayCallback {
  public let projection: wref<CAVRProjection>;
  public let use: Int32;

  public func Call() -> Void {
    if IsDefined(this.projection) {
      this.projection.Frame(this.use);
    };
  }
}


@if(ModuleExists("Codeware"))
public class CAVRProjection extends ScriptableSystem {
  private let m_use: Int32;
  private let m_phase: Int32;
  private let m_tier: Int32;
  private let m_device: wref<Device>;
  private let m_mesh: wref<MeshComponent>;
  private let m_wasScale: Vector3;
  private let m_wasMask: Uint64;
  private let m_wasLocal: CAVRPose;
  private let m_taken: CAVRPose;
  private let m_meshAt: CAVRPose;
  private let m_entityAt: CAVRPose;
  private let m_parentInEntity: CAVRPose;
  private let m_head: Vector4;
  private let m_meshOff: Bool;
  private let m_localSet: Bool;
  private let m_endAt: Vector4;
  private let m_looks: Int32;
  private let m_phaseLooks: Int32;
  private let m_frames: Int32;
  private let m_sinceLook: Int32;
  private let m_bad: Int32;
  private let m_worst: Float;
  private let m_fieldGood: Bool;
  private let m_refMatrix: CAVRPose;
  private let m_refField: CAVRPose;
  private let m_seen: CAVRPose;
  private let m_seenOff: Float;
  private let m_seenTurn: Float;
  private let m_seenBy: String;
  private let m_seenStale: Bool;
  private let m_proven: Bool;
  private let m_tierSeen: Bool;
  private let m_tierLow: Int32;
  private let m_again: Bool;
  private let m_screen: wref<worlduiWidgetComponent>;
  private let m_wasArea: Float;
  private let m_wasLow: Uint32;
  private let m_wasHigh: Uint32;
  private let m_wasAlways: Bool;
  private let m_sharp: Bool;
  private let m_boxMeshAt: CAVRPose;
  private let m_boxAt: CAVRPose;
  private let m_size: Float;
  private let m_boxSeen: Int32;
  private let m_saidNoMesh: Bool;
  private let m_saidMonitor: Bool;
  private let m_saidNoSettings: Bool;

  public static func Get() -> ref<CAVRProjection> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"ComputerAnywhereVRPatch.CAVRProjection") as CAVRProjection;
  }

  private func OnAttach() -> Void {
    if CAVRModThere() {
      CAVRLog(s"ANY-02 ready: the computer of Computer Anywhere as a projection in front of the head (Mod Settings there: \(CAVRYes(CAVRModSettingsThere())))");
    } else {
      CAVRFail("ANY-02 nothing is done: Computer Anywhere's record Props.distance_tester is not there, the mod is not installed (said once a session)");
    };
  }

  private func OnDetach() -> Void {
    if this.Live() {
      this.PutBack("the game session ends", false);
    };
    if this.m_phase == 5 {
      this.Finish("the game session ends");
    };
  }

  private func Live() -> Bool {
    return (this.m_phase >= 1 && this.m_phase <= 4) || this.m_phase == 6;
  }

  public func Evaluated(device: wref<Device>, part: wref<IComponent>, screen: wref<IComponent>, on: Bool) -> Void {
    if !on {
      if this.Live() {
        this.PutBack("the game looked at the screen mode again and it is off (EvaluateCameraZoomState)", false);
      };
      return;
    };
    if this.Live() {
      if IsDefined(this.m_device) && Equals(this.m_device, device) {
        if !this.m_again {
          this.m_again = true;
          CAVRLog(s"ANY-02 use \(this.m_use): the game looked at the screen mode again and it is still on: nothing is done (said once a use)");
        };
        return;
      };
      this.PutBack("the screen mode came on for another entity than the one this use began with", false);
    };
    if this.m_phase == 5 {
      this.Finish("the computer comes out again");
    };
    this.Start(device, part, screen);
  }

  private func Start(device: wref<Device>, part: wref<IComponent>, screen: wref<IComponent>) -> Void {
    let game: GameInstance = GetGameInstance();
    this.m_use += 1;
    this.m_phase = 0;
    let use: Int32 = this.m_use;
    let on: Bool = true;
    let far: Float = 1.0;
    let wide: Float = 1.25;
    let listening: Bool = false;
    let settings: ref<CAVRSettings> = CAVRSettings.Get();
    if IsDefined(settings) {
      on = settings.projection;
      far = settings.distance;
      wide = settings.width;
      listening = CAVRModSettingsThere();
    };
    let farRead: Float = far;
    let wideRead: Float = wide;
    far = CAVRWithin(far, 0.6, 1.6, 1.0);
    wide = CAVRWithin(wide, 0.6, 2.0, 1.25);
    if !listening && !this.m_saidNoSettings {
      this.m_saidNoSettings = true;
      CAVRLog(s"ANY-02 Mod Settings is not installed (or the settings object is not there: \(CAVRYes(!IsDefined(settings)))): the defaults are used, projection on, distance 1.0 m, width 1.25 m (said once a session)");
    };
    let hud: Vector2 = CAVRHudWindow();
    CAVRLog(s"ANY-02 use \(use): the tablet's screen mode is on. Settings as read: projection \(CAVRYes(on)), distance \(CAVRNum(farRead)) m, width \(CAVRNum(wideRead)) m (used: \(CAVRNum(far)) and \(CAVRNum(wide))); Mod Settings there: \(CAVRYes(listening)); HUD window \(hud.X) x \(hud.Y), one eye's picture: \(CAVRYes(CAVROneEye(hud)))");
    if !on {
      CAVRLog(s"ANY-02 use \(use): the switch is off: nothing is done, the tablet stays in V's hands");
      return;
    };
    if !CAVROneEye(hud) {
      if !this.m_saidMonitor {
        this.m_saidMonitor = true;
        CAVRLog(s"ANY-02 use \(use): nothing is done: the HUD's window is not one eye's picture (a monitor, where the game's own zoom shows the screen) (said once a session)");
      };
      return;
    };
    let mesh: ref<MeshComponent> = part as MeshComponent;
    if !IsDefined(device) || !IsDefined(mesh) {
      if !this.m_saidNoMesh {
        this.m_saidNoMesh = true;
        CAVRLog(s"ANY-02 use \(use): nothing is done: the entity has no mesh component named computer (component found: \(CAVRYes(IsDefined(part)))) (said once a session)");
      };
      return;
    };
    let scale: Vector3 = mesh.visualScale;
    let mask: Uint64 = mesh.chunkMask;
    let enabled: Bool = mesh.IsEnabled();
    let local: CAVRPose = CAVRPoseOf(mesh.GetLocalPosition(), mesh.GetLocalOrientation());
    let taken: CAVRPose = CAVRPoseOf(device.GetWorldPosition(), device.GetWorldOrientation());
    let meshNow: CAVRPose = CAVRMeshPose(mesh);
    let fieldNow: CAVRPose = CAVRFieldPose(mesh);
    let fieldGood: Bool = CAVRFar(fieldNow.pos, meshNow.pos) <= 0.01 && CAVRAlike(fieldNow.rot, meshNow.rot) >= 0.999;
    let axes: Vector4 = CAVRAxes(mesh);
    let inEntity: CAVRPose = CAVRCompose(CAVRInverse(taken), meshNow);
    let entityForward: Vector4 = device.GetWorldForward();
    let ownForward: Vector4 = CAVRTurn(taken.rot, CAVRVec(0.0, 1.0, 0.0));
    let agreeForward: Float = entityForward.X * ownForward.X + entityForward.Y * ownForward.Y + entityForward.Z * ownForward.Z;
    let agreeTurn: Float = CAVRAlike(meshNow.rot, CAVRGameTurn(mesh));
    CAVRLog(s"ANY-02 use \(use) read before (1): scale \(CAVRScaleText(scale)), mask \(mask), mesh on \(CAVRYes(enabled)); the mesh's own place \(CAVRPoseText(local)); the lengths of its matrix's axes \(CAVRAt(axes))");
    CAVRLog(s"ANY-02 use \(use) read before (2): entity in the world \(CAVRPoseText(taken)); mesh in the world by its matrix \(CAVRPoseText(meshNow))");
    CAVRLog(s"ANY-02 use \(use) read before (3): mesh in the world by its world transform field \(CAVRPoseText(fieldNow)), the two readings agree: \(CAVRYes(fieldGood)); mesh in the entity \(CAVRPoseText(inEntity))");
    CAVRLog(s"ANY-02 use \(use) read before (4): this script's arithmetic against the game's own (1 is the same): the entity's forward \(FloatToStringPrec(agreeForward, 5)), the mesh's turn from its matrix \(FloatToStringPrec(agreeTurn, 5))");
    if AbsF(scale.X - 1.0) > 0.001 || AbsF(scale.Y - 1.0) > 0.001 || AbsF(scale.Z - 1.0) > 0.001 || mask != CAVRFileMask() || !enabled {
      CAVRLog(s"ANY-02 use \(use): left as it is: the mesh does not have the entity file's scale (1, 1, 1) and mask \(CAVRFileMask()), or it is off: something else has changed it, and nothing is scaled twice");
      return;
    };
    if AbsF(axes.X - 1.0) > 0.02 || AbsF(axes.Y - 1.0) > 0.02 || AbsF(axes.Z - 1.0) > 0.02 || CAVRLen(inEntity.pos) > 2.0 {
      CAVRLog(s"ANY-02 use \(use): left as it is: the mesh's matrix has a scale (the lengths of its axes, above, are not 1), or the mesh is \(CAVRNum(CAVRLen(inEntity.pos))) m from its entity");
      return;
    };
    if agreeForward < 0.999 || agreeTurn < 0.999 {
      CAVRLog(s"ANY-02 use \(use): left as it is: this script's arithmetic does not agree with the game's own (read before (4)): nothing is placed on it");
      return;
    };
    let camera: Transform;
    let cameras: ref<CameraSystem> = GameInstance.GetCameraSystem(game);
    if !IsDefined(cameras) || !cameras.GetActiveCameraWorldTransform(camera) {
      CAVRLog(s"ANY-02 use \(use): left as it is: the game gives no active camera");
      return;
    };
    let head: Vector4 = CAVRVec(camera.position.X, camera.position.Y, camera.position.Z);
    let looking: Vector4 = Quaternion.GetForward(camera.orientation);
    let heading: Vector4 = CAVRVec(looking.X, looking.Y, 0.0);
    let headingFrom: String = "the head";
    if CAVRLen(heading) < 0.3 {
      let player: ref<GameObject> = GameInstance.GetPlayerSystem(game).GetLocalPlayerControlledGameObject();
      if IsDefined(player) {
        let forward: Vector4 = player.GetWorldForward();
        heading = CAVRVec(forward.X, forward.Y, 0.0);
        headingFrom = "V (the head looks up or down)";
      };
    };
    if CAVRLen(heading) < 0.3 {
      CAVRLog(s"ANY-02 use \(use): left as it is: no level heading (the head looks \(CAVRAt(looking)))");
      return;
    };
    heading = CAVRDir(heading);
    let right: Vector4 = CAVRVec(heading.Y, 0.0 - heading.X, 0.0);
    let toMiddle: Vector4 = CAVRAdd(CAVRTimes(heading, far), CAVRVec(0.0, 0.0, -0.1));
    let rayMiddle: String;
    let rayLeft: String;
    let rayRight: String;
    let share: Float = this.Ray(game, head, CAVRAdd(head, toMiddle), rayMiddle);
    share = MinF(share, this.Ray(game, head, CAVRAdd(head, CAVRAdd(toMiddle, CAVRTimes(right, -0.5 * wide))), rayLeft));
    share = MinF(share, this.Ray(game, head, CAVRAdd(head, CAVRAdd(toMiddle, CAVRTimes(right, 0.5 * wide))), rayRight));
    let free: Float = share;
    share = MaxF(MinF(share, 1.0), 0.45 / far);
    let middle: Vector4 = CAVRAdd(head, CAVRTimes(toMiddle, share));
    let size: Float = wide * share / CAVRScreenWide();
    CAVRLog(s"ANY-02 use \(use) head: at \(CAVRAt(head)), looking \(CAVRAt(looking)), level heading \(CAVRAt(heading)) from \(headingFrom); V's scene tier \(this.SceneTier())");
    CAVRLog(s"ANY-02 use \(use) rays from the head against the world's static shapes: to the middle \(rayMiddle); to the left edge \(rayLeft); to the right edge \(rayRight); free share \(CAVRNum(free)), used \(CAVRNum(share)) (the screen never nearer than 0.45 m)");
    this.m_device = device;
    this.m_mesh = mesh;
    this.m_wasScale = scale;
    this.m_wasMask = mask;
    this.m_wasLocal = local;
    this.m_taken = taken;
    this.m_head = head;
    this.m_meshAt = CAVRMeshAt(middle, heading, size);
    this.m_entityAt = CAVREntityAt(this.m_meshAt, inEntity);
    this.m_parentInEntity = CAVRCompose(inEntity, CAVRInverse(local));
    this.m_meshOff = false;
    this.m_localSet = false;
    this.m_looks = 0;
    this.m_phaseLooks = 0;
    this.m_frames = 0;
    this.m_sinceLook = 0;
    this.m_bad = 0;
    this.m_worst = 0.0;
    this.m_tierSeen = false;
    this.m_tierLow = 0;
    this.m_again = false;
    this.m_fieldGood = fieldGood;
    this.m_refMatrix = meshNow;
    this.m_refField = fieldNow;
    this.m_proven = false;
    this.m_tier = 1;
    CAVRLog(s"ANY-02 use \(use) asked (1): the screen's middle at \(CAVRAt(middle)), \(CAVRNum(far * share)) m ahead and \(CAVRNum(0.1 * share)) m under the head, \(CAVRNum(wide * share)) m wide, scale \(CAVRNum(size)), mask \(CAVRScreenMask())");
    CAVRLog(s"ANY-02 use \(use) asked (2): the mesh at \(CAVRPoseText(this.m_meshAt)); the entity at \(CAVRPoseText(this.m_entityAt))");
    this.m_size = size;
    this.m_boxMeshAt = CAVRMeshAt(middle, heading, 1.0);
    this.m_boxAt = CAVREntityAt(this.m_boxMeshAt, inEntity);
    this.m_boxSeen = 0;
    this.m_screen = screen as worlduiWidgetComponent;
    this.m_sharp = false;
    this.m_phase = 6;
    if IsDefined(this.m_screen) {
      let properties: worlduiSceneWidgetProperties = this.m_screen.sceneWidgetProperties;
      this.m_wasArea = this.m_screen.screenAreaMultiplier;
      this.m_wasLow = this.m_screen.textureMinMipBias;
      this.m_wasHigh = this.m_screen.textureMaxMipBias;
      this.m_wasAlways = properties.isAlwaysVisible;
      CAVRLog(s"ANY-03 use \(use) the screen component terminalui, read before: \(this.ScreenText())");
      this.m_sharp = true;
      this.Sharpen(32.0, 6u, 0u, true);
      CAVRLog(s"ANY-03 use \(use) written (the flag is expected to do nothing), read back: \(this.ScreenText())");
    } else {
      CAVRLog(s"ANY-03 use \(use): the entity has no screen component terminalui of the class worlduiWidgetComponent (a component of that name found: \(CAVRYes(IsDefined(screen)))): its values are not written and the picture's detail stays the game's own; the rest is done");
    };
    CAVRLog(s"ANY-03 use \(use) the box first: the entity out of the hand, the mesh on and at its own size, to \(CAVRPoseText(this.m_boxAt)); the mesh then at \(CAVRPoseText(this.m_boxMeshAt)), its screen's middle on the asked screen's middle");
    this.Take();
    this.Stand(this.m_boxAt);
    this.Queue(0.05);
  }

  private func BeginOne() -> Void {
    let mesh: wref<MeshComponent> = this.m_mesh;
    let size: Float = this.m_size;
    this.m_phaseLooks = 0;
    this.m_refMatrix = CAVRMeshPose(mesh);
    this.m_refField = CAVRFieldPose(mesh);
    this.m_phase = 1;
    this.MeshOff();
    this.Write(Vector3(size, size, size), CAVRScreenMask());
    let wrote: Vector3 = mesh.visualScale;
    if AbsF(wrote.X - size) > 0.001 || AbsF(wrote.Y - size) > 0.001 || AbsF(wrote.Z - size) > 0.001 || mesh.chunkMask != CAVRScreenMask() {
      this.PutBack(s"tier 3, the tablet as without this patch: the scale and the mask read back as \(CAVRScaleText(wrote)) and \(mesh.chunkMask), not as written", true);
      return;
    };
    this.Stand(this.m_entityAt);
  }

  private func Ray(game: GameInstance, head: Vector4, to: Vector4, out text: String) -> Float {
    let way: Vector4 = CAVRSub(to, head);
    let length: Float = CAVRLen(way);
    let queries: ref<SpatialQueriesSystem> = GameInstance.GetSpatialQueriesSystem(game);
    if length < 0.01 || !IsDefined(queries) {
      text = "not cast";
      return 1.0;
    };
    let end: Vector4 = CAVRAdd(head, CAVRTimes(way, (length + 0.05) / length));
    let result: TraceResult;
    if queries.SyncRaycastByCollisionGroup(CAVRPoint(head), CAVRPoint(end), n"Static", result, true, false) {
      let reach: Float = CAVRFar(head, CAVRVec(result.position.X, result.position.Y, result.position.Z));
      text = s"stopped after \(CAVRNum(reach)) m of \(CAVRNum(length))";
      return MaxF(reach - 0.05, 0.0) / length;
    };
    text = s"free (\(CAVRNum(length)) m)";
    return 1.0;
  }

  private func SceneTier() -> Int32 {
    let game: GameInstance = GetGameInstance();
    let player: ref<GameObject> = GameInstance.GetPlayerSystem(game).GetLocalPlayerControlledGameObject();
    if !IsDefined(player) {
      return -1;
    };
    let board: ref<IBlackboard> = GameInstance.GetBlackboardSystem(game).GetLocalInstanced(player.GetEntityID(), GetAllBlackboardDefs().PlayerStateMachine);
    if !IsDefined(board) {
      return -1;
    };
    return board.GetInt(GetAllBlackboardDefs().PlayerStateMachine.SceneTier);
  }


  private func MeshOff() -> Void {
    this.m_mesh.Toggle(false);
    this.m_meshOff = true;
  }

  private func MeshOn() -> Void {
    this.m_mesh.Toggle(true);
    this.m_meshOff = false;
  }

  private func Write(scale: Vector3, mask: Uint64) -> Void {
    this.m_mesh.visualScale = scale;
    this.m_mesh.chunkMask = mask;
  }

  private func Take() -> Void {
    EntityGameInterface.UnbindTransform(this.m_device.GetEntity());
  }

  private func Stand(at: CAVRPose) -> Void {
    let to: WorldTransform;
    WorldTransform.SetPosition(to, CAVRPoint(at.pos));
    WorldTransform.SetOrientation(to, at.rot);
    this.m_device.SetWorldTransform(to);
  }

  private func Hang(at: CAVRPose) -> Void {
    this.m_mesh.SetLocalTransform(CAVRPoint(at.pos), at.rot);
  }


  private func Sharpen(area: Float, low: Uint32, high: Uint32, always: Bool) -> Void {
    let properties: worlduiSceneWidgetProperties = this.m_screen.sceneWidgetProperties;
    properties.isAlwaysVisible = always;
    this.m_screen.screenAreaMultiplier = area;
    this.m_screen.textureMinMipBias = low;
    this.m_screen.textureMaxMipBias = high;
    this.m_screen.sceneWidgetProperties = properties;
  }

  private func ScreenText() -> String {
    let properties: worlduiSceneWidgetProperties = this.m_screen.sceneWidgetProperties;
    let at: CAVRPose = CAVRPlacedPose(this.m_screen);
    return s"screenAreaMultiplier \(CAVRNum(this.m_screen.screenAreaMultiplier)), textureMinMipBias \(this.m_screen.textureMinMipBias), textureMaxMipBias \(this.m_screen.textureMaxMipBias), isAlwaysVisible \(CAVRYes(properties.isAlwaysVisible)), on \(CAVRYes(this.m_screen.IsEnabled())); in the world at \(CAVRPoseText(at))";
  }

  private func ScreenBack(out differs: String) -> String {
    if !this.m_sharp {
      return "the screen component's four values were not written in this use";
    };
    this.m_sharp = false;
    if !IsDefined(this.m_screen) {
      return "the screen component is gone with its entity: nothing of it is left to put back";
    };
    this.Sharpen(this.m_wasArea, this.m_wasLow, this.m_wasHigh, this.m_wasAlways);
    let properties: worlduiSceneWidgetProperties = this.m_screen.sceneWidgetProperties;
    let area: Float = this.m_screen.screenAreaMultiplier;
    let low: Uint32 = this.m_screen.textureMinMipBias;
    let high: Uint32 = this.m_screen.textureMaxMipBias;
    if AbsF(area - this.m_wasArea) > 0.0001 {
      differs = differs + " screenAreaMultiplier;";
    };
    if NotEquals(low, this.m_wasLow) {
      differs = differs + " textureMinMipBias;";
    };
    if NotEquals(high, this.m_wasHigh) {
      differs = differs + " textureMaxMipBias;";
    };
    if NotEquals(properties.isAlwaysVisible, this.m_wasAlways) {
      differs = differs + " isAlwaysVisible;";
    };
    return s"the screen component's screenAreaMultiplier \(CAVRNum(area)) (read before: \(CAVRNum(this.m_wasArea))), textureMinMipBias \(low) (\(this.m_wasLow)), textureMaxMipBias \(high) (\(this.m_wasHigh)), isAlwaysVisible \(CAVRYes(properties.isAlwaysVisible)) (\(CAVRYes(this.m_wasAlways)))";
  }


  private func Queue(seconds: Float) -> Void {
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if !IsDefined(delay) {
      if this.Live() {
        this.PutBack("no delay system: no look can be asked for", false);
      };
      if this.m_phase == 5 {
        this.Finish("no delay system");
      };
      return;
    };
    let look: ref<CAVRLook> = new CAVRLook();
    look.projection = this;
    look.use = this.m_use;
    delay.DelayCallback(look, seconds, false);
  }

  private func Keep(on: Bool) -> Void {
    let port: ref<CAVRPort> = CAVRPort.Get();
    if IsDefined(port) {
      port.Keep(on);
    };
  }

  public func Look(use: Int32) -> Void {
    if use != this.m_use || this.m_phase == 0 {
      return;
    };
    this.m_looks += 1;
    this.m_sinceLook = 0;
    this.Step();
    if this.m_phase == 0 {
      return;
    };
    if this.m_phase == 2 || this.m_phase == 4 {
      this.Keep(true);
    };
    this.Queue(this.m_phase == 1 || this.m_phase == 3 || this.m_phase == 6 ? 0.05 : 0.1);
  }

  private func Step() -> Void {
    if this.m_phase == 5 {
      this.Ending();
      return;
    };
    let why: String = this.Over();
    if StrLen(why) > 0 {
      this.PutBack(why, false);
      return;
    };
    this.m_phaseLooks += 1;
    if this.m_phase == 6 {
      this.PlacingBox();
      return;
    };
    if this.m_phase == 1 {
      this.PlacingOne();
      return;
    };
    if this.m_phase == 2 {
      this.HoldingOne();
      return;
    };
    if this.m_phase == 3 {
      this.PlacingTwo();
      return;
    };
    this.HoldingTwo();
  }

  private func Over() -> String {
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) {
      return "the entity or its mesh component is gone";
    };
    if !this.m_device.IsAttached() {
      return "the entity is no longer in the world";
    };
    let state: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
    if !IsDefined(state) || !state.IsAdvancedInteractionModeOn() {
      return "the device's screen mode is off";
    };
    let tier: Int32 = this.SceneTier();
    if tier >= 3 {
      this.m_tierSeen = true;
      this.m_tierLow = 0;
    } else {
      if this.m_tierSeen {
        this.m_tierLow += 1;
        if this.m_tierLow >= 3 {
          return s"the scene's mode is over: V's scene tier was 3 or more and is \(tier) in three looks running";
        };
      };
    };
    return "";
  }

  private func EntityPose() -> CAVRPose {
    return CAVRPoseOf(this.m_device.GetWorldPosition(), this.m_device.GetWorldOrientation());
  }

  private func Measure() -> Void {
    let byMatrix: CAVRPose = CAVRMeshPose(this.m_mesh);
    this.m_seen = byMatrix;
    this.m_seenBy = "its matrix";
    this.m_seenOff = CAVRFar(byMatrix.pos, this.m_meshAt.pos);
    this.m_seenStale = CAVRFar(byMatrix.pos, this.m_refMatrix.pos) < 0.001;
    if this.m_fieldGood {
      let byField: CAVRPose = CAVRFieldPose(this.m_mesh);
      let off: Float = CAVRFar(byField.pos, this.m_meshAt.pos);
      this.m_seenStale = this.m_seenStale && CAVRFar(byField.pos, this.m_refField.pos) < 0.001;
      if off < this.m_seenOff {
        this.m_seen = byField;
        this.m_seenBy = "its world transform field";
        this.m_seenOff = off;
      };
    };
    this.m_seenTurn = CAVRAlike(this.m_seen.rot, this.m_meshAt.rot);
  }

  private func SaySeen(when: String) -> Void {
    CAVRLog(s"ANY-02 use \(this.m_use) measured \(when): \(this.Seen())");
  }

  private func Seen() -> String {
    let text: String = s"the mesh, by \(this.m_seenBy), at \(CAVRPoseText(this.m_seen)), \(CAVRNum(this.m_seenOff)) m from its place, turned as asked \(FloatToStringPrec(this.m_seenTurn, 5))";
    if this.m_seenStale {
      text += " (no reading of it has moved since the placing began)";
    };
    return text;
  }

  private func Held() -> Bool {
    this.Measure();
    if this.m_seenOff > this.m_worst {
      this.m_worst = this.m_seenOff;
    };
    if this.m_seenOff <= 0.03 && this.m_seenTurn >= 0.999 {
      this.m_bad = 0;
      if !this.m_proven {
        this.m_proven = true;
        this.SaySeen("while shown");
      };
      return true;
    };
    this.m_bad += 1;
    return this.m_bad < 3;
  }

  private func PlacingBox() -> Void {
    let entity: CAVRPose = this.EntityPose();
    let seen: CAVRPose = CAVRMeshPose(this.m_mesh);
    let offEntity: Float = CAVRFar(entity.pos, this.m_boxAt.pos);
    let offMesh: Float = CAVRFar(seen.pos, this.m_boxMeshAt.pos);
    let turned: Float = CAVRAlike(seen.rot, this.m_boxMeshAt.rot);
    if offEntity <= 0.02 && offMesh <= 0.05 && turned >= 0.999 {
      this.m_boxSeen += 1;
    } else {
      this.m_boxSeen = 0;
    };
    if this.m_boxSeen < 2 && this.m_phaseLooks < 3 {
      return;
    };
    let said: String = this.m_boxSeen >= 2 ? "the box placed" : "the box NOT placed, tier 1 goes on all the same";
    CAVRLog(s"ANY-03 use \(this.m_use) \(said) (there in \(this.m_boxSeen) looks running, look \(this.m_phaseLooks)): entity at \(CAVRPoseText(entity)), \(CAVRNum(offEntity)) m from the box's pose; the mesh, on \(CAVRYes(this.m_mesh.IsEnabled())), by its matrix \(CAVRNum(offMesh)) m from its pose, turned as asked \(FloatToStringPrec(turned, 5))");
    if IsDefined(this.m_screen) {
      CAVRLog(s"ANY-03 use \(this.m_use) the screen component as the box was placed: \(this.ScreenText())");
    };
    this.BeginOne();
  }

  private func PlacingOne() -> Void {
    let entity: CAVRPose = this.EntityPose();
    let offEntity: Float = CAVRFar(entity.pos, this.m_entityAt.pos);
    this.Measure();
    let there: Bool = this.m_seenOff <= 0.05 && this.m_seenTurn >= 0.999;
    if offEntity <= 0.02 && (there || (this.m_seenStale && this.m_phaseLooks >= 2)) {
      this.m_proven = there;
      this.MeshOn();
      this.m_phase = 2;
      this.m_phaseLooks = 0;
      this.m_bad = 0;
      CAVRLog(s"ANY-02 use \(this.m_use) TIER 1 (out of the hand, stood at its place) after \(this.m_looks) looks: entity at \(CAVRPoseText(entity)), \(CAVRNum(offEntity)) m from its place");
      this.SaySeen("at the placing, the mesh still off");
      if !there {
        CAVRLog(s"ANY-02 use \(this.m_use): the game has not brought the mesh's place up to date while the mesh is off: it is turned on now and measured while it is shown");
      };
      this.Shown();
      return;
    };
    if this.m_phaseLooks >= 3 {
      CAVRLog(s"ANY-02 use \(this.m_use): tier 1 does not hold: after \(this.m_phaseLooks) looks the entity is at \(CAVRPoseText(entity)), \(CAVRNum(offEntity)) m from its place and \(CAVRNum(CAVRFar(entity.pos, this.m_taken.pos))) m from where it was taken. Tier 2 is tried");
      this.SaySeen("when tier 1 did not hold");
      this.BeginTwo();
    };
  }

  private func HoldingOne() -> Void {
    let entity: CAVRPose = this.EntityPose();
    let off: Float = CAVRFar(entity.pos, this.m_entityAt.pos);
    if off > 0.05 {
      let fromHand: Float = CAVRFar(entity.pos, this.m_taken.pos);
      if fromHand <= 0.5 {
        CAVRLog(s"ANY-02 use \(this.m_use): tier 1 did not hold: \(this.m_phaseLooks) looks after the mesh was turned on the entity is measured back at the hand, at \(CAVRPoseText(entity)), \(CAVRNum(off)) m from its place and \(CAVRNum(fromHand)) m from where it was taken. Tier 2 is tried");
        this.MeshOff();
        this.BeginTwo();
        return;
      };
      this.PutBack(s"the scene has taken the tablet back: the entity is \(CAVRNum(off)) m from its place, at \(CAVRAt(entity.pos))", false);
      return;
    };
    if !this.Held() {
      this.SaySeen("at the third bad look of tier 1");
      this.PutBack("tier 3, the tablet as without this patch: in tier 1 the screen is not measured within 3 cm of its place in three looks running", true);
    };
  }

  private func Shown() -> Void {
    CAVRLog(s"ANY-02 use \(this.m_use) shown, read back: scale \(CAVRScaleText(this.m_mesh.visualScale)), mask \(this.m_mesh.chunkMask), mesh on \(CAVRYes(this.m_mesh.IsEnabled())), the mesh's own place \(CAVRPoseText(CAVRPoseOf(this.m_mesh.GetLocalPosition(), this.m_mesh.GetLocalOrientation())))");
    if IsDefined(this.m_screen) {
      CAVRLog(s"ANY-03 use \(this.m_use) shown, the screen component read back (written in this use: \(CAVRYes(this.m_sharp))): \(this.ScreenText())");
    };
  }

  private func BeginTwo() -> Void {
    this.m_tier = 2;
    this.m_phase = 3;
    this.m_phaseLooks = 0;
    this.m_bad = 0;
    this.m_worst = 0.0;
    this.m_frames = 0;
    this.m_sinceLook = 0;
    this.m_proven = false;
    this.m_refMatrix = CAVRMeshPose(this.m_mesh);
    this.m_refField = CAVRFieldPose(this.m_mesh);
    this.m_localSet = true;
    this.Hang(CAVRLocalFor(this.EntityPose(), this.m_parentInEntity, this.m_meshAt));
    this.QueueFrame();
  }

  private func QueueFrame() -> Void {
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if !IsDefined(delay) {
      this.PutBack("tier 3, the tablet as without this patch: no delay system for tier 2's frames", true);
      return;
    };
    let frame: ref<CAVRFrame> = new CAVRFrame();
    frame.projection = this;
    frame.use = this.m_use;
    delay.DelayCallbackNextFrame(frame);
  }

  public func Frame(use: Int32) -> Void {
    if use != this.m_use || (this.m_phase != 3 && this.m_phase != 4) {
      return;
    };
    this.m_frames += 1;
    this.m_sinceLook += 1;
    if this.m_sinceLook > 600 {
      this.PutBack("no look of the watch in 600 frames of tier 2", false);
      if this.m_phase == 5 {
        this.Finish("the watch has stopped");
      };
      return;
    };
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) {
      this.PutBack("the entity or its mesh component is gone", false);
      return;
    };
    this.Hang(CAVRLocalFor(this.EntityPose(), this.m_parentInEntity, this.m_meshAt));
    this.QueueFrame();
  }

  private func PlacingTwo() -> Void {
    this.Measure();
    let there: Bool = this.m_seenOff <= 0.05 && this.m_seenTurn >= 0.999;
    if there || (this.m_seenStale && this.m_phaseLooks >= 2) {
      this.m_proven = there;
      this.MeshOn();
      this.m_phase = 4;
      this.m_phaseLooks = 0;
      this.m_bad = 0;
      CAVRLog(s"ANY-02 use \(this.m_use) TIER 2 (the mesh placed against the hand every frame) after \(this.m_looks) looks and \(this.m_frames) frames: entity at \(CAVRPoseText(this.EntityPose()))");
      this.SaySeen("at the placing, the mesh still off");
      if !there {
        CAVRLog(s"ANY-02 use \(this.m_use): the game has not brought the mesh's place up to date while the mesh is off: it is turned on now and measured while it is shown");
      };
      this.Shown();
      return;
    };
    if this.m_phaseLooks >= 6 {
      this.SaySeen("when tier 2 was given up");
      this.PutBack(s"tier 3, the tablet as without this patch: in tier 2 the mesh is not at its place after \(this.m_phaseLooks) looks and \(this.m_frames) frames", true);
    };
  }

  private func HoldingTwo() -> Void {
    let away: Float = CAVRFar(this.m_device.GetWorldPosition(), this.m_head);
    if away > 3.0 {
      this.PutBack(s"the scene has taken the tablet away: the entity is \(CAVRNum(away)) m from where the head was", false);
      return;
    };
    if !this.Held() {
      this.SaySeen("at the third bad look of tier 2");
      this.PutBack("tier 3, the tablet as without this patch: tier 2 cannot hold the screen still: it is not measured within 3 cm of its place in three looks running", true);
    };
  }


  private func PutBack(why: String, fall: Bool) -> Void {
    let use: Int32 = this.m_use;
    let head: String = s"ANY-02 use \(use) PUT BACK (\(why)); tier \(this.m_tier), \(this.m_looks) looks, \(this.m_frames) frames of tier 2, largest offset measured while shown \(CAVRNum(this.m_worst)) m";
    this.Keep(false);
    let seven: Bool = this.m_sharp && IsDefined(this.m_screen);
    let screenDiffers: String = "";
    let screenSaid: String = this.ScreenBack(screenDiffers);
    if !IsDefined(this.m_mesh) {
      this.m_phase = 0;
      CAVRLog(head + ". The mesh component is gone with its entity: nothing is left to put back");
      CAVRLog(s"ANY-03 use \(use) put back: \(screenSaid)");
      return;
    };
    if !this.m_meshOff {
      this.MeshOff();
    };
    this.Write(this.m_wasScale, this.m_wasMask);
    if this.m_localSet {
      this.Hang(this.m_wasLocal);
      this.m_localSet = false;
    };
    let scale: Vector3 = this.m_mesh.visualScale;
    let mask: Uint64 = this.m_mesh.chunkMask;
    let local: CAVRPose = CAVRPoseOf(this.m_mesh.GetLocalPosition(), this.m_mesh.GetLocalOrientation());
    let differs: String = "";
    if AbsF(scale.X - this.m_wasScale.X) > 0.0001 || AbsF(scale.Y - this.m_wasScale.Y) > 0.0001 || AbsF(scale.Z - this.m_wasScale.Z) > 0.0001 {
      differs += " the scale;";
    };
    if mask != this.m_wasMask {
      differs += " the mask;";
    };
    if CAVRFar(local.pos, this.m_wasLocal.pos) > 0.0001 || CAVRAlike(local.rot, this.m_wasLocal.rot) < 0.9999 {
      differs += " the mesh's own place;";
    };
    let then: String = "";
    if fall {
      if IsDefined(this.m_device) {
        let fromHand: Float = CAVRFar(this.m_device.GetWorldPosition(), this.m_taken.pos);
        if fromHand > 0.05 {
          this.Stand(this.m_taken);
          then = s"the entity was \(CAVRNum(fromHand)) m from where it was taken and is asked back there, \(CAVRPoseText(this.m_taken)); ";
        };
      };
      this.MeshOn();
      this.m_phase = 0;
      then += s"the mesh is on again: read back on \(CAVRYes(this.m_mesh.IsEnabled()))";
    } else {
      if IsDefined(this.m_device) {
        this.m_endAt = this.m_device.GetWorldPosition();
        this.m_phase = 5;
        this.m_phaseLooks = 0;
        then = s"the mesh stays off until the scene has taken the tablet back (the entity is now at \(CAVRAt(this.m_endAt))), 30 looks at most";
      } else {
        this.MeshOn();
        this.m_phase = 0;
        then = s"the entity is gone; the mesh is on again: read back on \(CAVRYes(this.m_mesh.IsEnabled()))";
      };
    };
    CAVRLog(head);
    CAVRLog(s"ANY-02 use \(use) put back, read again (1): scale \(CAVRScaleText(scale)) (read before: \(CAVRScaleText(this.m_wasScale))), mask \(mask) (read before: \(this.m_wasMask))");
    CAVRLog(s"ANY-02 use \(use) put back, read again (2): the mesh's own place \(CAVRPoseText(local)) (read before: \(CAVRPoseText(this.m_wasLocal)))");
    differs += screenDiffers;
    CAVRLog(s"ANY-03 use \(use) put back, read again (3): \(screenSaid)");
    CAVRLog(s"ANY-03 use \(use) put back, \(seven ? "all seven" : "the mesh's three"): \(StrLen(differs) == 0 ? "AS READ BEFORE" : "NOT READ BACK:" + differs)");
    CAVRLog(s"ANY-02 use \(use) then: \(then)");
  }

  private func Ending() -> Void {
    this.m_phaseLooks += 1;
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) {
      this.Finish("the entity or its mesh component is gone");
      return;
    };
    let moved: Float = CAVRFar(this.m_device.GetWorldPosition(), this.m_endAt);
    if moved > 0.05 {
      this.Finish(s"the scene has taken the tablet back, it is \(CAVRNum(moved)) m from where it was at the put-back, \(this.m_phaseLooks) looks after it");
      return;
    };
    if this.m_phaseLooks >= 30 {
      this.Finish(s"30 looks after the put-back the tablet is still \(CAVRNum(moved)) m from where it was");
    };
  }

  private func Finish(why: String) -> Void {
    this.m_phase = 0;
    if !IsDefined(this.m_mesh) {
      CAVRLog(s"ANY-02 use \(this.m_use) over (\(why)): the mesh component is gone, nothing is left to turn on");
      return;
    };
    this.MeshOn();
    CAVRLog(s"ANY-02 use \(this.m_use) over (\(why)): the mesh is on again: read back on \(CAVRYes(this.m_mesh.IsEnabled())), scale \(CAVRScaleText(this.m_mesh.visualScale)), mask \(this.m_mesh.chunkMask)");
  }
}

@if(ModuleExists("Codeware"))
@wrapMethod(Device)
protected final func EvaluateCameraZoomState(executor: ref<GameObject>, opt instant: Bool) -> Void {
  wrappedMethod(executor, instant);
  if executor != null && this.GetDevicePS().IsAdvancedInteractionModeOn() {
    let port: ref<CAVRPort> = CAVRPort.Get();
    if IsDefined(port) {
      port.Pointer();
    };
  };
  if executor != null && CAVRIsTablet(this) {
    let projection: ref<CAVRProjection> = CAVRProjection.Get();
    if IsDefined(projection) {
      projection.Evaluated(this, this.FindComponentByName(n"computer"), this.FindComponentByName(n"terminalui"), this.GetDevicePS().IsAdvancedInteractionModeOn());
    };
  };
}
