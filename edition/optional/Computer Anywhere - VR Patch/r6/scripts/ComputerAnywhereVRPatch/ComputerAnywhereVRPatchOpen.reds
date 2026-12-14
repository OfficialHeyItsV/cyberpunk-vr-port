module ComputerAnywhereVRPatch.Open

@if(ModuleExists("Codeware"))
import ComputerAnywhereVRPatch.*


@if(ModuleExists("Codeware"))
public func CAVROpenComputer(game: GameInstance) -> Bool {
  let open: ref<CAVROpen> = CAVROpen.Get();
  if !IsDefined(open) {
    CAVRFail("ANY-05 press: not taken: the system CAVROpen is not there (the tablet's scene, as before)");
    return false;
  };
  return open.Press(game);
}

@if(!ModuleExists("Codeware"))
public func CAVROpenComputer(game: GameInstance) -> Bool {
  return false;
}


@if(ModuleExists("Codeware"))
@addMethod(Device)
public func CAVROpenExecute(action: ref<DeviceAction>) -> Bool {
  if !IsDefined(action) {
    return false;
  };
  return this.ExecuteAction(action, GetPlayer(this.GetGame()));
}


@if(ModuleExists("Codeware"))
public class CAVROpenSettings extends ScriptableSystem {
  @runtimeProperty("ModSettings.mod", "Computer Anywhere - VR Patch")
  @runtimeProperty("ModSettings.category", "Opening")
  @runtimeProperty("ModSettings.displayName", "Open without the tablet animation")
  @runtimeProperty("ModSettings.description", "On: the computer opens straight as the screen in front of you, with no animation of V taking out the tablet, and your arms stay free (needs \"Computer screen as a projection\" on). Off: the tablet animation, as before. Read at each press.")
  public let noAnimation: Bool = true;

  private func OnAttach() -> Void {
    CAVRSettingsListen(this, true);
  }

  private func OnDetach() -> Void {
    CAVRSettingsListen(this, false);
  }

  public static func Get() -> ref<CAVROpenSettings> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"ComputerAnywhereVRPatch.Open.CAVROpenSettings") as CAVROpenSettings;
  }
}


@if(ModuleExists("Codeware"))
public class CAVROpenLook extends DelayCallback {
  public let owner: wref<CAVROpen>;
  public let use: Int32;

  public func Call() -> Void {
    if IsDefined(this.owner) {
      this.owner.Look(this.use);
    };
  }
}


@if(ModuleExists("Codeware"))
public class CAVROpen extends ScriptableSystem {
  private let m_use: Int32;
  private let m_state: Int32;
  private let m_device: wref<Device>;
  private let m_mesh: wref<MeshComponent>;
  private let m_restAt: CAVRPose;
  private let m_wasScale: Vector3;
  private let m_wasMask: Uint64;
  private let m_wasLocal: CAVRPose;
  private let m_wasOn: Bool;
  private let m_head: Vector4;
  private let m_headSet: Bool;
  private let m_looks: Int32;
  private let m_stateLooks: Int32;
  private let m_clearLooks: Int32;
  private let m_offAsked: Int32;
  private let m_moved: Bool;
  private let m_why: String;
  private let m_ending: Bool;

