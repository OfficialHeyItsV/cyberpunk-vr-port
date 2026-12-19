module VRSandyDuration

// Keep the active effect alive for charge the game already awarded.
// Never grant charge, spend neural capacity, or restart a stopped implant.
@if(ModuleExists("ChipwareExpansion.System"))
@addField(SandevistanEvents)
private let vrsdLastCharge: Float;

@if(ModuleExists("ChipwareExpansion.System"))
@wrapMethod(SandevistanEvents)
protected func OnEnter(stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  this.vrsdLastCharge = 100.0;
  wrappedMethod(stateContext, scriptInterface);
}

@if(ModuleExists("ChipwareExpansion.System"))
@wrapMethod(SandevistanEvents)
protected final func OnUpdate(timeDelta: Float, stateContext: ref<StateContext>, scriptInterface: ref<StateGameScriptInterface>) -> Void {
  let game: GameInstance;
  let id: EntityID;
  let charge: Float;
  let gain: Float;
  let effect: ref<StatusEffect>;
  let left: Float;
  let total: Float;
  let desired: Float;
  wrappedMethod(timeDelta, stateContext, scriptInterface);
  game = scriptInterface.GetGame();
  id = scriptInterface.executionOwnerEntityID;
  charge = GameInstance.GetStatPoolsSystem(game).GetStatPoolValue(Cast<StatsObjectID>(id), gamedataStatPoolType.SandevistanCharge, true);
  gain = charge - this.vrsdLastCharge;
  this.vrsdLastCharge = charge;
  if gain <= 0.01 || charge > 100.01 || charge <= 0.0 {
    return;
  };
  effect = StatusEffectHelper.GetStatusEffectByID(scriptInterface.executionOwner, t"BaseStatusEffect.SandevistanPlayerBuff");
  if !IsDefined(effect) {
    effect = StatusEffectHelper.GetStatusEffectByID(scriptInterface.executionOwner, t"BaseStatusEffect.CooldownedSandevistanPlayerBuff");
  };
  if !IsDefined(effect) {
    return;
  };
  total = effect.GetTotalDuration();
  left = effect.GetRemainingDuration();
  if total <= 0.0 || left <= 0.0 || left >= total {
    return;
  };
  // Only the fraction actually restored counts, including a partial refill
  // near 100%. Never let the timer grow beyond one full activation.
  desired = MinF(total, left + total * gain * 0.01);
  if desired > left {
    GameInstance.GetStatusEffectSystem(game).SetStatusEffectRemainingDuration(id, effect.GetRecord().GetID(), desired);
  };
}
