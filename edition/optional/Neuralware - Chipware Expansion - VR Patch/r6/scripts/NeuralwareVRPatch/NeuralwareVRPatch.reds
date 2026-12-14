module NeuralwareVRPatch

@if(ModuleExists("ChipwareExpansion.System"))
import ChipwareExpansion.System.*

@addField(PlayerPuppet)
public let m_vrNeuralDrawAt: Float;

public func NeuralwareVRDrawAmount() -> Float {
  return 1.0;
}

public func NeuralwareVRDrawGap() -> Float {
  return 4.0;
}

@if(ModuleExists("ChipwareExpansion.System"))
public func NeuralwareVRSmokeDraw(player: ref<GameObject>) -> Float {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  let system: ref<NeuralWareSystem>;
  let now: Float;
  if !IsDefined(puppet) {
    return 0.0;
  }
  now = EngineTime.ToFloat(GameInstance.GetSimTime(puppet.GetGame()));
  if puppet.m_vrNeuralDrawAt > 0.0 && now >= puppet.m_vrNeuralDrawAt && now - puppet.m_vrNeuralDrawAt < NeuralwareVRDrawGap() {
    return 0.0;
  }
  system = NeuralWareSystem.GetInstance(puppet.GetGame());
  if !IsDefined(system) {
    return 0.0;
  }
  puppet.m_vrNeuralDrawAt = now;
  system.RestoreNeuralCapacity(NeuralwareVRDrawAmount());
  return NeuralwareVRDrawAmount();
}

@if(!ModuleExists("ChipwareExpansion.System"))
public func NeuralwareVRSmokeDraw(player: ref<GameObject>) -> Float {
  return 0.0;
}
