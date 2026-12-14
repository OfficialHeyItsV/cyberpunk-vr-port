

@addField(Device) public let vrLinkOwned: Bool;
@addField(Device) public let vrLinkPortPos: Vector4;
@addField(Device) public let vrLinkPortRot: Quaternion;

@addMethod(Device)
public func VRLinkAction(player: ref<GameObject>) -> ref<ScriptableDeviceAction> {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) || !IsDefined(player) {
        return null;
    }
    let ctx: GetActionsContext = ps.GenerateContext(gamedeviceRequestType.Direct, Device.GetInteractionClearance(),
                                                    player, this.GetEntityID());
    let toggle: ref<TogglePersonalLink> = ps.GetActionByName(n"TogglePersonalLink", ctx) as TogglePersonalLink;
    if IsDefined(toggle) {
        return toggle;
    }
    return ps.GetActionByName(n"ActionHacking", ctx) as ActionHacking;
}

@addMethod(ScriptableDeviceComponentPS)
public func VRLinkOpensMinigame() -> Bool {
    return this.HasNetworkBackdoor() && !this.WasHackingMinigameSucceeded() && !this.m_shouldSkipNetrunnerMinigame;
}

@addMethod(ScriptableDeviceComponentPS)
public func VRLinkQuestLink() -> Bool {
    return this.m_personalLinkForced || this.m_disablePersonalLinkAutoDisconnect;
}

@addMethod(Device)
public func VRLinkQuest() -> Bool {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    return IsDefined(ps) && ps.VRLinkQuestLink();
}

@addMethod(Device)
public func VRLinkCanJackIn() -> Bool {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) || !ps.HasPersonalLinkSlot() || !ps.IsPowered() || ps.IsDisabled() {
        return false;
    }
    if NotEquals(ps.GetPersonalLinkStatus(), EPersonalLinkConnectionStatus.NOT_CONNECTED) {
        return false;
    }
    if !ps.VRLinkOpensMinigame() {
        return false;
    }
    let player: ref<PlayerPuppet> = GetPlayer(this.GetGame());
    let action: ref<ScriptableDeviceAction> = this.VRLinkAction(player);
    if !IsDefined(action) || action.IsInactive() {
        return false;
    }
    let hack: ref<ActionHacking> = action as ActionHacking;
    return !IsDefined(hack) || hack.WasPassed();
}

@addMethod(Device)
public func VRLinkPort() -> Bool {
    if !IsDefined(this.m_IKslotComponent) {
        return false;
    }
    let tag: CName = this.GetSlotTag();
    if !IsNameValid(tag) {
        return false;
    }
    let t: WorldTransform;
    if !this.m_IKslotComponent.GetSlotTransform(tag, t) {
        return false;
    }
    this.vrLinkPortPos = WorldPosition.ToVector4(WorldTransform.GetWorldPosition(t));
    this.vrLinkPortRot = WorldTransform.GetOrientation(t);
    return true;
}

@addMethod(Device)
public func VRLinkPortP() -> Vector4 {
    return this.vrLinkPortPos;
}

@addMethod(Device)
public func VRLinkPortQ() -> Quaternion {
    return this.vrLinkPortRot;
}

@addMethod(Device)
public func VRLinkPortTag() -> CName {
    if !IsDefined(this.m_IKslotComponent) {
        return n"";
    }
    return this.GetSlotTag();
}

@addMethod(Device)
public func VRLinkJackIn(player: ref<GameObject>) -> Float {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) || NotEquals(ps.GetPersonalLinkStatus(), EPersonalLinkConnectionStatus.NOT_CONNECTED) {
        return 0.0;
    }
    let action: ref<ScriptableDeviceAction> = this.VRLinkAction(player);
    if !IsDefined(action) || action.IsInactive() {
        return 0.0;
    }
    let hack: ref<ActionHacking> = action as ActionHacking;
    if IsDefined(hack) && !hack.WasPassed() {
        return 0.0;
    }
    let probe: ref<TogglePersonalLink> = new TogglePersonalLink();
    let duration: Float = probe.GetDurationValue();
    let toggle: ref<TogglePersonalLink> = action as TogglePersonalLink;
    if IsDefined(toggle) {
        duration = toggle.GetDurationValue();
    }
    this.vrLinkOwned = true;
    action.SetInteractionLayer(n"direct");
    if !this.ExecuteAction(action, player) {
        this.vrLinkOwned = false;
        return 0.0;
    }
    return MaxF(duration, 0.1);
}

