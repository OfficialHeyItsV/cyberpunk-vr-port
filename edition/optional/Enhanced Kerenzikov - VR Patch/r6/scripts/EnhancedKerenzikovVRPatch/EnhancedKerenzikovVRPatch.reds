
@if(ModuleExists("Codeware"))
public func EKVRLog(text: String) -> Void {
  if !EKVRDebugOn() {
    return;
  }
  ModLog(n"EnhancedKerenzikovVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func EKVRDebugOn() -> Bool {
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

@if(ModuleExists("Codeware"))
public func EKVRFail(text: String) -> Void {
  ModLog(n"EnhancedKerenzikovVRPatch", text);
}

@if(ModuleExists("Codeware"))
public class EKVRSettings extends ScriptableSystem {
  @runtimeProperty("ModSettings.mod", "Enhanced Kerenzikov - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Hold left stick click to end Kerenzikov")
  @runtimeProperty("ModSettings.description", "On (default): while Kerenzikov is on, holding the left stick pressed in ends it. Off: the click does nothing to Kerenzikov.")
  public let clickEnds: Bool = true;

  @runtimeProperty("ModSettings.mod", "Enhanced Kerenzikov - VR Patch")
  @runtimeProperty("ModSettings.displayName", "Hold time (seconds)")
  @runtimeProperty("ModSettings.description", "How long the left stick click must be held to end Kerenzikov. Default 0.7 s.")
  @runtimeProperty("ModSettings.step", "0.05")
  @runtimeProperty("ModSettings.min", "0.30")
  @runtimeProperty("ModSettings.max", "2.00")
  public let clickHoldSeconds: Float = 0.70;

  private func OnAttach() -> Void {
    EKVRSettingsListen(this, true);
  }

  private func OnDetach() -> Void {
    EKVRSettingsListen(this, false);
  }

  public static func Get(game: GameInstance) -> ref<EKVRSettings> {
    return GameInstance.GetScriptableSystemsContainer(game).Get(n"EKVRSettings") as EKVRSettings;
  }
}

@if(ModuleExists("ModSettingsModule"))
public func EKVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
  if on {
    ModSettings.RegisterListenerToClass(settings);
  } else {
    ModSettings.UnregisterListenerToClass(settings);
  }
}

@if(!ModuleExists("ModSettingsModule"))
public func EKVRSettingsListen(settings: ref<IScriptable>, on: Bool) -> Void {
}

@if(ModuleExists("Codeware"))
public class EKVRTick extends DelayCallback {
  public let watch: wref<EKVRWatch>;
  public let serial: Int32;

  public func Call() -> Void {
    let w: ref<EKVRWatch> = this.watch;
    if IsDefined(w) {
      w.Tick(this.serial);
    }
  }
}

@if(ModuleExists("Codeware"))
public class EKVRWatch extends ScriptableSystem {
  private let m_active: Bool;
  private let m_serial: Int32;
  private let m_armed: Bool;
  private let m_down: Bool;
  private let m_downAt: Float;
  private let m_ended: Bool;
  private let m_endAt: Float;
  private let m_asks: Int32;
  private let m_noPortSaid: Bool;
  private let m_player: wref<PlayerPuppet>;

  public static func Get(game: GameInstance) -> ref<EKVRWatch> {
    return GameInstance.GetScriptableSystemsContainer(game).Get(n"EKVRWatch") as EKVRWatch;
  }

  public func ReadClick() -> Float {
    let slot: ref<ReflectionStaticFunc> = Reflection.GetGlobalFunction(n"GetVRSharedSlot");
    let args: array<Variant>;
    let ok: Bool;
    let value: Variant;
    if !IsDefined(slot) {
      return -1.0;
    }
    ArrayPush(args, ToVariant(176));
    value = slot.Call(args, ok);
    if !ok {
      return -1.0;
    }
    return FromVariant<Float>(value);
  }

  private func RealNow() -> Float {
    return EngineTime.ToFloat(GameInstance.GetEngineTime(this.GetGameInstance()));
  }

  private func Schedule() -> Void {
    let tick: ref<EKVRTick> = new EKVRTick();
    tick.watch = this;
    tick.serial = this.m_serial;
    GameInstance.GetDelaySystem(this.GetGameInstance()).DelayCallback(tick, 0.03, false);
  }

  public func Begin(player: ref<PlayerPuppet>) -> Void {
    let settings: ref<EKVRSettings> = EKVRSettings.Get(this.GetGameInstance());
    let click: Float;
    let line: String;
    if IsDefined(settings) && !settings.clickEnds {
      return;
    }
    click = this.ReadClick();
    if click < 0.0 {
      if !this.m_noPortSaid {
        this.m_noPortSaid = true;
        line = "EKV-01: the port's left stick click (GetVRSharedSlot 176) cannot be read: holding it does nothing";
        EKVRFail(line);
      }
      return;
    }
    this.m_armed = click < 0.5;
    this.m_down = false;
    this.m_ended = false;
    this.m_asks = 0;
    this.m_player = player;
    line = "EKV-01: Kerenzikov on; hold the left stick click " + FloatToString(IsDefined(settings) ? settings.clickHoldSeconds : 0.70) + " s to end it" + (this.m_armed ? "" : " (click held at the start: let go first)");
    EKVRLog(line);
    if !this.m_active {
      this.m_active = true;
      this.m_serial += 1;
      this.Schedule();
    }
  }

  private func Stop() -> Void {
    this.m_active = false;
    this.m_serial += 1;
    this.m_player = null;
  }

  private func End(player: ref<PlayerPuppet>, held: Float) -> Void {
    let evt: ref<PSMPostponedParameterBool> = new PSMPostponedParameterBool();
    let line: String;
    evt.id = n"requestKerenzikovDeactivationWithEaseOut";
    evt.value = true;
    player.QueueEvent(evt);
    this.m_asks += 1;
    if !this.m_ended {
      this.m_ended = true;
      this.m_endAt = this.RealNow();
      line = "EKV-01: left stick click held " + FloatToString(held) + " s: Kerenzikov asked to end (ease out)";
      EKVRLog(line);
    }
  }

  public func Tick(serial: Int32) -> Void {
    let player: ref<PlayerPuppet> = this.m_player;
    let settings: ref<EKVRSettings>;
    let hold: Float = 0.70;
    let click: Float;
    let on: Bool;
    let now: Float;
    let line: String;
    if serial != this.m_serial || !this.m_active {
      return;
    }
    if !IsDefined(player) {
      this.Stop();
      return;
    }
    click = this.ReadClick();
    if click < 0.0 {
      this.Stop();
      return;
    }
    on = StatusEffectSystem.ObjectHasStatusEffect(player, t"BaseStatusEffect.KerenzikovPlayerBuff");
    now = this.RealNow();
    if !on {
      if this.m_ended {
        line = "EKV-01: Kerenzikov ended " + FloatToString(now - this.m_endAt) + " s after the ask";
        EKVRLog(line);
        this.m_ended = false;
      }
      this.m_armed = false;
      this.m_down = false;
      this.Stop();
      return;
    }
    if this.m_ended {
      if now - this.m_endAt > 1.0 && this.m_asks < 2 {
        line = "EKV-01: Kerenzikov still on 1 s after the ask: asked again";
        EKVRLog(line);
        this.End(player, now - this.m_downAt);
      }
      this.Schedule();
      return;
    }
    settings = EKVRSettings.Get(this.GetGameInstance());
    if IsDefined(settings) {
      if !settings.clickEnds {
        this.Stop();
        return;
      }
      hold = settings.clickHoldSeconds;
    }
    if click < 0.5 {
      this.m_armed = true;
      this.m_down = false;
    } else {
      if this.m_armed {
        if !this.m_down {
          this.m_down = true;
          this.m_downAt = now;
        } else {
          if now - this.m_downAt >= hold {
            this.End(player, now - this.m_downAt);
          }
        }
      }
    }
    this.Schedule();
  }
}

@if(ModuleExists("Codeware"))
@wrapMethod(PlayerPuppet)
protected cb func OnStatusEffectApplied(evt: ref<ApplyStatusEffectEvent>) -> Bool {
  let result: Bool = wrappedMethod(evt);
  let watch: ref<EKVRWatch>;
  if IsDefined(evt) && IsDefined(evt.staticData) && Equals(evt.staticData.GetID(), t"BaseStatusEffect.KerenzikovPlayerBuff") {
    watch = EKVRWatch.Get(this.GetGame());
    if IsDefined(watch) {
      watch.Begin(this);
    }
  }
  return result;
}
