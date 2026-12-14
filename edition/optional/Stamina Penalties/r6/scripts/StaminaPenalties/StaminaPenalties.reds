module StaminaPenalties

public func StaminaPenaltiesFlag(flat: TweakDBID, fallback: Bool) -> Bool {
  return TweakDBInterface.GetBool(flat, fallback);
}

public func StaminaPenaltiesValue(flat: TweakDBID, fallback: Float, low: Float, high: Float) -> Float {
  return ClampF(TweakDBInterface.GetFloat(flat, fallback), low, high);
}

@addField(PlayerPuppet)
public let m_staminaPenaltiesMods: array<ref<gameStatModifierData>>;

@addField(PlayerPuppet)
public let m_staminaPenaltiesOn: Bool;

@addMethod(PlayerPuppet)
public final func StaminaPenaltiesSpared() -> Bool {
  return RPGManager.HasStatFlag(this, gamedataStatType.CanIgnoreStamina)
    || RPGManager.HasStatFlag(this, gamedataStatType.ExhaustionImmunity)
    || StatusEffectSystem.ObjectHasStatusEffectOfType(this, gamedataStatusEffectType.Berserk);
}

@addMethod(PlayerPuppet)
public final func StaminaPenaltiesStart() -> Void {
  let stats: ref<StatsSystem>;
  let id: StatsObjectID;
  let jumpCut: Float;
  let speedCut: Float;
  if this.m_staminaPenaltiesOn {
    return;
  };
  stats = GameInstance.GetStatsSystem(this.GetGame());
  id = Cast<StatsObjectID>(this.GetEntityID());
  jumpCut = StaminaPenaltiesValue(t"StaminaPenalties.jumpCut", 0.7, 0.0, 0.95);
  speedCut = StaminaPenaltiesValue(t"StaminaPenalties.speedCut", 0.5, 0.0, 0.95);
  ArrayClear(this.m_staminaPenaltiesMods);
  if StaminaPenaltiesFlag(t"StaminaPenalties.blockSprint", true) {
    ArrayPush(this.m_staminaPenaltiesMods, RPGManager.CreateStatModifier(gamedataStatType.CanSprint, gameStatModifierType.Multiplier, 0.0));
  };
  if jumpCut > 0.0 {
    ArrayPush(this.m_staminaPenaltiesMods, RPGManager.CreateStatModifier(gamedataStatType.JumpHeight, gameStatModifierType.Multiplier, 1.0 - jumpCut));
  };
  if speedCut > 0.0 {
    ArrayPush(this.m_staminaPenaltiesMods, RPGManager.CreateStatModifier(gamedataStatType.MaxSpeed, gameStatModifierType.Multiplier, 1.0 - speedCut));
  };
  for mod in this.m_staminaPenaltiesMods {
    stats.AddModifier(id, mod);
  };
  this.m_staminaPenaltiesOn = true;
}

@addMethod(PlayerPuppet)
public final func StaminaPenaltiesLift() -> Void {
  let stats: ref<StatsSystem>;
  let id: StatsObjectID;
  if !this.m_staminaPenaltiesOn {
    return;
  };
  stats = GameInstance.GetStatsSystem(this.GetGame());
  id = Cast<StatsObjectID>(this.GetEntityID());
  for mod in this.m_staminaPenaltiesMods {
    stats.RemoveModifier(id, mod);
  };
  ArrayClear(this.m_staminaPenaltiesMods);
  this.m_staminaPenaltiesOn = false;
}

@addMethod(PlayerPuppet)
public final func StaminaPenaltiesStamina(percent: Float) -> Void {
  if !StaminaPenaltiesFlag(t"StaminaPenalties.enabled", true) || this.StaminaPenaltiesSpared() {
    this.StaminaPenaltiesLift();
    return;
  };
  if !this.m_staminaPenaltiesOn {
    if percent <= 0.01 {
      this.StaminaPenaltiesStart();
    };
    return;
  };
  if percent > 0.01 && percent >= StaminaPenaltiesValue(t"StaminaPenalties.recoverAt", 25.0, 0.0, 100.0) {
    this.StaminaPenaltiesLift();
  };
}

@wrapMethod(StaminaListener)
public func OnStatPoolValueChanged(oldValue: Float, newValue: Float, percToPoints: Float) -> Void {
  wrappedMethod(oldValue, newValue, percToPoints);
  let player: ref<PlayerPuppet> = this.m_player;
  if IsDefined(player) {
    player.StaminaPenaltiesStamina(newValue);
  };
}

@if(ModuleExists("Cyberfall.Localization"))
@wrapMethod(LocomotionAirEvents)
protected func OnUpdate(timeDelta: Float, stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  wrappedMethod(timeDelta, stateContext, scriptInterface);
  if timeDelta > 0.0 && CyberfallWallIsRunning() && StaminaPenaltiesFlag(t"StaminaPenalties.wallRunDrain", true) {
    let rate: Float = StaminaPenaltiesValue(t"StaminaPenalties.wallRunDrainRate", 20.0, 0.0, 200.0);
    let player: ref<PlayerPuppet> = scriptInterface.executionOwner as PlayerPuppet;
    if rate > 0.0 && IsDefined(player) {
      PlayerStaminaHelpers.ModifyStamina(player, -rate * timeDelta);
    };
  };
}

public func StaminaPenaltiesWeaponFree(scriptInterface: ref<StateGameScriptInterface>) -> Bool {
  return StaminaPenaltiesFlag(t"StaminaPenalties.noWeaponStamina", true) && IsDefined(scriptInterface.executionOwner as PlayerPuppet);
}

@wrapMethod(ShootEvents)
protected final func ConsumeStamina(scriptInterface: ref<StateGameScriptInterface>, attackRecord: wref<Attack_Record>, staminaPenaltyMultiplier: Float, staminaFullChargePenaltyMultiplier: Float) -> Void {
  if StaminaPenaltiesWeaponFree(scriptInterface) {
    return;
  };
  wrappedMethod(scriptInterface, attackRecord, staminaPenaltyMultiplier, staminaFullChargePenaltyMultiplier);
}

@wrapMethod(MeleeTransition)
protected final func ConsumeStamina(scriptInterface: ref<StateGameScriptInterface>, attackData: ref<MeleeAttackData>) -> Void {
  if StaminaPenaltiesWeaponFree(scriptInterface) {
    return;
  };
  wrappedMethod(scriptInterface, attackData);
}

@wrapMethod(QuickMeleeEvents)
protected final func ConsumeStamina(scriptInterface: ref<StateGameScriptInterface>) -> Void {
  if StaminaPenaltiesWeaponFree(scriptInterface) {
    return;
  };
  wrappedMethod(scriptInterface);
}

@wrapMethod(LeftHandCyberwareActionAbstractEvents)
protected final func ConsumeStamina(scriptInterface: ref<StateGameScriptInterface>) -> Void {
  if StaminaPenaltiesWeaponFree(scriptInterface) {
    return;
  };
  wrappedMethod(scriptInterface);
}

@wrapMethod(MeleeBodySlamAttackEvents)
protected final func SpawnBodySlamAttack(stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>, attackStage: Int32) -> Void {
  wrappedMethod(stateContext, scriptInterface, attackStage);
  if StaminaPenaltiesWeaponFree(scriptInterface) {
    this.m_staminaCost = 0.0;
  };
}