  public static func Get() -> ref<CAVROpen> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"ComputerAnywhereVRPatch.Open.CAVROpen") as CAVROpen;
  }

  private func OnAttach() -> Void {
    CAVRLog("ANY-05 ready: the computer of Computer Anywhere opened without its scene, from the hub menu and the port's wheel (said once a session)");
  }

  private func OnDetach() -> Void {
    this.m_ending = true;
    if this.m_state != 0 {
      this.PutBack("the game session ends", true);
    };
  }


  public func Press(game: GameInstance) -> Bool {
    let use: Int32 = this.m_use + 1;
    if this.m_state != 0 {
      CAVRLog(s"ANY-05 press while use \(this.m_use) is open or opening (step \(this.m_state)): nothing is done, and nothing is set (a second press)");
      return true;
    };
    let on: Bool = true;
    let settings: ref<CAVROpenSettings> = CAVROpenSettings.Get();
    if IsDefined(settings) {
      on = settings.noAnimation;
    };
    if !on {
      CAVRLog(s"ANY-05 press: not taken: the switch \"Open without the tablet animation\" is off (Mod Settings there: \(CAVRYes(CAVRModSettingsThere()))): the tablet's scene, as before");
      return false;
    };
    if !CAVRModThere() {
      CAVRLog("ANY-05 press: not taken: Computer Anywhere's record Props.distance_tester is not there");
      return false;
    };
    let projection: Bool = true;
    let shown: ref<CAVRSettings> = CAVRSettings.Get();
    if IsDefined(shown) {
      projection = shown.projection;
    };
    if !projection {
      CAVRLog("ANY-05 press: not taken: \"Computer screen as a projection\" is off, and this path shows the screen only as the projection: the tablet's scene, as before");
      return false;
    };
    let hud: Vector2 = CAVRHudWindow();
    if !CAVROneEye(hud) {
      CAVRLog(s"ANY-05 press: not taken: the HUD's window (\(hud.X) x \(hud.Y)) is not one eye's picture (a monitor): the tablet's scene, as before");
      return false;
    };
    let id: EntityID = EntityID.FromHash(14296449683466090304ul);
    let device: ref<Device> = GameInstance.FindEntityByID(game, id) as Device;
    if !IsDefined(device) || !device.IsAttached() || !CAVRIsTablet(device) {
      CAVRFail(s"ANY-05 press: not taken: the tablet (EntityID \(EntityID.GetHash(id))) is not found in the world as a device made from tablet_computer.ent (found: \(CAVRYes(IsDefined(device))))");
      return false;
    };
    let ps: ref<ScriptableDeviceComponentPS> = device.GetDevicePS();
    if !IsDefined(ps) {
      CAVRLog("ANY-05 press: not taken: the tablet has no device state");
      return false;
    };
    if ps.IsAdvancedInteractionModeOn() {
      CAVRLog("ANY-05 press: the tablet's screen mode is on already (the scene's use, or another): nothing is done, and nothing is set");
      return true;
    };
    let mesh: ref<MeshComponent> = device.FindComponentByName(n"computer") as MeshComponent;
    if !IsDefined(mesh) {
      CAVRLog("ANY-05 press: not taken: the tablet has no mesh component named computer");
      return false;
    };
    let scale: Vector3 = mesh.visualScale;
    let mask: Uint64 = mesh.chunkMask;
    let enabled: Bool = mesh.IsEnabled();
    let local: CAVRPose = CAVRPoseOf(mesh.GetLocalPosition(), mesh.GetLocalOrientation());
    let rest: CAVRPose = CAVRPoseOf(device.GetWorldPosition(), device.GetWorldOrientation());
    if AbsF(scale.X - 1.0) > 0.001 || AbsF(scale.Y - 1.0) > 0.001 || AbsF(scale.Z - 1.0) > 0.001 || mask != CAVRFileMask() || !enabled {
      CAVRLog(s"ANY-05 press: not taken: the mesh is not as the entity file has it (scale \(CAVRScaleText(scale)), mask \(mask), on \(CAVRYes(enabled))): the projection would leave it as it is; the tablet's scene, as before");
      return false;
    };
    let why: String = this.EndRule(game, false);
    if StrLen(why) > 0 {
      CAVRLog(s"ANY-05 press: not taken: \(why): the tablet's scene decides, as before");
      return false;
    };
    let player: ref<PlayerPuppet> = GetPlayer(game);
    let far: Float = -1.0;
    if IsDefined(player) {
      far = CAVRFar(player.GetWorldPosition(), rest.pos);
    };
    this.m_use = use;
    this.m_state = 1;
    this.m_device = device;
    this.m_mesh = mesh;
    this.m_restAt = rest;
    this.m_wasScale = scale;
    this.m_wasMask = mask;
    this.m_wasLocal = local;
    this.m_wasOn = enabled;
    this.m_headSet = false;
    this.m_looks = 0;
    this.m_stateLooks = 0;
    this.m_clearLooks = 0;
    this.m_offAsked = 0;
    this.m_moved = false;
    this.m_why = "";
    CAVRLog(s"ANY-05 use \(use) TAKEN (no fact is set; Mod Settings there: \(CAVRYes(CAVRModSettingsThere()))). Read before: the entity in the world \(CAVRPoseText(rest)), V \(CAVRNum(far)) m from it");
    let meshAt: Vector4 = CAVRMeshPose(mesh).pos;
    CAVRLog(s"ANY-05 use \(use) read before: the mesh: scale \(CAVRScaleText(scale)), mask \(mask), on \(CAVRYes(enabled)), its own place \(CAVRPoseText(local)); in the world by its matrix \(CAVRAt(meshAt)), \(CAVRNum(CAVRFar(meshAt, rest.pos))) m from the entity");
    CAVRLog(s"ANY-05 use \(use) the device before: powered \(CAVRYes(ps.IsPowered())), on \(CAVRYes(ps.IsON())), enabled \(CAVRYes(ps.IsEnabled())), screen mode off");
    let power: Bool = device.CAVROpenExecute(ps.GetQuestActionByName(n"ForcePower"));
    let turnOn: Bool = device.CAVROpenExecute(ps.GetQuestActionByName(n"ForceON"));
    let enable: Bool = device.CAVROpenExecute(ps.GetQuestActionByName(n"ForceEnabled"));
    CAVRLog(s"ANY-05 use \(use) asked of the device, as the scene asks at its start: ForcePower (run: \(CAVRYes(power))), ForceON (\(CAVRYes(turnOn))), ForceEnabled (\(CAVRYes(enable))); the screen mode is asked when no menu has been open for 0.3 s");
    this.Queue();
    return true;
  }


  private func Queue() -> Void {
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if !IsDefined(delay) {
      this.PutBack("no delay system: no look can be asked for", true);
      return;
    };
    let look: ref<CAVROpenLook> = new CAVROpenLook();
    look.owner = this;
    look.use = this.m_use;
    delay.DelayCallback(look, 0.1, false);
  }

  public func Look(use: Int32) -> Void {
    if use != this.m_use || this.m_state == 0 || this.m_ending {
      return;
    };
    this.m_looks += 1;
    this.m_stateLooks += 1;
    let game: GameInstance = GetGameInstance();
    if this.m_state == 1 {
      this.Waiting(game);
    } else {
      if this.m_state == 2 {
        this.Asked();
      } else {
        if this.m_state == 3 {
          this.Watching(game);
        } else {
          if this.m_state == 4 {
            this.Returning();
          } else {
            this.Ending();
          };
        };
      };
    };
    if this.m_state != 0 {
      this.Queue();
    };
  }

  private func InMenu(game: GameInstance) -> Bool {
    let ui: ref<IBlackboard> = GameInstance.GetBlackboardSystem(game).Get(GetAllBlackboardDefs().UI_System);
    return IsDefined(ui) && ui.GetBool(GetAllBlackboardDefs().UI_System.IsInMenu);
  }

  private func Head(game: GameInstance) -> Vector4 {
    let camera: Transform;
    let cameras: ref<CameraSystem> = GameInstance.GetCameraSystem(game);
    if IsDefined(cameras) && cameras.GetActiveCameraWorldTransform(camera) {
      return CAVRVec(camera.position.X, camera.position.Y, camera.position.Z);
    };
    return this.m_head;
  }

  private func EntityPose() -> CAVRPose {
    return CAVRPoseOf(this.m_device.GetWorldPosition(), this.m_device.GetWorldOrientation());
  }

  private func EndRule(game: GameInstance, head: Bool) -> String {
    let player: ref<PlayerPuppet> = GetPlayer(game);
    if !IsDefined(player) {
      return "V is not found";
    };
    let psm: ref<IBlackboard> = player.GetPlayerStateMachineBlackboard();
    if IsDefined(psm) {
      if psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Combat) == 1 {
        return "V is in combat";
      };
      let tier: Int32 = psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.SceneTier);
      if tier >= 3 {
        return s"V's scene tier is \(tier) (3 or more: a scene holds V)";
      };
      let vehicle: Int32 = psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Vehicle);
      if vehicle != 0 {
        return s"V is in a vehicle (state \(vehicle))";
      };
      let swimming: Int32 = psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Swimming);
      if swimming != 0 {
        return s"V swims (state \(swimming))";
      };
    };
    let facts: ref<QuestsSystem> = GameInstance.GetQuestsSystem(game);
    if facts.GetFactStr("in_elevator") > 0 && facts.GetFactStr("in_moving_elevator") > 0 {
      return "V is in a moving elevator (the mod's facts in_elevator and in_moving_elevator)";
    };
    if head && this.m_headSet {
      let now: Vector4 = this.Head(game);
      let dx: Float = now.X - this.m_head.X;
      let dy: Float = now.Y - this.m_head.Y;
      let level: Float = SqrtF(dx * dx + dy * dy);
      if level > 1.5 {
        return s"the head is \(CAVRNum(level)) m (level) from where it was when the screen came on (more than 1.5 m)";
      };
    };
    return "";
  }

  private func Waiting(game: GameInstance) -> Void {
    if !IsDefined(this.m_device) || !this.m_device.IsAttached() {
      this.PutBack("the entity is gone before the screen mode was asked for", false);
      return;
    };
    if this.InMenu(game) {
      this.m_clearLooks = 0;
      if this.m_stateLooks >= 600 {
        this.PutBack("a menu is still open 600 looks after the press", false);
      };
      return;
    };
    this.m_clearLooks += 1;
    if this.m_clearLooks < 3 {
      return;
    };
    let why: String = this.EndRule(game, false);
    if StrLen(why) > 0 {
      this.PutBack(s"before the screen mode was asked for: \(why)", false);
      return;
    };
    let ps: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
    if !IsDefined(ps) || ps.IsAdvancedInteractionModeOn() {
      this.PutBack("the device's state is gone, or its screen mode came on before it was asked for", false);
      return;
    };
    let made: Bool = this.m_device.CAVROpenExecute(ps.GetQuestActionByName(n"QuestForceEnableCameraZoom"));
    CAVRLog(s"ANY-05 use \(this.m_use): no menu open for 0.3 s (look \(this.m_looks)): the screen mode asked of the device, QuestForceEnableCameraZoom (the scene's node 714's action), through its own ExecuteAction with V as executor (run: \(CAVRYes(made)))");
    this.m_state = 2;
    this.m_stateLooks = 0;
  }

  private func Asked() -> Void {
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) || !this.m_device.IsAttached() {
      this.PutBack("the entity or its mesh component is gone", false);
      return;
    };
    let ps: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
    if IsDefined(ps) && ps.IsAdvancedInteractionModeOn() {
      let game: GameInstance = GetGameInstance();
      this.m_head = this.Head(game);
      this.m_headSet = true;
      this.m_state = 3;
      this.m_stateLooks = 0;
      CAVRLog(s"ANY-05 use \(this.m_use) OPEN: the screen mode is on (\(this.m_looks) looks after the press); the head at \(CAVRAt(this.m_head)); V's scene tier \(this.Tier(game)); the projection (ANY-02) shows it");
      return;
    };
    if this.m_stateLooks >= 20 {
      this.PutBack("the device did not turn its screen mode on in 2 s", false);
    };
  }

  private func Tier(game: GameInstance) -> Int32 {
    let player: ref<PlayerPuppet> = GetPlayer(game);
    if !IsDefined(player) {
      return -1;
    };
    let psm: ref<IBlackboard> = player.GetPlayerStateMachineBlackboard();
    if !IsDefined(psm) {
      return -1;
    };
    return psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.SceneTier);
  }

  private func Watching(game: GameInstance) -> Void {
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) || !this.m_device.IsAttached() {
      this.PutBack("the entity or its mesh component is gone", false);
      return;
    };
    let ps: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
    if !IsDefined(ps) || !ps.IsAdvancedInteractionModeOn() {
      this.PutBack("the screen mode is off (B, the game's own way out, or the device's)", false);
      return;
    };
    let why: String = this.EndRule(game, true);
    if StrLen(why) > 0 {
      this.PutBack(why, false);
      return;
    };
    let at: Vector4 = this.m_device.GetWorldPosition();
    let head: Vector4 = this.Head(game);
    if !this.m_moved && CAVRFar(at, this.m_restAt.pos) > 0.05 {
      this.m_moved = true;
      CAVRLog(s"ANY-05 use \(this.m_use): the projection has taken the entity out of where it rests: it is at \(CAVRAt(at)), \(CAVRNum(CAVRFar(at, head))) m from the head (look \(this.m_looks))");
    };
    if this.m_stateLooks >= 10 && CAVRFar(at, head) > 3.0 {
      this.PutBack(s"the projection does not hold the screen in front of the head: the entity is \(CAVRNum(CAVRFar(at, head))) m from it (ANY-02's lines say why)", false);
    };
  }


  private func PutBack(why: String, now: Bool) -> Void {
    if this.m_state == 0 {
      return;
    };
    let use: Int32 = this.m_use;
    let was: Int32 = this.m_state;
    this.m_why = why;
    if this.m_ending {
      this.m_state = 0;
      CAVRLog(s"ANY-05 use \(use) PUT BACK (\(why)) at step \(was), \(this.m_looks) looks after the press: nothing is asked of the device and nothing is written while the session ends");
      return;
    };
    let asked: String = "the screen mode is off: nothing to ask";
    if this.m_state <= 3 && IsDefined(this.m_device) {
      let ps: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
      if IsDefined(ps) && ps.IsAdvancedInteractionModeOn() {
        this.m_offAsked += 1;
        let made: Bool = this.m_device.CAVROpenExecute(ps.GetQuestActionByName(n"QuestForceDisableCameraZoom"));
        asked = s"the screen mode asked off, QuestForceDisableCameraZoom, the same way (run: \(CAVRYes(made)))";
      };
    };
    CAVRLog(s"ANY-05 use \(use) PUT BACK (\(why)) at step \(was), \(this.m_looks) looks after the press: \(asked)");
    if now {
      this.m_state = 0;
      if !IsDefined(this.m_device) || !this.m_device.IsAttached() {
        CAVRLog(s"ANY-05 use \(use) then: the entity is gone: nothing is stood back (the projection puts its own values back in its own OnDetach)");
        return;
      };
      CAVRLog(s"ANY-05 use \(use) then: \(this.StandBack()) (at once; the projection puts its own values back in its own OnDetach)");
      return;
    };
    if this.m_state <= 3 {
      this.m_state = 4;
      this.m_stateLooks = 0;
    };
  }

  private func StandBack() -> String {
    let at: CAVRPose = this.EntityPose();
    let off: Float = CAVRFar(at.pos, this.m_restAt.pos);
    let turned: Float = CAVRAlike(at.rot, this.m_restAt.rot);
    if off <= 0.001 && turned >= 0.99999 {
      return s"the entity is where it was read before (\(CAVRNum(off)) m): not stood";
    };
    let to: WorldTransform;
    WorldTransform.SetPosition(to, CAVRPoint(this.m_restAt.pos));
    WorldTransform.SetOrientation(to, this.m_restAt.rot);
    this.m_device.SetWorldTransform(to);
    return s"the entity stood back where it was read before, \(CAVRPoseText(this.m_restAt)), from \(CAVRPoseText(at)), \(CAVRNum(off)) m (the scene's put-away is not on this path)";
  }

  private func Returning() -> Void {
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) {
      this.m_state = 0;
      CAVRLog(s"ANY-05 use \(this.m_use) over (\(this.m_why)): the entity or its mesh component is gone: nothing is left to put back");
      return;
    };
    let ps: ref<ScriptableDeviceComponentPS> = this.m_device.GetDevicePS();
    let on: Bool = IsDefined(ps) && ps.IsAdvancedInteractionModeOn();
    if on && this.m_stateLooks % 5 == 1 {
      this.m_offAsked += 1;
      let made: Bool = this.m_device.CAVROpenExecute(ps.GetQuestActionByName(n"QuestForceDisableCameraZoom"));
      CAVRLog(s"ANY-05 use \(this.m_use): the screen mode is still on: asked off again (\(this.m_offAsked)), run: \(CAVRYes(made))");
    };
    let scale: Vector3 = this.m_mesh.visualScale;
    let back: Bool = !on && AbsF(scale.X - this.m_wasScale.X) <= 0.0001 && AbsF(scale.Y - this.m_wasScale.Y) <= 0.0001 && AbsF(scale.Z - this.m_wasScale.Z) <= 0.0001 && this.m_mesh.chunkMask == this.m_wasMask;
    if !back && this.m_stateLooks < 20 {
      return;
    };
    if !back {
      CAVRLog(s"ANY-05 use \(this.m_use): 2 s after the put-back the screen mode is on: \(CAVRYes(on)), the mesh's scale \(CAVRScaleText(scale)) and mask \(this.m_mesh.chunkMask): the entity is stood back all the same");
    };
    if !this.m_device.IsAttached() {
      this.m_state = 0;
      CAVRLog(s"ANY-05 use \(this.m_use) over (\(this.m_why)): the entity is no longer in the world: nothing is stood back");
      return;
    };
    CAVRLog(s"ANY-05 use \(this.m_use) then: \(this.StandBack())");
    this.m_state = 5;
    this.m_stateLooks = 0;
  }

  private func Ending() -> Void {
    if !IsDefined(this.m_device) || !IsDefined(this.m_mesh) {
      this.m_state = 0;
      CAVRLog(s"ANY-05 use \(this.m_use) over (\(this.m_why)): the entity or its mesh component is gone: nothing is left to read again");
      return;
    };
    let wrote: String = "";
    if NotEquals(this.m_mesh.IsEnabled(), this.m_wasOn) {
      if this.m_stateLooks < 40 {
        return;
      };
      this.m_mesh.Toggle(this.m_wasOn);
      wrote = " (set here: 4 s after the entity was stood back the projection had not)";
    };
    this.m_state = 0;
    let use: Int32 = this.m_use;
    let at: CAVRPose = this.EntityPose();
    let scale: Vector3 = this.m_mesh.visualScale;
    let mask: Uint64 = this.m_mesh.chunkMask;
    let on: Bool = this.m_mesh.IsEnabled();
    let local: CAVRPose = CAVRPoseOf(this.m_mesh.GetLocalPosition(), this.m_mesh.GetLocalOrientation());
    let differs: String = "";
    if CAVRFar(at.pos, this.m_restAt.pos) > 0.001 || CAVRAlike(at.rot, this.m_restAt.rot) < 0.99999 {
      differs += " the entity's place;";
    };
    if AbsF(scale.X - this.m_wasScale.X) > 0.0001 || AbsF(scale.Y - this.m_wasScale.Y) > 0.0001 || AbsF(scale.Z - this.m_wasScale.Z) > 0.0001 {
      differs += " the scale;";
    };
    if mask != this.m_wasMask {
      differs += " the mask;";
    };
    if CAVRFar(local.pos, this.m_wasLocal.pos) > 0.0001 || CAVRAlike(local.rot, this.m_wasLocal.rot) < 0.9999 {
      differs += " the mesh's own place;";
    };
    if NotEquals(on, this.m_wasOn) {
      differs += " on/off;";
    };
    let seen: CAVRPose = CAVRMeshPose(this.m_mesh);
    CAVRLog(s"ANY-05 use \(use) put back, read again (1): the entity \(CAVRPoseText(at)) (read before: \(CAVRPoseText(this.m_restAt))); the mesh in the world by its matrix \(CAVRAt(seen.pos)), \(CAVRNum(CAVRFar(seen.pos, at.pos))) m from the entity");
    CAVRLog(s"ANY-05 use \(use) put back, read again (2): scale \(CAVRScaleText(scale)) (read before: \(CAVRScaleText(this.m_wasScale))), mask \(mask) (\(this.m_wasMask)), on \(CAVRYes(on)) (\(CAVRYes(this.m_wasOn)))\(wrote)");
    CAVRLog(s"ANY-05 use \(use) put back, read again (3): the mesh's own place \(CAVRPoseText(local)) (read before: \(CAVRPoseText(this.m_wasLocal)))");
    CAVRLog(s"ANY-05 use \(use) over (\(this.m_why)), \(this.m_looks) looks: all five \(StrLen(differs) == 0 ? "AS READ BEFORE" : "NOT READ BACK:" + differs)");
  }
}

@if(ModuleExists("Codeware"))
public func CAVROpenDebugOn() -> Bool {
  return CAVRDebugOn();
}