@addMethod(Device)
public func VRLinkStatus() -> Int32 {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) {
        return -1;
    }
    let s: EPersonalLinkConnectionStatus = ps.GetPersonalLinkStatus();
    if Equals(s, EPersonalLinkConnectionStatus.NOT_CONNECTED) {
        return 0;
    }
    if Equals(s, EPersonalLinkConnectionStatus.CONNECTING) {
        return 1;
    }
    if Equals(s, EPersonalLinkConnectionStatus.CONNECTED) {
        return 2;
    }
    return 3;
}

@addMethod(Device)
public func VRLinkOwned() -> Bool {
    return this.vrLinkOwned;
}

@addMethod(Device)
public func VRLinkAbort() -> Bool {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) {
        return false;
    }
    if ps.VRLinkQuestLink() {
        return false;
    }
    let s: EPersonalLinkConnectionStatus = ps.GetPersonalLinkStatus();
    if Equals(s, EPersonalLinkConnectionStatus.CONNECTING) || Equals(s, EPersonalLinkConnectionStatus.CONNECTED) {
        ps.DisconnectPersonalLink(GetPlayer(this.GetGame()), n"direct");
        return true;
    }
    return false;
}

@addMethod(Device)
public func VRLinkRelease() -> Void {
    this.vrLinkOwned = false;
}

@wrapMethod(Device)
protected func TogglePersonalLink(toggle: Bool, puppet: ref<GameObject>) -> Void {
    if this.vrLinkOwned && IsDefined(puppet) && puppet.IsPlayer() {
        if toggle {
            SaveLocksManager.RequestSaveLockAdd(this.GetGame(), n"PersonalLink");
            this.m_personalLinkFailsafeID = GetInvalidDelayID();
        } else {
            SaveLocksManager.RequestSaveLockRemove(this.GetGame(), n"PersonalLink");
        }
        return;
    }
    wrappedMethod(toggle, puppet);
}


@addField(PlayerPuppet) public let vrLinkBeats: Int32;
@addField(PlayerPuppet) public let vrLinkBeatAt: Float;
@addField(PlayerPuppet) public let vrLinkAble: Bool;
@addField(PlayerPuppet) public let vrLinkArmDev: wref<Device>;
@addField(PlayerPuppet) public let vrLinkArmID: EntityID;
@addField(PlayerPuppet) public let vrLinkArmAt: Float;
@addField(PlayerPuppet) public let vrLinkArmN: Int32;
@addField(PlayerPuppet) public let vrLinkArmNew: Bool;
@addField(PlayerPuppet) public let vrLinkPassID: EntityID;
@addField(PlayerPuppet) public let vrLinkPassUntil: Float;

public static func VRLinkBeatFor() -> Float {
    return 2.0;
}

public static func VRLinkArmWindow() -> Float {
    return 10.0;
}

public static func VRLinkNow(game: GameInstance) -> Float {
    return EngineTime.ToFloat(GameInstance.GetSimTime(game));
}

@addMethod(PlayerPuppet)
public func VRLinkBeat(able: Bool) -> Int32 {
    this.vrLinkAble = able;
    this.vrLinkBeatAt = VRLinkNow(this.GetGame());
    if this.vrLinkBeats >= 2000000000 {
        this.vrLinkBeats = 0;
    }
    this.vrLinkBeats += 1;
    if this.vrLinkArmNew {
        return 0 - this.vrLinkBeats;
    }
    return this.vrLinkBeats;
}

