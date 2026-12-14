module DrugDealerVRPatch

@if(ModuleExists("Codeware"))
public func DDVRLog(text: String) -> Void {
  if !DDVRDebugOn() {
    return;
  }
  ModLog(n"DDVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func DDVRDebugOn() -> Bool {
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
public func DDVRWindowSize(widget: wref<inkWidget>) -> Vector2 {
  let at: wref<inkWidget> = widget;
  let steps: Int32 = 0;
  while IsDefined(at) && steps < 64 {
    if at.IsA(n"inkVirtualWindow") {
      return at.GetSize();
    };
    at = at.GetParentWidget();
    steps += 1;
  };
  return Vector2(0.0, 0.0);
}

@if(ModuleExists("Codeware"))
public func DDVRMoveChildren(source: wref<inkCompoundWidget>, target: wref<inkCompoundWidget>) -> Int32 {
  let moved: Int32 = 0;
  if !IsDefined(source) || !IsDefined(target) {
    return 0;
  };
  while source.GetNumChildren() > 0 && moved < 64 {
    let before: Int32 = source.GetNumChildren();
    let child: wref<inkWidget> = source.GetWidgetByIndex(0);
    if !IsDefined(child) {
      return moved;
    };
    child.Reparent(target);
    if source.GetNumChildren() >= before {
      return moved;
    };
    moved += 1;
  };
  return moved;
}


@if(ModuleExists("Codeware") && ModuleExists("DrugDealer.State"))
public class DDVRMenuHost extends ScriptableSystem {
  private let m_hub: wref<inkGameController>;
  private let m_host: wref<inkCompoundWidget>;
  private let m_page: wref<inkCompoundWidget>;
  private let m_root: wref<inkCompoundWidget>;
  private let m_container: wref<inkCompoundWidget>;
  private let m_background: wref<inkWidget>;
  private let m_backgroundSize: Vector2;

  public static func Get() -> ref<DDVRMenuHost> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"DrugDealerVRPatch.DDVRMenuHost") as DDVRMenuHost;
  }

  public func HubOpened(hub: wref<inkGameController>) -> Void {
    if IsDefined(this.m_host) || IsDefined(this.m_root) {
      this.GiveBack(false, "another hub menu opened");
    };
    this.m_hub = hub;
    if !IsDefined(hub) {
      return;
    };
    let hubRoot: wref<inkCompoundWidget> = hub.GetRootCompoundWidget();
    if IsDefined(hubRoot) {
      let old: wref<inkWidget> = hubRoot.GetWidgetByPathName(n"DDVRPatchHost");
      if IsDefined(old) {
        hubRoot.RemoveChild(old);
        DDVRLog("DDV-01 a canvas of ours left in the hub menu was removed");
      };
    };
  }

  public func HubClosing(hub: wref<inkGameController>) -> Void {
    if IsDefined(this.m_hub) && !Equals(hub, this.m_hub) {
      return;
    };
    if IsDefined(this.m_host) || IsDefined(this.m_root) {
      this.GiveBack(false, "the hub menu is closing");
    };
    this.m_hub = null;
  }

  private func Held() -> Bool {
    if !IsDefined(this.m_host) || !IsDefined(this.m_root) {
      return false;
    };
    let own: Vector2 = DDVRWindowSize(this.m_root);
    return own.X >= 1.0;
  }

  public func Blur(gameCtrl: ref<inkGameController>, enable: Bool) -> Void {
    if !IsDefined(gameCtrl) {
      return;
    };
    if enable {
      if !IsDefined(this.m_hub) {
        return;
      };
      if IsDefined(this.m_host) || IsDefined(this.m_root) {
        if this.Held() {
          return;
        };
        this.GiveBack(false, "its popup is gone");
      };
      let found: wref<inkCompoundWidget> = this.FindPage(gameCtrl);
      if IsDefined(found) {
        this.Take(found);
      };
      return;
    };
    if !IsDefined(this.m_host) && !IsDefined(this.m_root) {
      return;
    };
    if !this.Held() {
      this.GiveBack(false, "its popup is gone");
      return;
    };
    let slots: wref<inkCompoundWidget> = gameCtrl.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
    if !IsDefined(slots) {
      return;
    };
    let wrapper: wref<inkWidget> = this.m_root.GetParentWidget();
    if !IsDefined(wrapper) {
      return;
    };
    let slot: wref<inkWidget> = wrapper.GetParentWidget();
    if !IsDefined(slot) {
      return;
    };
    let owner: wref<inkCompoundWidget> = slot.GetParentWidget() as inkCompoundWidget;
    if !IsDefined(owner) || !Equals(owner, slots) {
      return;
    };
    let top: wref<inkWidget> = slots.GetWidgetByIndex(slots.GetNumChildren() - 1);
    if !Equals(top, slot) {
      DDVRLog("DDV-01 page stays in the menu: the popup that hid was another one, on top of it");
      return;
    };
    this.GiveBack(true, "the page is closing");
  }

  private func FindPage(gameCtrl: ref<inkGameController>) -> wref<inkCompoundWidget> {
    let slots: wref<inkCompoundWidget> = gameCtrl.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
    if !IsDefined(slots) {
      return null;
    };
    let i: Int32 = slots.GetNumChildren() - 1;
    while i >= 0 {
      let slot: wref<inkCompoundWidget> = slots.GetWidgetByIndex(i) as inkCompoundWidget;
      if IsDefined(slot) {
        let j: Int32 = slot.GetNumChildren() - 1;
        while j >= 0 {
          let wrapper: wref<inkCompoundWidget> = slot.GetWidgetByIndex(j) as inkCompoundWidget;
          if IsDefined(wrapper) {
            let root: wref<inkCompoundWidget> = wrapper.GetWidgetByPathName(n"Root") as inkCompoundWidget;
            if IsDefined(root) && IsDefined(root.GetWidgetByPathName(n"dd_container") as inkCompoundWidget) {
              return root;
            };
          };
          j -= 1;
        };
      };
      i -= 1;
    };
    return null;
  }

  private func Take(root: wref<inkCompoundWidget>) -> Void {
    let hubRoot: wref<inkCompoundWidget> = this.m_hub.GetRootCompoundWidget();
    let container: wref<inkCompoundWidget> = root.GetWidgetByPathName(n"dd_container") as inkCompoundWidget;
    if !IsDefined(hubRoot) || !IsDefined(container) {
      DDVRLog("DDV-01 page left where it is: the hub menu has no root widget");
      return;
    };
    let menu: Vector2 = DDVRWindowSize(hubRoot);
    let own: Vector2 = DDVRWindowSize(root);
    if menu.X < 100.0 || menu.Y < 100.0 || own.X < 100.0 || own.Y < 100.0 {
      DDVRLog(s"DDV-01 page left where it is: no window size (menu \(menu.X) x \(menu.Y), popup \(own.X) x \(own.Y))");
      return;
    };
    if AbsF(menu.X - own.X) <= 2.0 && AbsF(menu.Y - own.Y) <= 2.0 {
      DDVRLog(s"DDV-01 page left where it is: the menu and the popup have the same window, \(menu.X) x \(menu.Y)");
      return;
    };
    let rootScale: Vector2 = root.GetScale();
    let hostScale: Vector2 = Vector2(1.0, 1.0);
    if rootScale.X > 0.01 && rootScale.Y > 0.01 {
      hostScale = rootScale;
    };
    let host: ref<inkCanvas> = new inkCanvas();
    host.SetName(n"DDVRPatchHost");
    host.SetAnchor(inkEAnchor.Centered);
    host.SetAnchorPoint(Vector2(0.5, 0.5));
    host.SetSize(Vector2(3840.0, 2160.0));
    host.SetScale(hostScale);
    host.Reparent(hubRoot);
    if !IsDefined(hubRoot.GetWidgetByPathName(n"DDVRPatchHost")) {
      DDVRLog("DDV-01 page left where it is: the hub menu did not take a canvas");
      return;
    };
    let page: ref<inkCanvas> = new inkCanvas();
    page.SetName(n"DDVRPatchPage");
    page.SetAnchor(container.GetAnchor());
    page.SetAnchorPoint(container.GetAnchorPoint());
    page.SetMargin(container.GetMargin());
    page.SetSize(container.GetSize());
    page.SetScale(container.GetScale());
    this.m_host = host;
    this.m_page = page;
    this.m_root = root;
    this.m_container = container;
    let others: Int32 = 0;
    let placed: Bool = false;
    let at: Int32 = 0;
    let turns: Int32 = 0;
    while at < root.GetNumChildren() && turns < 64 {
      turns += 1;
      let child: wref<inkWidget> = root.GetWidgetByIndex(at);
      if !IsDefined(child) {
        at += 1;
      } else {
        if Equals(child.GetName(), n"dd_container") {
          if !placed {
            page.Reparent(host);
            placed = true;
          };
          at += 1;
        } else {
          let before: Int32 = root.GetNumChildren();
          child.Reparent(host);
          if root.GetNumChildren() >= before {
            at += 1;
          } else {
            others += 1;
          };
        };
      };
    };
    if !placed {
      page.Reparent(host);
    };
    let moved: Int32 = DDVRMoveChildren(container, page);
    if others == 0 && moved == 0 {
      this.GiveBack(false, "nothing of the page could be moved");
      return;
    };
    let wide: Float = 0.0;
    let high: Float = 0.0;
    let background: wref<inkWidget> = host.GetWidgetByPathName(n"dd_bg_rect");
    if IsDefined(background) {
      let fit: Float = MinF(menu.X / 3840.0, menu.Y / 2160.0);
      let was: Vector2 = background.GetSize();
      this.m_background = background;
      this.m_backgroundSize = was;
      wide = MaxF(was.X, (3840.0 + 2.0 * MaxF(0.0, menu.X / fit - 3840.0) + 8.0) / hostScale.X);
      high = MaxF(was.Y, (2160.0 + 2.0 * MaxF(0.0, menu.Y / fit - 2160.0) + 8.0) / hostScale.Y);
      background.SetSize(Vector2(wide, high));
    };
    let hubSize: Vector2 = hubRoot.GetSize();
    let rootSize: Vector2 = root.GetSize();
    DDVRLog(s"DDV-01 page in the menu: \(others) widgets and \(moved) parts, menu window \(menu.X) x \(menu.Y), popup window \(own.X) x \(own.Y), hub root \(hubSize.X) x \(hubSize.Y), popup root \(rootSize.X) x \(rootSize.Y) scale \(rootScale.X), background \(wide) x \(high)");
  }

  private func GiveBack(hide: Bool, why: String) -> Void {
    let host: wref<inkCompoundWidget> = this.m_host;
    let page: wref<inkCompoundWidget> = this.m_page;
    let root: wref<inkCompoundWidget> = this.m_root;
    let container: wref<inkCompoundWidget> = this.m_container;
    let moved: Int32 = 0;
    let others: Int32 = 0;
    if IsDefined(this.m_background) {
      this.m_background.SetSize(this.m_backgroundSize);
    };
    if IsDefined(root) && IsDefined(host) {
      if hide {
        root.SetOpacity(0.0);
      };
      if IsDefined(page) && IsDefined(container) {
        moved = DDVRMoveChildren(page, container);
      };
      let at: Int32 = 0;
      let place: Int32 = 0;
      let turns: Int32 = 0;
      while at < host.GetNumChildren() && turns < 64 {
        turns += 1;
        let child: wref<inkWidget> = host.GetWidgetByIndex(at);
        if !IsDefined(child) {
          at += 1;
        } else {
          if Equals(child.GetName(), n"DDVRPatchPage") {
            at += 1;
            place += 1;
          } else {
            let before: Int32 = host.GetNumChildren();
            child.Reparent(root, place);
            if host.GetNumChildren() >= before {
              at += 1;
            } else {
              if !Equals(root.GetWidgetByIndex(place), child) {
                root.ReorderChild(child, place);
              };
              others += 1;
              place += 1;
            };
          };
        };
      };
    };
    if IsDefined(host) {
      let parent: wref<inkCompoundWidget> = host.GetParentWidget() as inkCompoundWidget;
      if IsDefined(parent) {
        parent.RemoveChild(host);
      };
    };
    this.m_host = null;
    this.m_page = null;
    this.m_root = null;
    this.m_container = null;
    this.m_background = null;
    DDVRLog(s"DDV-01 page back in its own root (\(why)): \(others) widgets and \(moved) parts, hidden \(hide)");
  }
}

