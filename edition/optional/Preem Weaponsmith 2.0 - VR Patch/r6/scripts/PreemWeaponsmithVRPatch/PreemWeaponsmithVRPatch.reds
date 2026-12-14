module PreemWeaponsmithVRPatch

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRLog(text: String) -> Void {
  if !PWVRDebugOn() {
    return;
  }
  ModLog(n"PreemVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func PWVRDebugOn() -> Bool {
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

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRWindowSize(widget: wref<inkWidget>) -> Vector2 {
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

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRIsPreemPopup(name: CName) -> Bool {
  let text: String = NameToString(name);
  return StrContains(text, "PreemModSelectorPopup") || StrContains(text, "PreemSettingsPopup");
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRMiddle(menu: Vector2, own: Vector2, wide: Float, side: Bool) -> Float {
  let middle: Float = menu.X * 0.5;
  if side {
    middle = MinF(middle, own.X - wide * 0.5);
  };
  return MaxF(middle, wide * 0.5);
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRInside(widget: wref<inkWidget>, box: wref<inkWidget>) -> Bool {
  let at: wref<inkWidget> = widget;
  let steps: Int32 = 0;
  while IsDefined(at) && steps < 32 {
    if Equals(at, box) {
      return true;
    };
    at = at.GetParentWidget();
    steps += 1;
  };
  return false;
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRTakesPointerAt(widget: wref<inkWidget>, point: Vector2, depth: Int32) -> Bool {
  if !IsDefined(widget) || depth > 8 || !widget.IsVisible() {
    return false;
  };
  if widget.IsInteractive() {
    let at: RectF = GetScreenPosition(widget);
    if point.X >= at.Left && point.X <= at.Right && point.Y >= at.Top && point.Y <= at.Bottom {
      return true;
    };
  };
  let group: wref<inkCompoundWidget> = widget as inkCompoundWidget;
  if IsDefined(group) {
    let count: Int32 = group.GetNumChildren();
    let i: Int32 = 0;
    while i < count && i < 64 {
      if PWVRTakesPointerAt(group.GetWidgetByIndex(i), point, depth + 1) {
        return true;
      };
      i += 1;
    };
  };
  return false;
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public func PWVRShown(widget: wref<inkWidget>, top: wref<inkWidget>) -> Bool {
  let at: wref<inkWidget> = widget;
  let steps: Int32 = 0;
  while IsDefined(at) && steps < 64 {
    if !at.IsVisible() {
      return false;
    };
    if Equals(at, top) {
      return true;
    };
    at = at.GetParentWidget();
    steps += 1;
  };
  return false;
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public class PWVRLook extends DelayCallback {
  public let serial: Int32;

  public func Call() -> Void {
    let fit: ref<PWVRFit> = PWVRFit.Get();
    if IsDefined(fit) {
      fit.Look(this.serial);
    };
  }
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
public class PWVRFit extends ScriptableSystem {
  private let m_menu: wref<inkGameController>;
  private let m_serial: Int32;
  private let m_looks: Int32;
  private let m_popups: wref<inkGameController>;
  private let m_listening: Bool;
  private let m_box: wref<inkWidget>;
  private let m_state: Int32;
  private let m_tries: Int32;
  private let m_corrections: Int32;
  private let m_wasScale: Vector2;
  private let m_wasMove: Vector2;
  private let m_wasPivot: Vector2;
  private let m_menuWindow: Vector2;
  private let m_ownWindow: Vector2;
  private let m_firstMiddle: Vector2;
  private let m_firstWide: Float;
  private let m_parentPixels: Float;
  private let m_wantMiddle: Vector2;
  private let m_wantWide: Float;
  private let m_move: Vector2;
  private let m_pointerRight: Bool;
  private let m_lostClicks: Int32;
  private let m_lostAtLook: Int32;
  private let m_side: Bool;
  private let m_sameLogged: Bool;
  private let m_watchLogged: Bool;
  private let m_noWindow: Int32;
  private let m_frameAsked: Bool;
  private let m_frame: Bool;
  private let m_frameWhy: String;
  private let m_frameMiddle: Vector2;
  private let m_frameSpan: Vector2;
  private let m_buttonPixels: Float;
  private let m_frameLogged: Bool;
  private let m_sized: Bool;
  private let m_wasSize: Vector2;
  private let m_sizeShown: Vector2;
  private let m_sideLog: Bool;
  private let m_sideFromA: Vector2;
  private let m_sideFromB: Vector2;
  private let m_boxes: Int32;
  private let m_releases: Int32;
  private let m_clicks: Int32;
  private let m_clickLines: Int32;

  public static func Get() -> ref<PWVRFit> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"PreemWeaponsmithVRPatch.PWVRFit") as PWVRFit;
  }

  public func MenuOpened(menu: wref<inkGameController>) -> Void {
    this.EndWatch("another crafting menu opened");
    this.m_menu = menu;
    this.m_serial += 1;
    this.m_looks = 0;
    this.m_noWindow = 0;
    this.m_boxes = 0;
    this.m_releases = 0;
    this.m_clicks = 0;
    if IsDefined(menu) {
      this.Queue();
    };
  }

  public func MenuClosing(menu: wref<inkGameController>) -> Void {
    if IsDefined(this.m_menu) && !Equals(menu, this.m_menu) {
      return;
    };
    this.EndWatch("the crafting menu is closing");
    this.m_menu = null;
    this.m_serial += 1;
    if this.m_boxes > 0 {
      PWVRLog(s"PWS-02 crafting menu closed: \(this.m_boxes) boxes placed in it; the look at clicks was called \(this.m_releases) times and looked at \(this.m_clicks) clicks");
      this.m_boxes = 0;
    };
  }

  private func OnDetach() -> Void {
    this.Unlisten();
  }

  private func EndWatch(why: String) -> Void {
    this.GiveBack(why);
    this.Forget();
  }

  private func Queue() -> Void {
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if !IsDefined(delay) {
      this.EndWatch("no delay system");
      return;
    };
    let look: ref<PWVRLook> = new PWVRLook();
    look.serial = this.m_serial;
    delay.DelayCallback(look, 0.05, false);
  }

  public func Look(serial: Int32) -> Void {
    if serial != this.m_serial {
      return;
    };
    if !IsDefined(this.m_menu) {
      this.EndWatch("the crafting menu is gone");
      return;
    };
    this.m_looks += 1;
    if !this.WindowsDiffer() {
      return;
    };
    let box: wref<inkWidget> = this.FindBox();
    if !IsDefined(box) {
      if this.m_state != 0 || this.m_listening {
        this.Forget();
      };
    } else {
      if !IsDefined(this.m_box) || !Equals(box, this.m_box) {
        this.Forget();
        this.m_box = box;
        this.m_state = 1;
      };
      this.Step();
    };
    this.Queue();
  }

  private func WindowsDiffer() -> Bool {
    let menuRoot: wref<inkCompoundWidget> = this.m_menu.GetRootCompoundWidget();
    let menu: Vector2 = PWVRWindowSize(menuRoot);
    let own: Vector2;
    let ink: ref<inkSystem> = GameInstance.GetInkSystem();
    if IsDefined(ink) {
      let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkGameNotificationsLayer");
      if IsDefined(layer) {
        let window: wref<inkVirtualWindow> = layer.GetVirtualWindow();
        if IsDefined(window) {
          own = window.GetSize();
        };
      };
    };
    if menu.X < 100.0 || menu.Y < 100.0 || own.X < 100.0 || own.Y < 100.0 {
      this.m_noWindow += 1;
      if this.m_noWindow >= 40 {
        PWVRLog("PWS-01 nothing more is done in this crafting menu: no window size in 40 looks (menu "
          + s"\(menu.X) x \(menu.Y), popups \(own.X) x \(own.Y))");
        if this.m_state != 0 || this.m_listening {
          this.EndWatch("no window size");
        };
        return false;
      };
      this.Queue();
      return false;
    };
    this.m_noWindow = 0;
    this.m_menuWindow = menu;
    this.m_ownWindow = own;
    if AbsF(menu.X - own.X) <= 2.0 && AbsF(menu.Y - own.Y) <= 2.0 {
      if this.m_state != 0 || this.m_listening {
        this.EndWatch("the menu and the popups have one window now");
      };
      if !this.m_sameLogged {
        this.m_sameLogged = true;
        PWVRLog(s"PWS-01 nothing to do: the crafting menu and the popups have the same window, \(menu.X) x \(menu.Y)");
      };
      return false;
    };
    if !this.m_watchLogged {
      this.m_watchLogged = true;
      PWVRLog("PWS-01 watching the crafting menu for Preem Weaponsmith's popups: menu window "
        + s"\(menu.X) x \(menu.Y), popup window \(own.X) x \(own.Y)");
    };
    return true;
  }

  private func FindBox() -> wref<inkWidget> {
    let slots: wref<inkCompoundWidget> = this.FindSlots();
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
          if IsDefined(wrapper) && PWVRIsPreemPopup(wrapper.GetName()) {
            let root: wref<inkCompoundWidget> = wrapper.GetWidgetByPathName(n"Root") as inkCompoundWidget;
            if IsDefined(root) {
              let box: wref<inkWidget> = root.GetWidgetByPathName(n"container");
              if IsDefined(box) {
                return box;
              };
            };
          };
          j -= 1;
        };
      };
      i -= 1;
    };
    return null;
  }

  private func FindSlots() -> wref<inkCompoundWidget> {
    let slots: wref<inkCompoundWidget>;
    if IsDefined(this.m_popups) {
      slots = this.m_popups.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
      if IsDefined(slots) {
        return slots;
      };
    };
    let ink: ref<inkSystem> = GameInstance.GetInkSystem();
    if !IsDefined(ink) {
      return null;
    };
    let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkGameNotificationsLayer");
    if !IsDefined(layer) {
      return null;
    };
    let first: wref<inkGameController> = layer.GetGameController() as inkGameController;
    if IsDefined(first) {
      slots = first.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
      if IsDefined(slots) {
        this.m_popups = first;
        return slots;
      };
    };
    let all: array<wref<inkIGameController>> = layer.GetGameControllers();
    let i: Int32 = 0;
    while i < ArraySize(all) && i < 64 {
      let one: wref<inkGameController> = all[i] as inkGameController;
      if IsDefined(one) {
        slots = one.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
        if IsDefined(slots) {
          this.m_popups = one;
          return slots;
        };
      };
      i += 1;
    };
    return null;
  }

  private func Step() -> Void {
    if this.m_listening && (this.m_side || this.m_pointerRight) {
      this.Unlisten();
    };
    if this.m_state == 1 {
      this.Place();
      return;
    };
    if this.m_state == 2 {
      this.Check();
    };
    if this.m_state == 5 {
      this.Sized();
      return;
    };
    if this.m_state == 4 && this.m_sized {
      this.SizeBack("the box is left as the mod shows it");
    };
    if this.m_state == 3 && (this.m_sideLog || (this.m_frame && !this.m_frameLogged)) {
      this.Where();
    };
  }

  private func Place() -> Void {
    let box: wref<inkWidget> = this.m_box;
    let size: Vector2 = box.GetSize();
    let at: RectF = GetScreenPosition(box);
    let wide: Float = at.Right - at.Left;
    let high: Float = at.Bottom - at.Top;
    if size.X < 1.0 || size.Y < 1.0 || wide < 1.0 || high < 1.0 {
      this.m_tries += 1;
      if this.m_tries > 40 {
        this.m_state = 4;
        PWVRLog(s"PWS-01 box left as the mod shows it: not on screen within 40 looks (\(size.X) x \(size.Y) units, \(wide) x \(high) px)");
      };
      return;
    };
    let menu: Vector2 = this.m_menuWindow;
    let own: Vector2 = this.m_ownWindow;
    let wasScale: Vector2 = box.GetScale();
    let wasMove: Vector2 = box.GetTranslation();
    if AbsF(wasScale.X - 1.0) > 0.001 || AbsF(wasScale.Y - 1.0) > 0.001 || AbsF(wasMove.X) > 0.5
      || AbsF(wasMove.Y) > 0.5 {
      this.m_state = 4;
      PWVRLog("PWS-01 box left as it is: it has a scale or a move already (scale "
        + s"\(wasScale.X) x \(wasScale.Y), moved \(wasMove.X), \(wasMove.Y) units)");
      return;
    };
    let menuPixels: Float = MinF(menu.X / 3840.0, menu.Y / 2160.0);
    let wantWide: Float = size.X * menuPixels;
    let factor: Float = wantWide / wide;
    if wasScale.X < 0.01 || wasScale.Y < 0.01 || factor < 0.25 || factor > 4.0 {
      this.m_state = 4;
      PWVRLog(s"PWS-01 box left as the mod shows it: its sizes are not what this was made for (\(size.X) x \(size.Y) units, \(wide) x \(high) px, scale \(wasScale.X), menu window \(menu.X) x \(menu.Y), popup window \(own.X) x \(own.Y))");
      return;
    };
    if !this.m_frameAsked {
      this.m_frameAsked = true;
      this.m_boxes += 1;
      this.m_frame = this.FindFrame(menuPixels);
      let frameUnits: Vector2 = Vector2(this.m_frameSpan.X / menuPixels, this.m_frameSpan.Y / menuPixels);
      if this.m_frame && (frameUnits.X < size.X * 0.5 || frameUnits.X > size.X * 2.0 || frameUnits.Y < size.Y * 0.5 || frameUnits.Y > size.Y * 2.0) {
        this.m_frame = false;
        this.m_frameWhy = s"it measures \(frameUnits.X) x \(frameUnits.Y) of the menu's units, not between half and twice the box's own \(size.X) x \(size.Y)";
      };
      if !this.m_frame {
        PWVRLog(s"PWS-02 no frame to go by (\(this.m_frameWhy)): the box goes where PWS-01 puts it");
      } else {
        let newSize: Vector2 = Vector2(MaxF(size.X, frameUnits.X), MaxF(size.Y, frameUnits.Y));
        let grows: Bool = newSize.X > size.X + 0.5 || newSize.Y > size.Y + 0.5;
        let sizeText: String = "stays";
        if grows {
          sizeText = s"goes to \(newSize.X) x \(newSize.Y)";
        };
        let buttonText: String = "no SETTINGS button to test the measure by";
        if this.m_buttonPixels > 0.0 {
          buttonText = s"its SETTINGS button measures \(this.m_buttonPixels) px per unit, the menu has \(menuPixels)";
        };
        PWVRLog(s"PWS-02 frame at \(this.m_frameMiddle.X - this.m_frameSpan.X * 0.5)..\(this.m_frameMiddle.X + this.m_frameSpan.X * 0.5) x \(this.m_frameMiddle.Y - this.m_frameSpan.Y * 0.5)..\(this.m_frameMiddle.Y + this.m_frameSpan.Y * 0.5) px, \(frameUnits.X) x \(frameUnits.Y) of the menu's units; \(buttonText); the box's size \(size.X) x \(size.Y) units \(sizeText)");
        if grows {
          this.m_wasSize = size;
          this.m_sizeShown = Vector2(wide * newSize.X / size.X, high * newSize.Y / size.Y);
          this.m_sized = true;
          box.SetSize(newSize);
          this.m_state = 5;
          this.m_tries = 0;
          return;
        };
      };
    };
    let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    let wantHigh: Float = high * factor;
    let want: Vector2;
    want.X = PWVRMiddle(menu, own, wantWide, this.m_side);
    want.Y = menu.Y * 0.5 + (middle.Y - own.Y * 0.5) * factor;
    want.Y = MaxF(MinF(want.Y, menu.Y - wantHigh * 0.5), wantHigh * 0.5);
    if this.m_frame {
      if !this.m_side {
        want.X = MaxF(MinF(this.m_frameMiddle.X, menu.X - wantWide * 0.5), wantWide * 0.5);
      };
      want.Y = MaxF(MinF(this.m_frameMiddle.Y, menu.Y - wantHigh * 0.5), wantHigh * 0.5);
    };
    this.m_wasScale = wasScale;
    this.m_wasMove = box.GetTranslation();
    this.m_wasPivot = box.GetRenderTransformPivot();
    this.m_firstMiddle = middle;
    this.m_firstWide = wide;
    this.m_parentPixels = wide / size.X / wasScale.X;
    this.m_wantMiddle = want;
    this.m_wantWide = wantWide;
    this.m_move = Vector2(this.m_wasMove.X + (want.X - middle.X) / this.m_parentPixels, this.m_wasMove.Y + (want.Y - middle.Y) / this.m_parentPixels);
    box.SetRenderTransformPivot(Vector2(0.5, 0.5));
    box.SetScale(Vector2(wasScale.X * factor, wasScale.Y * factor));
    box.SetTranslation(this.m_move);
    this.m_state = 2;
    this.m_tries = 0;
    this.m_corrections = 0;
  }

  private func FindFrame(menuPixels: Float) -> Bool {
    this.m_frameMiddle = Vector2(0.0, 0.0);
    this.m_frameSpan = Vector2(0.0, 0.0);
    this.m_buttonPixels = 0.0;
    this.m_frameWhy = "";
    let root: wref<inkCompoundWidget> = this.m_menu.GetRootCompoundWidget();
    if !IsDefined(root) {
      this.m_frameWhy = "the crafting menu has no root widget";
      return false;
    };
    let holder: wref<inkCompoundWidget> = root.GetWidgetByPathName(n"craftingPanel/inkCanvasWidget2/inkCanvasWidget7/itemDetailsContainer/weaponPreviewContainer") as inkCompoundWidget;
    if !IsDefined(holder) {
      this.m_frameWhy = "the crafting menu has no weaponPreviewContainer";
      return false;
    };
    if !PWVRShown(holder, root) {
      this.m_frameWhy = "weaponPreviewContainer, or a widget it is in, is not shown: another tab of the menu";
      return false;
    };
    let frame: wref<inkWidget> = holder;
    let button: wref<inkWidget>;
    let count: Int32 = holder.GetNumChildren();
    let i: Int32 = 0;
    while i < count && i < 64 {
      let child: wref<inkWidget> = holder.GetWidgetByIndex(i);
      if IsDefined(child) && child.IsVisible() {
        if Equals(child.GetName(), n"workbench") {
          frame = child;
        };
        if Equals(child.GetName(), n"button") {
          let mine: Vector2 = child.GetSize();
          if AbsF(mine.X - 220.0) < 0.5 && AbsF(mine.Y - 64.0) < 0.5 {
            button = child;
          };
        };
      };
      i += 1;
    };
    let at: RectF = GetScreenPosition(frame);
    let wide: Float = at.Right - at.Left;
    let high: Float = at.Bottom - at.Top;
    let menu: Vector2 = this.m_menuWindow;
    if wide < 100.0 || high < 100.0 {
      this.m_frameWhy = s"it measures \(wide) x \(high) px, less than 100 px one way";
      return false;
    };
    if at.Left < -2.0 || at.Top < -2.0 || at.Right > menu.X + 2.0 || at.Bottom > menu.Y + 2.0 {
      this.m_frameWhy = s"it measures \(at.Left)..\(at.Right) x \(at.Top)..\(at.Bottom) px, not inside the menu's window of \(menu.X) x \(menu.Y)";
      return false;
    };
    if IsDefined(button) {
      let b: RectF = GetScreenPosition(button);
      this.m_buttonPixels = (b.Right - b.Left) / 220.0;
      if this.m_buttonPixels < menuPixels * 0.85 || this.m_buttonPixels > menuPixels * 1.15 {
        this.m_frameWhy = s"its SETTINGS button measures \(this.m_buttonPixels) px per unit where the menu has \(menuPixels): the measure is not in the menu window's pixels";
        return false;
      };
    };
    this.m_frameMiddle = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    this.m_frameSpan = Vector2(wide, high);
    return true;
  }

  private func Sized() -> Void {
    let at: RectF = GetScreenPosition(this.m_box);
    let wide: Float = at.Right - at.Left;
    let high: Float = at.Bottom - at.Top;
    if AbsF(wide - this.m_sizeShown.X) <= 0.01 * this.m_sizeShown.X && AbsF(high - this.m_sizeShown.Y) <= 0.01 * this.m_sizeShown.Y {
      this.m_state = 1;
      this.m_tries = 0;
      this.Place();
      return;
    };
    this.m_tries += 1;
    if this.m_tries >= 6 {
      let size: Vector2 = this.m_box.GetSize();
      PWVRLog(s"PWS-02 the box's new size \(size.X) x \(size.Y) units does not show in the measurement after 6 looks (\(wide) x \(high) px, expected \(this.m_sizeShown.X) x \(this.m_sizeShown.Y)): the box keeps the mod's size, on the frame's middle");
      this.SizeBack("the measurement does not show the new size");
      this.m_state = 1;
      this.m_tries = 0;
    };
  }

  private func Check() -> Void {
    let box: wref<inkWidget> = this.m_box;
    let at: RectF = GetScreenPosition(box);
    let wide: Float = at.Right - at.Left;
    let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    let off: Vector2 = Vector2(this.m_wantMiddle.X - middle.X, this.m_wantMiddle.Y - middle.Y);
    let scale: Vector2 = box.GetScale();
    let numbers: String = s"menu window \(this.m_menuWindow.X) x \(this.m_menuWindow.Y), popup window \(this.m_ownWindow.X) x \(this.m_ownWindow.Y); the box was \(this.m_firstWide) px wide with its middle at \(this.m_firstMiddle.X), \(this.m_firstMiddle.Y); it is \(wide) px wide with its middle at \(middle.X), \(middle.Y), asked \(this.m_wantWide) px at \(this.m_wantMiddle.X), \(this.m_wantMiddle.Y); scale \(scale.X), moved \(this.m_move.X), \(this.m_move.Y) units, \(this.m_corrections) corrections";
    if wide >= 1.0 && AbsF(off.X) <= 3.0 && AbsF(off.Y) <= 3.0 && AbsF(this.m_wantWide - wide) <= 0.01 * this.m_wantWide {
      this.Fitted(s"PWS-01 box fitted\(this.m_side ? " (kept left of the popups' own right edge)" : ""): \(numbers)");
      return;
    };
    let seen: Bool = wide >= 1.0 && (AbsF(middle.X - this.m_firstMiddle.X) > 1.0 || AbsF(middle.Y - this.m_firstMiddle.Y) > 1.0 || AbsF(wide - this.m_firstWide) > 1.0);
    if !seen {
      this.m_tries += 1;
      if this.m_tries >= 6 {
        this.Fitted(s"PWS-01 box scaled and moved, and the measurement does not show it: \(numbers)");
      };
      return;
    };
    if this.m_corrections >= 3 {
      this.Fitted(s"PWS-01 box scaled and moved, not exactly where asked after 3 corrections: \(numbers)");
      return;
    };
    this.m_corrections += 1;
    this.m_tries = 0;
    if AbsF(this.m_wantWide - wide) > 0.01 * this.m_wantWide {
      let again: Float = this.m_wantWide / wide;
      if again > 0.25 && again < 4.0 {
        box.SetScale(Vector2(scale.X * again, scale.Y * again));
      };
    };
    let perX: Float = this.m_parentPixels;
    let perY: Float = this.m_parentPixels;
    let toldX: Float = this.m_move.X - this.m_wasMove.X;
    let toldY: Float = this.m_move.Y - this.m_wasMove.Y;
    if AbsF(toldX) > 10.0 {
      let gotX: Float = (middle.X - this.m_firstMiddle.X) / toldX;
      if gotX > 0.05 && gotX < 20.0 {
        perX = gotX;
        perY = gotX;
      };
    };
    if AbsF(toldY) > 10.0 {
      let gotY: Float = (middle.Y - this.m_firstMiddle.Y) / toldY;
      if gotY > 0.05 && gotY < 20.0 {
        perY = gotY;
      };
    };
    this.m_move = Vector2(this.m_move.X + off.X / perX, this.m_move.Y + off.Y / perY);
    box.SetTranslation(this.m_move);
  }

  private func Where() -> Void {
    let at: RectF = GetScreenPosition(this.m_box);
    if this.m_sideLog {
      this.m_sideLog = false;
      PWVRLog(s"PWS-02 the box moved left of the popups' own right edge: it was at \(this.m_sideFromA.X)..\(this.m_sideFromB.X) x \(this.m_sideFromA.Y)..\(this.m_sideFromB.Y) px, it is at \(at.Left)..\(at.Right) x \(at.Top)..\(at.Bottom) px");
    };
    if this.m_frame && !this.m_frameLogged {
      this.m_frameLogged = true;
      PWVRLog(s"PWS-02 the box is at \(at.Left)..\(at.Right) x \(at.Top)..\(at.Bottom) px; the frame at \(this.m_frameMiddle.X - this.m_frameSpan.X * 0.5)..\(this.m_frameMiddle.X + this.m_frameSpan.X * 0.5) x \(this.m_frameMiddle.Y - this.m_frameSpan.Y * 0.5)..\(this.m_frameMiddle.Y + this.m_frameSpan.Y * 0.5) px");
    };
  }

  private func Fitted(line: String) -> Void {
    this.m_state = 3;
    PWVRLog(line);
    this.Listen();
  }

  private func Listen() -> Void {
    if this.m_listening || this.m_side || this.m_pointerRight || !IsDefined(this.m_popups) {
      return;
    };
    this.m_popups.RegisterToGlobalInputCallback(n"OnPostOnRelease", this, n"OnPWVRRelease");
    this.m_listening = true;
  }

  private func Unlisten() -> Void {
    if this.m_listening && IsDefined(this.m_popups) {
      this.m_popups.UnregisterFromGlobalInputCallback(n"OnPostOnRelease", this, n"OnPWVRRelease");
    };
    this.m_listening = false;
  }

  protected cb func OnPWVRRelease(evt: ref<inkPointerEvent>) -> Bool {
    this.m_releases += 1;
    if this.m_state != 3 || this.m_side || this.m_pointerRight || !IsDefined(this.m_box) || !IsDefined(evt) {
      return false;
    };
    if !evt.IsAction(n"mouse_left") && !evt.IsAction(n"click") {
      return false;
    };
    let edge: Float = this.m_ownWindow.X;
    let target: wref<inkWidget> = evt.GetTarget();
    this.ClickLine(evt.GetScreenSpacePosition(), target, edge);
    if IsDefined(target) && PWVRInside(target, this.m_box) {
      let hit: RectF = GetScreenPosition(target);
      if (hit.Left + hit.Right) * 0.5 > edge {
        this.m_pointerRight = true;
        PWVRLog(s"PWS-01 the pointer is taken right of the popups' own picture: a click reached \(NameToString(target.GetName())) at \(hit.Left)..\(hit.Right) px, right of \(edge)");
      };
      return false;
    };
    let point: Vector2 = evt.GetScreenSpacePosition();
    if point.X <= edge || !PWVRTakesPointerAt(this.m_box, point, 0) {
      return false;
    };
    if this.m_lostClicks > 0 && this.m_looks - this.m_lostAtLook < 6 {
      return false;
    };
    this.m_lostClicks += 1;
    this.m_lostAtLook = this.m_looks;
    PWVRLog(s"PWS-01 a click at \(point.X), \(point.Y) px on a part of the box that takes the pointer, right of the popups' own picture (\(edge) px), reached nothing of the box (\(this.m_lostClicks) of 2)");
    if this.m_lostClicks >= 2 {
      this.m_side = true;
      this.m_wantMiddle.X = PWVRMiddle(this.m_menuWindow, this.m_ownWindow, this.m_wantWide, true);
      this.m_state = 2;
      this.m_tries = 0;
      this.m_corrections = 0;
      PWVRLog(s"PWS-01 the pointer is not taken right of the popups' own picture: the box moves left of that line, its middle to \(this.m_wantMiddle.X) px, for this session");
      let from: RectF = GetScreenPosition(this.m_box);
      this.m_sideFromA = Vector2(from.Left, from.Top);
      this.m_sideFromB = Vector2(from.Right, from.Bottom);
      this.m_sideLog = true;
    };
    return false;
  }

  private func ClickLine(point: Vector2, target: wref<inkWidget>, edge: Float) -> Void {
    this.m_clicks += 1;
    if this.m_clickLines >= 20 {
      return;
    };
    this.m_clickLines += 1;
    let reached: String = "nothing";
    if IsDefined(target) {
      let hit: RectF = GetScreenPosition(target);
      reached = s"\(NameToString(target.GetName())) at \(hit.Left)..\(hit.Right) x \(hit.Top)..\(hit.Bottom) px, ";
      if PWVRInside(target, this.m_box) {
        reached = reached + "a part of the box";
      } else {
        reached = reached + "not a part of the box";
      };
    };
    let side: String = "left";
    if point.X > edge {
      side = "right";
    };
    let part: String = "is not";
    if PWVRTakesPointerAt(this.m_box, point, 0) {
      part = "is";
    };
    PWVRLog(s"PWS-02 click \(this.m_clickLines) of 20 at \(point.X), \(point.Y) px, \(side) of the popups' own right edge (\(edge) px): it reached \(reached); a part of the box that takes the pointer \(part) drawn there");
  }

  private func GiveBack(why: String) -> Void {
    if IsDefined(this.m_box) && (this.m_state == 2 || this.m_state == 3) {
      this.m_box.SetScale(this.m_wasScale);
      this.m_box.SetTranslation(this.m_wasMove);
      this.m_box.SetRenderTransformPivot(this.m_wasPivot);
      PWVRLog(s"PWS-01 box back as the mod made it (\(why)): scale \(this.m_wasScale.X), moved \(this.m_wasMove.X), \(this.m_wasMove.Y) units");
    };
    this.SizeBack(why);
  }

  private func SizeBack(why: String) -> Void {
    if this.m_sized && IsDefined(this.m_box) {
      this.m_box.SetSize(this.m_wasSize);
      PWVRLog(s"PWS-02 box's size back as the mod made it (\(why)): \(this.m_wasSize.X) x \(this.m_wasSize.Y) units");
    };
    this.m_sized = false;
  }

  private func Forget() -> Void {
    this.Unlisten();
    this.m_box = null;
    this.m_state = 0;
    this.m_tries = 0;
    this.m_corrections = 0;
    this.m_frameAsked = false;
    this.m_frame = false;
    this.m_frameLogged = false;
    this.m_sized = false;
    this.m_sideLog = false;
  }
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
@wrapMethod(CraftingMainGameController)
protected cb func OnInitialize() -> Bool {
  let result: Bool = wrappedMethod();
  let fit: ref<PWVRFit> = PWVRFit.Get();
  if IsDefined(fit) {
    fit.MenuOpened(this);
  };
  return result;
}

@if(ModuleExists("Codeware") && ModuleExists("PreemCrafting.PreemUI"))
@wrapMethod(CraftingMainGameController)
protected cb func OnUninitialize() -> Bool {
  let result: Bool = wrappedMethod();
  let fit: ref<PWVRFit> = PWVRFit.Get();
  if IsDefined(fit) {
    fit.MenuClosing(this);
  };
  return result;
}
