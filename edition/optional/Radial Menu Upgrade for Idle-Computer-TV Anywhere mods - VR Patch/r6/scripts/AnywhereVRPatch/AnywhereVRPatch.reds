module AnywhereVRPatch

@if(ModuleExists("ComputerAnywhereVRPatch.Open"))
import ComputerAnywhereVRPatch.Open.*

@if(ModuleExists("Codeware"))
public func AnyVRLog(text: String) -> Void {
  if !AnyVRDebugOn() {
    return;
  }
  ModLog(n"AnywhereVRPatch", text);
}

@if(ModuleExists("ComputerAnywhereVRPatch.Open"))
public func AnyVRDebugOn() -> Bool {
  return CAVROpenDebugOn();
}

@if(!ModuleExists("ComputerAnywhereVRPatch.Open"))
public func AnyVRDebugOn() -> Bool {
  return false;
}

@if(ModuleExists("Codeware"))
public func AnyVRFail(text: String) -> Void {
  ModLog(n"AnywhereVRPatch", text);
}

@if(!ModuleExists("Codeware"))
public func AnyVRFail(text: String) -> Void {}

@if(!ModuleExists("Codeware"))
public func AnyVRLog(text: String) -> Void {}

@if(ModuleExists("ComputerAnywhereVRPatch.Open"))
public func AnyVROpenComputer(game: GameInstance) -> Bool {
  return CAVROpenComputer(game);
}

@if(!ModuleExists("ComputerAnywhereVRPatch.Open"))
public func AnyVROpenComputer(game: GameInstance) -> Bool {
  AnyVRLog("open without the scene: the module ComputerAnywhereVRPatch.Open (Computer Anywhere - VR Patch, ddvr16) is "
    + "not installed: not taken");
  return false;
}

public func AnyVRComputerIdentifier() -> Int32 {
  return 267644;
}

public func AnyVRIconThere() -> Bool {
  return IsDefined(TweakDBInterface.GetUIIconRecord(t"UIIcon.anywhere_computer"));
}

public func AnyVRPropThere() -> Bool {
  return IsDefined(TweakDBInterface.GetPropRecord(t"Props.distance_tester"));
}

public func AnyVRModsThere() -> Bool {
  return AnyVRIconThere() && AnyVRPropThere();
}

public func AnyVRAbsent() -> String {
  let icon: Bool = AnyVRIconThere();
  let prop: Bool = AnyVRPropThere();
  if !icon && !prop {
    return "UIIcon.anywhere_computer (the radial mod) and Props.distance_tester (Computer Anywhere)";
  };
  if !icon {
    return "UIIcon.anywhere_computer (the radial mod)";
  };
  if !prop {
    return "Props.distance_tester (Computer Anywhere)";
  };
  return "nothing";
}

public func AnyVRCompInstalled(game: GameInstance) -> Bool {
  return GameInstance.GetQuestsSystem(game).GetFactStr("deceptious_quest_23") < 0;
}

public func AnyVRCanDoComp(game: GameInstance) -> Bool {
  return GameInstance.GetQuestsSystem(game).GetFactStr("can_do_comp") > 0 && AnyVRCompInstalled(game);
}

public func AnyVRFacts(game: GameInstance) -> String {
  let facts: ref<QuestsSystem> = GameInstance.GetQuestsSystem(game);
  return "can_do_comp " + IntToString(facts.GetFactStr("can_do_comp"))
    + ", deceptious_quest_23 " + IntToString(facts.GetFactStr("deceptious_quest_23"))
    + ", deceptious_idle " + IntToString(facts.GetFactStr("deceptious_idle"));
}

public func AnyVRState(game: GameInstance) -> String {
  let player: ref<PlayerPuppet> = GetPlayer(game);
  let psm: ref<IBlackboard>;
  if !IsDefined(player) {
    return "V: not found";
  };
  psm = player.GetPlayerStateMachineBlackboard();
  if !IsDefined(psm) {
    return "V: state not found";
  };
  return "V: weapon in hand " + (IsDefined(GameObject.GetActiveWeapon(player)) ? "yes" : "no")
    + ", combat " + IntToString(psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Combat))
    + ", vehicle " + IntToString(psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Vehicle))
    + ", locomotion " + IntToString(psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.Locomotion))
    + ", high level " + IntToString(psm.GetInt(GetAllBlackboardDefs().PlayerStateMachine.HighLevel));
}

@addField(MenuHubLogicController)
private let m_anyVRComputerBtn: wref<inkWidget>;

@wrapMethod(MenuHubLogicController)
protected cb func OnInitialize() -> Bool {
  let result: Bool = wrappedMethod();
  this.AnyVRMakeComputerEntry();
  return result;
}