@if(ModuleExists("Codeware") && ModuleExists("DrugDealer.State"))
public func DDVRPageBlur(gameCtrl: ref<inkGameController>, enable: Bool) -> Void {
  let host: ref<DDVRMenuHost> = DDVRMenuHost.Get();
  if IsDefined(host) {
    host.Blur(gameCtrl, enable);
  };
}

@if(!ModuleExists("Codeware") || !ModuleExists("DrugDealer.State"))
public func DDVRPageBlur(gameCtrl: ref<inkGameController>, enable: Bool) -> Void {}

@if(ModuleExists("Codeware") && ModuleExists("DrugDealer.State"))
@wrapMethod(MenuHubGameController)
protected cb func OnInitialize() -> Bool {
  let result: Bool = wrappedMethod();
  let host: ref<DDVRMenuHost> = DDVRMenuHost.Get();
  if IsDefined(host) {
    host.HubOpened(this);
  };
  return result;
}

@if(ModuleExists("Codeware") && ModuleExists("DrugDealer.State"))
@wrapMethod(MenuHubGameController)
protected cb func OnUninitialize() -> Bool {
  let result: Bool = wrappedMethod();
  let host: ref<DDVRMenuHost> = DDVRMenuHost.Get();
  if IsDefined(host) {
    host.HubClosing(this);
  };
  DDVRFitNotifications();
  return result;
}