@addMethod(PlayerPuppet)
public func VRLinkArmed() -> ref<Device> {
    this.vrLinkArmNew = false;
    let dev: ref<Device> = this.vrLinkArmDev;
    return dev;
}

@addMethod(PlayerPuppet)
public func VRLinkArm(dev: ref<Device>) -> Bool {
    let now: Float = VRLinkNow(this.GetGame());
    let id: EntityID = dev.GetEntityID();
    if this.vrLinkPassUntil > 0.0 && now <= this.vrLinkPassUntil && this.vrLinkPassID == id {
        this.vrLinkPassUntil = 0.0;
        return false;
    }
    if !this.vrLinkAble || now < this.vrLinkBeatAt || now - this.vrLinkBeatAt > VRLinkBeatFor() {
        return false;
    }
    if this.vrLinkArmN > 0 && this.vrLinkArmID == id && now >= this.vrLinkArmAt
        && now - this.vrLinkArmAt <= VRLinkArmWindow() {
        this.vrLinkArmN += 1;
    } else {
        this.vrLinkArmN = 1;
        this.vrLinkArmAt = now;
    }
    this.vrLinkArmID = id;
    if this.vrLinkArmN >= 3 {
        this.vrLinkArmN = 0;
        return false;
    }
    this.vrLinkArmDev = dev;
    this.vrLinkArmNew = true;
    return true;
}

@addMethod(ScriptableDeviceComponentPS)
public func VRLinkArms(evt: ref<TogglePersonalLink>) -> Bool {
    if !IsDefined(evt) || evt.IsCompleted() || evt.m_shouldSkipMiniGame {
        return false;
    }
    if NotEquals(this.GetPersonalLinkStatus(), EPersonalLinkConnectionStatus.NOT_CONNECTED) {
        return false;
    }
    if this.VRLinkQuestLink() || !this.VRLinkOpensMinigame() {
        return false;
    }
    let player: ref<PlayerPuppet> = evt.GetExecutor() as PlayerPuppet;
    if !IsDefined(player) {
        return false;
    }
    let dev: ref<Device> = this.GetOwnerEntityWeak() as Device;
    if !IsDefined(dev) || dev.vrLinkOwned {
        return false;
    }
    return player.VRLinkArm(dev);
}

@wrapMethod(ScriptableDeviceComponentPS)
public final func OnTogglePersonalLink(evt: ref<TogglePersonalLink>) -> EntityNotificationType {
    if this.VRLinkArms(evt) {
        return EntityNotificationType.DoNotNotifyEntity;
    }
    return wrappedMethod(evt);
}

@addMethod(Device)
public func VRLinkVanilla(player: ref<GameObject>) -> Bool {
    let p: ref<PlayerPuppet> = player as PlayerPuppet;
    if !IsDefined(p) || !this.VRLinkCanJackIn() {
        return false;
    }
    let action: ref<ScriptableDeviceAction> = this.VRLinkAction(player);
    if !IsDefined(action) {
        return false;
    }
    p.vrLinkPassID = this.GetEntityID();
    p.vrLinkPassUntil = VRLinkNow(this.GetGame()) + 2.0;
    this.vrLinkOwned = false;
    action.SetInteractionLayer(n"direct");
    return this.ExecuteAction(action, player);
}


public class VRLinkSettings extends ScriptableSystem {
    @runtimeProperty("ModSettings.mod", "Cyberpunk VR Port")
    @runtimeProperty("ModSettings.category", "Personal link")
    @runtimeProperty("ModSettings.displayName", "Jack In prompt (X) at terminals")
    @runtimeProperty("ModSettings.description", "On: the game's own Jack In prompt is shown, as always. Off: it is hidden at terminals the wrist link can jack into by hand, and comes back by itself where the link cannot be used.")
    public let jackInPrompt: Bool = true;

    private func OnAttach() -> Void {
        VRLinkSettingsListen(this, true);
    }

