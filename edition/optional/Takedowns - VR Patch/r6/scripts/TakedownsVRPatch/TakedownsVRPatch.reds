module TakedownsVRPatch

@if(ModuleExists("Codeware"))
public func TakedownsVRLog(text: String) -> Void {
  if !TakedownsVRDebugOn() {
    return;
  }
  ModLog(n"TakedownsVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func TakedownsVRDebugOn() -> Bool {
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
public class TakedownsVRCarGuard extends ScriptableSystem {
  private let m_listening: Bool;
  private let m_padDown: Bool;
  private let m_pressTaken: Bool;
  private let m_releaseStamp: Float;
  private let m_skipped: Int32;

  public static func Get(game: GameInstance) -> ref<TakedownsVRCarGuard> {
    let container: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(game);
    let found: ref<TakedownsVRCarGuard> = container.Get(n"TakedownsVRPatch.TakedownsVRCarGuard") as TakedownsVRCarGuard;
    if !IsDefined(found) {
      found = container.Get(n"TakedownsVRCarGuard") as TakedownsVRCarGuard;
    }
    return found;
  }

  private func OnAttach() -> Void {
    let handler: ref<CallbackSystemHandler> = GameInstance.GetCallbackSystem().RegisterCallback(n"Input/Key", this, n"OnTakedownsVRPadKey");
    if IsDefined(handler) {
      handler.AddTarget(InputTarget.Key(EInputKey.IK_Pad_DigitRight));
      this.m_listening = true;
    }
  }

  private func OnDetach() -> Void {
    if this.m_listening {
      GameInstance.GetCallbackSystem().UnregisterCallback(n"Input/Key", this, n"OnTakedownsVRPadKey");
      this.m_listening = false;
    }
  }

  protected cb func OnTakedownsVRPadKey(evt: ref<KeyInputEvent>) -> Void {
    if NotEquals(evt.GetKey(), EInputKey.IK_Pad_DigitRight) {
      return;
    }
    let game: GameInstance = this.GetGameInstance();
    if Equals(evt.GetAction(), EInputAction.IACT_Press) {
      this.m_pressTaken = (this.m_padDown && this.m_pressTaken) || TakedownsVRCarGuard.TakedownsWantsDpadRight(game);
      this.m_padDown = true;
      return;
    }
    if Equals(evt.GetAction(), EInputAction.IACT_Release) {
      this.m_padDown = false;
      this.m_releaseStamp = TakedownsVRCarGuard.Now(game);
    }
  }

  public func TakesCarCall(player: ref<PlayerPuppet>) -> Bool {
    let game: GameInstance = this.GetGameInstance();
    let now: Float = TakedownsVRCarGuard.Now(game);
    let how: String = "";
    if this.m_pressTaken && (this.m_padDown || now - this.m_releaseStamp <= 0.5) {
      how = "takedown prompt up at the press";
    } else {
      if IsDefined(player) && player.PlayerLastUsedPad() && TakedownsVRCarGuard.TakedownsWantsDpadRight(game) {
        how = "takedown prompt up at the release";
      }
    }
    this.m_pressTaken = false;
    if StrLen(how) == 0 {
      return false;
    }
    this.m_skipped += 1;
    TakedownsVRLog("TKD-02: D-pad right went to the takedown mod, car call skipped (" + how + ", " + IntToString(this.m_skipped) + " so far)");
    return true;
  }

  public static func Now(game: GameInstance) -> Float {
    return EngineTime.ToFloat(GameInstance.GetEngineTime(game));
  }

  public static func TakedownsWantsDpadRight(game: GameInstance) -> Bool {
    let sys: ref<ScriptableSystem> = GameInstance.GetScriptableSystemsContainer(game).Get(n"XnTkSystem");
    if !IsDefined(sys) {
      return false;
    }
    let cls: ref<ReflectionClass> = Reflection.GetClass(n"XnTkSystem");
    if !IsDefined(cls) {
      return false;
    }
    if !TakedownsVRCarGuard.AskBool(sys, cls, n"IsEnabled", n"IsEnabled;") {
      return false;
    }
    if Equals(TakedownsVRCarGuard.AskKey(sys, cls, n"PadKey", n"PadKey;"), EInputKey.IK_Pad_DigitRight) {
      if TakedownsVRCarGuard.AskBool(sys, cls, n"IsOffered", n"IsOffered;") || TakedownsVRCarGuard.AskBool(sys, cls, n"ChainLive", n"ChainLive;") {
        return true;
      }
    }
    if Equals(TakedownsVRCarGuard.AskKey(sys, cls, n"ThrowPadKey", n"ThrowPadKey;"), EInputKey.IK_Pad_DigitRight) {
      if TakedownsVRCarGuard.AskBool(sys, cls, n"ThrowLive", n"ThrowLive;") {
        return true;
      }
    }
    return false;
  }

  private static func Ask(sys: ref<IScriptable>, cls: ref<ReflectionClass>, name: CName, full: CName) -> Variant {
    let none: Variant;
    let f: ref<ReflectionMemberFunc> = cls.GetFunction(name);
    if !IsDefined(f) {
      f = cls.GetFunction(full);
    }
    if !IsDefined(f) {
      return none;
    }
    return f.Call(sys);
  }

  private static func AskBool(sys: ref<IScriptable>, cls: ref<ReflectionClass>, name: CName, full: CName) -> Bool {
    let v: Variant = TakedownsVRCarGuard.Ask(sys, cls, name, full);
    if !IsDefined(v) {
      return false;
    }
    return FromVariant<Bool>(v);
  }

  private static func AskKey(sys: ref<IScriptable>, cls: ref<ReflectionClass>, name: CName, full: CName) -> EInputKey {
    let v: Variant = TakedownsVRCarGuard.Ask(sys, cls, name, full);
    if !IsDefined(v) {
      return EInputKey.IK_None;
    }
    return FromVariant<EInputKey>(v);
  }
}

@if(ModuleExists("Codeware"))
@wrapMethod(PlayerPuppet)
private final func ProcessCallVehicleAction(actionType: gameinputActionType) -> Void {
  let carGuard: ref<TakedownsVRCarGuard> = TakedownsVRCarGuard.Get(this.GetGame());
  if IsDefined(carGuard) {
    if carGuard.TakesCarCall(this) {
      return;
    }
  } else {
    if this.PlayerLastUsedPad() && TakedownsVRCarGuard.TakedownsWantsDpadRight(this.GetGame()) {
      TakedownsVRLog("TKD-02: D-pad right went to the takedown mod, car call skipped (no guard system, prompt up at the release)");
      return;
    }
  }
  wrappedMethod(actionType);
}