@if(ModuleExists("Codeware") && ModuleExists("NightlyNow.Notification"))
public func DDVRFitNotifications() -> Void {
  let ink: ref<inkSystem> = GameInstance.GetInkSystem();
  if !IsDefined(ink) {
    return;
  };
  let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkHUDLayer");
  if !IsDefined(layer) {
    return;
  };
  let window: wref<inkVirtualWindow> = layer.GetVirtualWindow();
  if !IsDefined(window) {
    return;
  };
  let hudRoot: wref<inkCompoundWidget> = window.GetWidgetByPathName(n"Root") as inkCompoundWidget;
  if !IsDefined(hudRoot) {
    return;
  };
  let size: Vector2 = window.GetSize();
  if size.X < 100.0 || size.Y < 100.0 {
    return;
  };
  let scale: Float = MinF(size.X / 3840.0, size.Y / 2160.0);
  let count: Int32 = hudRoot.GetNumChildren();
  let i: Int32 = 0;
  while i < count {
    let canvas: wref<inkWidget> = hudRoot.GetWidgetByIndex(i);
    if IsDefined(canvas) && Equals(canvas.GetName(), n"NNNotificationCanvas") {
      let now: Vector2 = canvas.GetScale();
      if AbsF(now.X - scale) > 0.01 * scale || AbsF(now.Y - scale) > 0.01 * scale {
        canvas.SetScale(Vector2(scale, scale));
        canvas.SetTranslation(Vector2((size.X - 3840.0 * scale) * 0.5, (size.Y - 2160.0 * scale) * 0.5));
        DDVRLog(s"DDV-02 notification canvas fitted: HUD window \(size.X) x \(size.Y), scale \(now.X) to \(scale)");
      };
    };
    i += 1;
  };
}