    private func OnDetach() -> Void {
        VRLinkSettingsListen(this, false);
    }
}

@if(ModuleExists("ModSettingsModule"))
public func VRLinkSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
    if on {
        ModSettings.RegisterListenerToClass(settings);
    } else {
        ModSettings.UnregisterListenerToClass(settings);
    }
}

@if(!ModuleExists("ModSettingsModule"))
public func VRLinkSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {}

public static func VRLinkPromptOn(game: GameInstance) -> Bool {
    let settings: ref<VRLinkSettings> = GameInstance.GetScriptableSystemsContainer(game).Get(n"VRLinkSettings") as VRLinkSettings;
    return !IsDefined(settings) || settings.jackInPrompt;
}

@addMethod(PlayerPuppet)
public func VRLinkPromptShown() -> Bool {
    return VRLinkPromptOn(this.GetGame());
}

@addField(Device) public let vrLinkSeenAt: Float;
@addField(Device) public let vrLinkSeenEver: Bool;
@addField(Device) public let vrLinkPromptBack: Bool;

@addMethod(Device)
public func VRLinkRefresh() -> Void {
    let ps: ref<ScriptableDeviceComponentPS> = this.GetDevicePS();
    if !IsDefined(ps) || !ps.HasActiveContext(gamedeviceRequestType.Direct) {
        return;
    }
    let player: ref<PlayerPuppet> = GetPlayer(this.GetGame());
    if !IsDefined(player) {
        return;
    }
    let ctx: GetActionsContext = ps.GenerateContext(gamedeviceRequestType.Direct, Device.GetInteractionClearance(),
                                                    player, this.GetEntityID());
    this.DetermineInteractionStateByTask(ctx);
}

@addMethod(Device)
public func VRLinkSeen() -> Void {
    let now: Float = VRLinkNow(this.GetGame());
    let stale: Bool = !this.vrLinkSeenEver || now < this.vrLinkSeenAt || now - this.vrLinkSeenAt > VRLinkBeatFor();
    this.vrLinkSeenEver = true;
    this.vrLinkSeenAt = now;
    if stale {
        this.VRLinkRefresh();
    }
}

@addMethod(Device)
public func VRLinkPromptBack(back: Bool) -> Void {
    if NotEquals(this.vrLinkPromptBack, back) {
        this.vrLinkPromptBack = back;
        this.VRLinkRefresh();
    }
}

@addMethod(ScriptableDeviceComponentPS)
public func VRLinkHidesPrompt() -> Bool {
    let game: GameInstance = this.GetGameInstance();
    if VRLinkPromptOn(game) {
        return false;
    }
    if !this.HasPersonalLinkSlot() || !this.IsPowered() || this.IsDisabled() {
        return false;
    }
    if NotEquals(this.GetPersonalLinkStatus(), EPersonalLinkConnectionStatus.NOT_CONNECTED) {
        return false;
    }
    if this.VRLinkQuestLink() || !this.VRLinkOpensMinigame() {
        return false;
    }
    let player: ref<PlayerPuppet> = GetPlayer(game);
    if !IsDefined(player) {
        return false;
    }
    let now: Float = VRLinkNow(game);
    if !player.vrLinkAble || now < player.vrLinkBeatAt || now - player.vrLinkBeatAt > VRLinkBeatFor() {
        return false;
    }
    let dev: ref<Device> = this.GetOwnerEntityWeak() as Device;
    if !IsDefined(dev) || dev.vrLinkPromptBack || !dev.vrLinkSeenEver {
        return false;
    }
    return now >= dev.vrLinkSeenAt && now - dev.vrLinkSeenAt <= VRLinkBeatFor();
}

