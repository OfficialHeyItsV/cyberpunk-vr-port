module CyberfallMenu

@if(ModuleExists("Cyberfall.Localization"))
public func CyberfallMenuSetting(flat: TweakDBID, low: Float, high: Float) -> Float {
  return ClampF(TweakDBInterface.GetFloat(flat, 1.0), low, high);
}

@if(ModuleExists("Cyberfall.Localization"))
@addField(PlayerPuppet)
public let m_cyberfallMenuSeen: Bool;

@if(ModuleExists("Cyberfall.Localization"))
@addField(PlayerPuppet)
public let m_cyberfallMenuLastStart: Vector4;

@if(ModuleExists("Cyberfall.Localization"))
@addField(PlayerPuppet)
public let m_cyberfallMenuHeavy: Bool;

@if(ModuleExists("Cyberfall.Localization"))
@addField(PlayerPuppet)
public let m_cyberfallMenuKickState: CName;

@if(ModuleExists("Cyberfall.Localization"))
@wrapMethod(LocomotionAirEvents)
protected func OnUpdate(timeDelta: Float, stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  let start: Vector4 = DefaultTransition.GetLinearVelocity(scriptInterface);
  let endedBefore: Int32 = CyberfallWallEnded();
  wrappedMethod(timeDelta, stateContext, scriptInterface);
  let player: ref<PlayerPuppet> = scriptInterface.executionOwner as PlayerPuppet;
  if IsDefined(player) {
    this.CyberfallMenuAirFrame(player, start, endedBefore, stateContext, scriptInterface);
  };
}

@if(ModuleExists("Cyberfall.Localization"))
@wrapMethod(LocomotionGroundEvents)
public func OnEnter(stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  wrappedMethod(stateContext, scriptInterface);
  let player: ref<PlayerPuppet> = scriptInterface.executionOwner as PlayerPuppet;
  if IsDefined(player) {
    player.m_cyberfallMenuHeavy = false;
  };
}

@if(ModuleExists("Cyberfall.Localization"))
@addMethod(LocomotionAirEvents)
private final func CyberfallMenuAirFrame(player: ref<PlayerPuppet>, start: Vector4, endedBefore: Int32, stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  let lastStart: Vector4 = player.m_cyberfallMenuLastStart;
  player.m_cyberfallMenuLastStart = start;
  if CyberfallWallEnded() != 1 {
    player.m_cyberfallMenuSeen = false;
  } else {
    if !player.m_cyberfallMenuSeen {
      player.m_cyberfallMenuSeen = true;
      if endedBefore != 1 {
        this.CyberfallMenuTuneKick(player, start, start, true, stateContext);
      } else {
        this.CyberfallMenuTuneKick(player, lastStart, start, false, stateContext);
      };
    };
  };
  this.CyberfallMenuFall(player, stateContext);
}

@if(ModuleExists("Cyberfall.Localization"))
@addMethod(LocomotionAirEvents)
private final func CyberfallMenuTuneKick(player: ref<PlayerPuppet>, before: Vector4, now: Vector4, onTime: Bool, stateContext: ref<StateContext>) -> Void {
  let height: Float = CyberfallMenuSetting(t"CyberfallMenu.kickHeight", 0.0, 2.0);
  let push: Float = CyberfallMenuSetting(t"CyberfallMenu.kickPush", 0.0, 2.0);
  let kick: Vector4;
  let tuned: Vector4;
  player.m_cyberfallMenuHeavy = true;
  player.m_cyberfallMenuKickState = stateContext.GetStateMachineCurrentState(n"Locomotion");
  if height == 1.0 && push == 1.0 {
    return;
  };
  kick = new Vector4(CyberfallWallVelocityX(), CyberfallWallVelocityY(), CyberfallWallVelocityZ(), 0.0);
  tuned = new Vector4(before.X + (kick.X - before.X) * push, before.Y + (kick.Y - before.Y) * push, kick.Z * height, 0.0);
  if onTime {
    stateContext.SetTemporaryVectorParameter(n"impulse", tuned - now, true);
  } else {
    stateContext.SetTemporaryVectorParameter(n"impulse", tuned - kick, true);
  };
}

@if(ModuleExists("Cyberfall.Localization"))
@addMethod(LocomotionAirEvents)
private final func CyberfallMenuFall(player: ref<PlayerPuppet>, stateContext: ref<StateContext>) -> Void {
  let state: CName;
  let gravity: Float;
  let params: ref<LocomotionParameters>;
  if !player.m_cyberfallMenuHeavy {
    return;
  };
  if CyberfallWallIsRunning() {
    player.m_cyberfallMenuHeavy = false;
    return;
  };
  state = stateContext.GetStateMachineCurrentState(n"Locomotion");
  if !Equals(state, player.m_cyberfallMenuKickState) {
    player.m_cyberfallMenuKickState = n"";
    if !Equals(state, n"fall") && !Equals(state, n"unsecureFootingFall") && !Equals(state, n"slideFall") {
      player.m_cyberfallMenuHeavy = false;
      return;
    };
  };
  gravity = CyberfallMenuSetting(t"CyberfallMenu.fallGravity", 0.1, 3.0);
  if gravity == 1.0 {
    return;
  };
  params = new LocomotionParameters();
  this.GetStateDefaultLocomotionParameters(params);
  params.SetUpwardsGravity(params.GetUpwardsGravity(-16.0) * gravity);
  params.SetDownwardsGravity(params.GetDownwardsGravity(-16.0) * gravity);
  stateContext.SetTemporaryScriptableParameter(n"locomotionParameters", params, true);
}