@if(!ModuleExists("Codeware") || !ModuleExists("NightlyNow.Notification"))
public func DDVRFitNotifications() -> Void {}

@if(ModuleExists("Codeware") && ModuleExists("NightlyNow.Notification"))
public class DDVRFitLater extends DelayCallback {
  public func Call() -> Void {
    DDVRFitNotifications();
  }
}

@if(ModuleExists("Codeware") && ModuleExists("NightlyNow.Notification"))
public func DDVRFitNotificationsIn(seconds: Float) -> Void {
  let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
  if IsDefined(delay) {
    delay.DelayCallback(new DDVRFitLater(), seconds, false);
  };
}

@if(ModuleExists("Codeware") && ModuleExists("NightlyNow.Notification"))
@wrapMethod(healthbarWidgetGameController)
protected cb func OnInitialize() -> Bool {
  let result: Bool = wrappedMethod();
  DDVRFitNotifications();
  DDVRFitNotificationsIn(1.0);
  DDVRFitNotificationsIn(5.0);
  return result;
}

@if(ModuleExists("Codeware") && ModuleExists("NightlyNow.Notification"))
@wrapMethod(PopupStateUtils)
public final static func SetBackgroundBlur(gameCtrl: ref<inkGameController>, enable: Bool) -> Void {
  wrappedMethod(gameCtrl, enable);
  DDVRPageBlur(gameCtrl, enable);
  DDVRFitNotifications();
}
