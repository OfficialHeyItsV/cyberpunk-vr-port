// A forced death can cut straight to the graph's resting pose before the
// physics proxy is ready. Start the normal reaction, then hand it to the
// game's ragdoll on simulation time so slow motion also slows the handoff.
public class VRCombatFallEvent extends Event {}

@addField(NPCPuppet)
public let vrCombatFallPending: Bool;

@addMethod(NPCPuppet)
public final func VRCombatFallEligible() -> Bool {
  let kind: gamedataNPCType = this.GetNPCType();
  let instigator: wref<GameObject>;
  let player: ref<PlayerPuppet>;
  if !this.IsAttached() || this.IsRagdolling() || this.IsBoss() || this.IsQuest()
      || (NotEquals(kind, gamedataNPCType.Human) && NotEquals(kind, gamedataNPCType.Android))
      || ScriptedPuppet.IsBeingGrappled(this) || !ScriptedPuppet.CanRagdoll(this)
      || VehicleComponent.IsMountedToVehicle(this.GetGame(), this)
      || GameInstance.GetWorkspotSystem(this.GetGame()).IsActorInWorkspot(this)
      || this.GetMovePolicesComponent().IsOnOffMeshLink()
      || StatusEffectSystem.ObjectHasStatusEffect(this, t"BaseStatusEffect.ForceKillFromRagdoll")
      || StatusEffectSystem.ObjectHasStatusEffectWithTag(this, n"BrainMeltDeathAnimation")
      || StatusEffectSystem.ObjectHasStatusEffectWithTag(this, n"DisableRagdoll") {
    return false;
  };
  if !IsDefined(this.GetHitReactionComponent()) {
    return false;
  };
  instigator = this.GetHitReactionComponent().GetHitInstigator();
  player = GetPlayer(this.GetGame());
  return IsDefined(instigator) && IsDefined(player) && Equals(instigator.GetEntityID(), player.GetEntityID());
}

@addMethod(NPCPuppet)
public final func VRQueueCombatFall() -> Void {
  if !this.vrCombatFallPending {
    this.vrCombatFallPending = true;
    GameInstance.GetDelaySystem(this.GetGame()).DelayEvent(this, new VRCombatFallEvent(), 0.14, false);
  };
}

@addMethod(NPCPuppet)
protected cb func OnVRCombatFall(evt: ref<VRCombatFallEvent>) -> Bool {
  if !this.vrCombatFallPending {
    return false;
  };
  this.vrCombatFallPending = false;
  if this.IsDead() && this.VRCombatFallEligible() {
    this.QueueEvent(CreateForceRagdollEvent(n"VRCombatFall"));
  };
  return true;
}

@wrapMethod(AIDeathReactionsTask)
protected func GetDeathReactionType(context: ScriptExecutionContext) -> Int32 {
  let reaction: Int32 = wrappedMethod(context);
  let npc: ref<NPCPuppet>;
  // In game 2.50, 6 bypasses the reaction and 7 is a normal death.
  if reaction == 6 && !ScriptExecutionContext.GetArgumentBool(context, n"WasDeadOnInit") {
    npc = ScriptExecutionContext.GetOwner(context) as NPCPuppet;
    if IsDefined(npc) && npc.VRCombatFallEligible() {
      npc.VRQueueCombatFall();
      return 7;
    };
  };
  return reaction;
}

@wrapMethod(AIDeathReactionsTask)
protected func ShouldFastForward(context: script_ref<ScriptExecutionContext>) -> Bool {
  let npc: ref<NPCPuppet> = ScriptExecutionContext.GetOwner(Deref(context)) as NPCPuppet;
  if IsDefined(npc) && npc.vrCombatFallPending {
    return false;
  };
  return wrappedMethod(context);
}