@addMethod(MenuHubLogicController)
private func AnyVRMakeComputerEntry() -> Void {
  let game: GameInstance = GetGameInstance();
  let root: wref<inkCompoundWidget>;
  let container: wref<inkCompoundWidget>;
  let button: wref<inkWidget>;
  let controller: wref<MenuItemController>;
  let data: MenuData;
  let installed: Bool;
  let allowed: Bool;
  if IsDefined(this.m_anyVRComputerBtn) {
    return;
  };
  if !AnyVRModsThere() {
    AnyVRLog("hub menu: no Computer entry, not in the game: " + AnyVRAbsent());
    return;
  };
  root = this.GetRootCompoundWidget();
  container = root.GetWidgetByPathName(n"mainMenu/buttonsContainer") as inkCompoundWidget;
  if !IsDefined(container) {
    AnyVRLog("hub menu: no Computer entry, the hub has no mainMenu/buttonsContainer");
    return;
  };
  button = this.SpawnFromLocal(container, n"menu_button");
  if IsDefined(button) {
    controller = button.GetController() as MenuItemController;
  };
  if !IsDefined(controller) {
    if IsDefined(button) {
      container.RemoveChild(button);
    };
    AnyVRFail("hub menu: no Computer entry, the hub's menu_button could not be made");
    return;
  };
  button.SetMargin(new inkMargin(-330.0, 170.0, 0.0, 0.0));
  data.identifier = AnyVRComputerIdentifier();
  data.parentIdentifier = EnumInt(HubMenuItems.Cyberware);
  data.label = "Computer";
  controller.Init(data);
  installed = AnyVRCompInstalled(game);
  allowed = AnyVRCanDoComp(game);
  controller.AnyVRComputerLook(installed, allowed);
  this.m_anyVRComputerBtn = button;
  AnyVRLog("hub menu: Computer entry made, " + (allowed ? "allowed" : "locked") + " (" + AnyVRFacts(game) + "; "
    + AnyVRState(game) + "), picture "
    + (installed ? "UIIcon.anywhere_computer" : "UIIcon.anywhere_computer_missing"));
}

@addMethod(MenuItemController)
public func AnyVRComputerLook(installed: Bool, allowed: Bool) -> Void {
  let label: String = "Computer";
  let icon: wref<inkWidget>;
  let text: wref<inkWidget>;
  this.UpdateButton(label, installed ? t"UIIcon.anywhere_computer" : t"UIIcon.anywhere_computer_missing");
  icon = inkWidgetRef.Get(this.m_icon);
  if IsDefined(icon) {
    icon.UnbindProperty(n"tintColor");
    icon.SetTintColor(new HDRColor(1.0, 1.0, 1.0, 1.0));
    icon.SetSize(new Vector2(80.0, 67.5));
    icon.SetOpacity(allowed ? 0.8 : 0.3);
  };
  if allowed {
    MenuItemController.ApplyEnabledLayout(this.m_label, this.GetRootWidget());
  } else {
    text = inkWidgetRef.Get(this.m_label);
    if IsDefined(text) {
      text.BindProperty(n"tintColor", n"MainColors.MildRed");
      text.SetOpacity(0.80);
    };
  };
}

@wrapMethod(MenuItemController)
protected cb func OnMenuChangeRelease(e: ref<inkPointerEvent>) -> Bool {
  if this.m_menuData.identifier == AnyVRComputerIdentifier() {
    if e.IsAction(n"click") {
      this.AnyVRComputerPress();
    };
    return true;
  };
  return wrappedMethod(e);
}

@addMethod(MenuItemController)
private func AnyVRComputerPress() -> Void {
  let game: GameInstance = GetGameInstance();
  let blocked: ref<UIMenuNotificationEvent>;
  let there: Bool = AnyVRModsThere();
  let installed: Bool = there && AnyVRCompInstalled(game);
  let allowed: Bool = there && AnyVRCanDoComp(game);
  let held: Bool = StatusEffectSystem.ObjectHasStatusEffectWithTag(GetPlayer(game), n"LockInHubMenu");
  if allowed && !held {
    if AnyVROpenComputer(game) {
      this.PlaySound(n"Button", n"OnPress");
      this.QueueBroadcastEvent(new ForceCloseHubMenuEvent());
      AnyVRLog("press: allowed, the computer opened without the scene (ANY-05), no fact set, and the hub menu asked to "
        + "close (" + AnyVRFacts(game) + "; " + AnyVRState(game) + ")");
      return;
    };
  };
  if allowed && !held {
    this.PlaySound(n"Button", n"OnPress");
    GameInstance.GetQuestsSystem(game).SetFactStr("deceptious_idle", 4);
    this.QueueBroadcastEvent(new ForceCloseHubMenuEvent());
    AnyVRLog("press: allowed, deceptious_idle set to 4 and the hub menu asked to close (" + AnyVRFacts(game) + "; "
      + AnyVRState(game) + ")");
  } else {
    blocked = new UIMenuNotificationEvent();
    blocked.m_notificationType = UIMenuNotificationType.InventoryActionBlocked;
    this.QueueEvent(blocked);
    this.AnyVRComputerLook(installed, false);
    AnyVRLog("press: locked, nothing set (" + AnyVRFacts(game) + "; " + AnyVRState(game)
      + (held ? ", the game holds V in the hub menu" : "")
      + (there ? "" : ", not in the game: " + AnyVRAbsent()) + ")");
  };
}