public static func VRLinkIsJackIn(choice: InteractionChoice) -> Bool {
    if ArraySize(choice.data) == 0 {
        return false;
    }
    let action: ref<ScriptableDeviceAction> = FromVariant<ref<DeviceAction>>(choice.data[0]) as ScriptableDeviceAction;
    if !IsDefined(action) || action.IsInactive() {
        return false;
    }
    let toggle: ref<TogglePersonalLink> = action as TogglePersonalLink;
    if IsDefined(toggle) {
        return true;
    }
    let hack: ref<ActionHacking> = action as ActionHacking;
    return IsDefined(hack) && hack.WasPassed();
}

@wrapMethod(ScriptableDeviceComponentPS)
private final func PushChoicesToInteractionComponent(interactionComponent: ref<InteractionComponent>, const context: script_ref<GetActionsContext>, choices: script_ref<[InteractionChoice]>) -> Void {
    let kept: array<InteractionChoice>;
    let left: Bool = false;
    let n: Int32 = ArraySize(Deref(choices));
    let i: Int32 = 0;
    if n > 0 && this.VRLinkHidesPrompt() {
        while i < n {
            if VRLinkIsJackIn(Deref(choices)[i]) {
                left = true;
            } else {
                ArrayPush(kept, Deref(choices)[i]);
            }
            i += 1;
        }
    }
    if left {
        wrappedMethod(interactionComponent, context, kept);
    } else {
        wrappedMethod(interactionComponent, context, choices);
    }
}


@addField(PlayerPuppet) public let vrLinkBarOn: Bool;
@addField(PlayerPuppet) public let vrLinkBarHeader: String;
@addField(PlayerPuppet) public let vrLinkBarTypeSends: Int32;

public static func VRLinkCaption() -> String {
    let rec: ref<InteractionBase_Record> = TweakDBInterface.GetInteractionBaseRecord(t"Interactions.ConnectPersonalLink");
    if IsDefined(rec) {
        let s: String = LocKeyToString(rec.Caption());
        if StrLen(s) > 0 && !StrBeginsWith(s, "LocKey#") {
            return s;
        }
    }
    return "Jack In";
}

@addMethod(PlayerPuppet)
public func VRLinkBarShow(device: ref<Device>) -> Bool {
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) {
        return false;
    }
    if !this.vrLinkBarOn && bb.GetBool(def.Active) {
        return false;
    }
    let header: String = VRLinkCaption();
    let bottom: String = "";
    if IsDefined(device) {
        bottom = device.GetDeviceName();
    }
    this.vrLinkBarOn = true;
    this.vrLinkBarHeader = header;
    this.vrLinkBarTypeSends = 0;
    bb.SetFloat(def.ProgressBump, 0.0, true);
    bb.SetFloat(def.Progress, 0.0, true);
    bb.SetBool(def.Active, true, true);
    bb.SetString(def.Header, header, true);
    bb.SetString(def.BottomText, bottom, true);
    bb.SetVariant(def.MessageType, ToVariant(SimpleMessageType.Connection), true);
    return true;
}

@addMethod(PlayerPuppet)
public func VRLinkBarProgress(progress: Float) -> Void {
    if !this.vrLinkBarOn {
        return;
    }
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) {
        return;
    }
    if NotEquals(bb.GetString(def.Header), this.vrLinkBarHeader) {
        this.vrLinkBarOn = false;    // someone else's bar now: left to them
        return;
    }
    if this.vrLinkBarTypeSends < 2 {
        this.vrLinkBarTypeSends += 1;
        bb.SetVariant(def.MessageType, ToVariant(SimpleMessageType.Connection), true);
    }
    bb.SetFloat(def.Progress, ClampF(progress, 0.0, 1.0), true);
}

@addMethod(PlayerPuppet)
public func VRLinkBarHide(progress: Float) -> Void {
    if !this.vrLinkBarOn {
        return;
    }
    this.vrLinkBarOn = false;
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) || NotEquals(bb.GetString(def.Header), this.vrLinkBarHeader) {
        return;
    }
    bb.SetFloat(def.Progress, ClampF(progress, 0.0, 1.0), true);
    bb.SetBool(def.Active, false, true);
}
