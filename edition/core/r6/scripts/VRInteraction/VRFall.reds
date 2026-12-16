module VRInteraction.Falls

// r141. The original death task chooses the reaction, applies momentum and
// handles activation. No VR death task override or second physics request.
@if(ModuleExists("RagdollPhysicsOverhaul"))
import RagdollPhysicsOverhaul.*

@if(ModuleExists("ChromeRagdoll"))
import ChromeRagdoll.*

// Meat and Chrome 1.2b locks the body in Prepare/Start and schedules a
// second transition in DeathBlend. All three check ShouldSkipDeathAnimation.
// Mirror RPO's own short-lived hit-evaluation guard, scoped to the death
// callback. Never set the game flag or change its behavior-tree condition.
@if(ModuleExists("ChromeRagdoll") && ModuleExists("RagdollPhysicsOverhaul"))
@addField(NPCPuppet)
public let vrInRpoDeath: Bool;

@if(ModuleExists("ChromeRagdoll") && ModuleExists("RagdollPhysicsOverhaul"))
@wrapMethod(NPCPuppet)
protected cb func OnDeath(evt: ref<gameDeathEvent>) -> Bool {
  let result: Bool;
  if this.vrInRpoDeath || !ChromeRagdollSettings.Enabled() || ChromeRagdollSettings.SplatCompatibility()
      || !CRTargets.IsRagdollCombatant(this) || CRTargets.HasSpecialDeathAnimation(this)
      || !RPO_ShouldForceRagdollDeath(this) {
    return wrappedMethod(evt);
  };
  this.vrInRpoDeath = true;
  CRBraceReaction.Release(this);
  CRReactions.End(this);
  CRBalance.End(this);
  result = wrappedMethod(evt);
  this.vrInRpoDeath = false;
  RPO_DebugLog(this.GetGame(), "VR141 | immediate RPO handoff " + RPO_NpcTag(this));
  return result;
}

@if(ModuleExists("ChromeRagdoll") && ModuleExists("RagdollPhysicsOverhaul"))
@wrapMethod(ScriptedPuppet)
public final const func ShouldSkipDeathAnimation() -> Bool {
  let npc: ref<NPCPuppet> = this as NPCPuppet;
  if IsDefined(npc) && npc.vrInRpoDeath {
    return true;
  };
  return wrappedMethod();
}

// RPO 3.1 restores the resting pose after one undilated second. At 5%
// speed the blend may have advanced only 50 ms. Keep its existing graph
// guard through the same 0.5 s interval RPO uses to identify a new ragdoll.
// Delay only the reset underneath an already active ragdoll.
@if(ModuleExists("RagdollPhysicsOverhaul"))
@addField(RPORestoreCorpsePoseEvent)
public let vrWaitedForBlend: Bool;

@if(ModuleExists("RagdollPhysicsOverhaul"))
@wrapMethod(NPCPuppet)
protected cb func OnRPORestoreCorpsePose(evt: ref<RPORestoreCorpsePoseEvent>) -> Bool {
  let age: Float;
  let later: ref<RPORestoreCorpsePoseEvent>;
  if IsDefined(evt) && !evt.vrWaitedForBlend && this.m_rpoCorpseCutBlocked
      && this.m_rpoRagdollActive && this.IsRagdolling() {
    age = EngineTime.ToFloat(GameInstance.GetSimTime(this.GetGame())) - this.m_rpoRagdollStartTime;
    if age >= 0.00 && age < 0.50 {
      later = new RPORestoreCorpsePoseEvent();
      later.vrWaitedForBlend = true;
      GameInstance.GetDelaySystem(this.GetGame()).DelayEvent(this, later, MaxF(0.01, 0.50 - age), true);
      RPO_DebugLog(this.GetGame(), "VR141 | kept live pose during blend " + RPO_NpcTag(this));
      return false;
    };
  };
  return wrappedMethod(evt);
}
