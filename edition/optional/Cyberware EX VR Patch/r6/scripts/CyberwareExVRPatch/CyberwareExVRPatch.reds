module CyberwareExVRPatch

@if(ModuleExists("CyberwareEx"))
public class CwexVRScanListener {
  public let player: wref<PlayerPuppet>;
  private let pressed: Bool;
  private let held: Bool;
  private let shownAtPress: Bool;

  protected cb func OnAction(action: ListenerAction, consumer: ListenerActionConsumer) -> Bool {
    if NotEquals(ListenerAction.GetName(action), n"IconicCyberware") {
      return false;
    };
    let player: ref<PlayerPuppet> = this.player;
    if !IsDefined(player) {
      return false;
    };
    let kind: gameinputActionType = ListenerAction.GetType(action);
    if Equals(kind, gameinputActionType.BUTTON_PRESSED) {
      this.pressed = true;
      this.held = false;
      this.shownAtPress = player.CwexVRScannerShown();
      return false;
    };
    if Equals(kind, gameinputActionType.BUTTON_HOLD_COMPLETE) {
      this.held = true;
      return false;
    };
    if Equals(kind, gameinputActionType.BUTTON_RELEASED) {
      let tap: Bool = this.pressed && !this.held;
      let shown: Bool = this.shownAtPress && player.CwexVRScannerShown();
      this.pressed = false;
      this.held = false;
      this.shownAtPress = false;
      if tap && shown {
        player.CwexVROverclockWhileScanning();
      };
    };
    return false;
  }
}

@if(ModuleExists("CyberwareEx"))
@addField(PlayerPuppet)
private let m_cwexVRScanListener: ref<CwexVRScanListener>;

@if(ModuleExists("CyberwareEx"))
@wrapMethod(PlayerPuppet)
protected cb func OnGameAttached() -> Bool {
  let result: Bool = wrappedMethod();
  if this.IsControlledByLocalPeer() || IsHost() {
    if !IsDefined(this.m_cwexVRScanListener) {
      this.m_cwexVRScanListener = new CwexVRScanListener();
      this.m_cwexVRScanListener.player = this;
    };
    this.RegisterInputListener(this.m_cwexVRScanListener, n"IconicCyberware");
  };
  return result;
}

@if(ModuleExists("CyberwareEx"))
@wrapMethod(PlayerPuppet)
protected cb func OnDetach() -> Bool {
  if IsDefined(this.m_cwexVRScanListener) {
    this.UnregisterInputListener(this.m_cwexVRScanListener);
  };
  return wrappedMethod();
}

@if(ModuleExists("CyberwareEx"))
@wrapMethod(PlayerPuppet)
private final func ActivateIconicCyberware() {
  if this.CwexVROverclockWhileScanning() {
    return;
  };
  wrappedMethod();
}

@if(ModuleExists("CyberwareEx"))
@addMethod(PlayerPuppet)
public func CwexVRIsScanning() -> Bool {
  let vision: Int32 = this.GetPlayerStateMachineBlackboard().GetInt(GetAllBlackboardDefs().PlayerStateMachine.Vision);
  return Equals(IntEnum<gamePSMVision>(vision), gamePSMVision.Focus);
}

@if(ModuleExists("CyberwareEx"))
@addMethod(PlayerPuppet)
public func CwexVRScannerShown() -> Bool {
  return GameInstance.GetBlackboardSystem(this.GetGame()).Get(GetAllBlackboardDefs().UI_Scanner).GetBool(GetAllBlackboardDefs().UI_Scanner.UIVisible);
}

@if(ModuleExists("CyberwareEx"))
@addMethod(PlayerPuppet)
public func CwexVRHasOverclock() -> Bool {
  return EquipmentSystem.GetData(this).HasTaggedItem(gamedataEquipmentArea.SystemReplacementCW, n"Cyberdeck")
    && PlayerDevelopmentSystem.GetData(this).IsNewPerkBought(gamedataNewPerkType.Intelligence_Central_Milestone_3) == 3;
}

@if(ModuleExists("CyberwareEx"))
@addMethod(PlayerPuppet)
public func CwexVROverclockWhileScanning() -> Bool {
  if !this.CwexVRIsScanning() || !this.CwexVRHasOverclock() {
    return false;
  };
  let wasOn: Bool = QuickHackableHelper.IsOverclockedStateActive(this);
  let turnedOn: Bool = QuickHackableHelper.TryToCycleOverclockedState(this);
  if turnedOn {
    this.IconicCyberwareActivated();
  } else {
    if !wasOn {
      let audioEvent: ref<SoundPlayEvent> = new SoundPlayEvent();
      audioEvent.soundName = n"ui_grenade_empty";
      this.QueueEvent(audioEvent);
    };
  };
  let dpadAction: ref<DPADActionPerformed> = new DPADActionPerformed();
  dpadAction.action = EHotkey.LBRB;
  dpadAction.state = EUIActionState.COMPLETED;
  dpadAction.successful = turnedOn || wasOn;
  GameInstance.GetUISystem(this.GetGame()).QueueEvent(dpadAction);
  return true;
}
