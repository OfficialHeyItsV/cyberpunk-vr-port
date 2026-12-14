module NightCityBankVRPatch

@if(ModuleExists("Codeware") && ModuleExists("BankDropBox"))
public func NCBVRLog(text: String) -> Void {
  if !NCBVRDebugOn() {
    return;
  }
  ModLog(n"NightCityBankVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func NCBVRDebugOn() -> Bool {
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

@if(ModuleExists("Codeware") && ModuleExists("BankDropBox"))
public func NCBVRWindowSize(widget: wref<inkWidget>) -> Vector2 {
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

@if(ModuleExists("Codeware") && ModuleExists("BankDropBox"))
public func NCBVRFindTerminal(gameCtrl: ref<inkGameController>) -> wref<inkCompoundWidget> {
  let slots: wref<inkCompoundWidget> = gameCtrl.GetChildWidgetByPath(n"NotificationsContainer") as inkCompoundWidget;
  if !IsDefined(slots) {
    return null;
  };
  let i: Int32 = Min(slots.GetNumChildren(), 64) - 1;
  while i >= 0 {
    let slot: wref<inkCompoundWidget> = slots.GetWidgetByIndex(i) as inkCompoundWidget;
    if IsDefined(slot) {
      let j: Int32 = Min(slot.GetNumChildren(), 64) - 1;
      while j >= 0 {
        let wrapper: wref<inkCompoundWidget> = slot.GetWidgetByIndex(j) as inkCompoundWidget;
        if IsDefined(wrapper) && Equals(wrapper.GetName(), n"BankDropBox.BDBTerminalPopup") {
          let root: wref<inkCompoundWidget> = wrapper.GetWidgetByPathName(n"Root") as inkCompoundWidget;
          if IsDefined(root) {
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

@if(ModuleExists("Codeware") && ModuleExists("BankDropBox"))
public func NCBVRTerminalBackdrop(gameCtrl: ref<inkGameController>) -> Void {
  if !IsDefined(gameCtrl) {
    return;
  };
  let root: wref<inkCompoundWidget> = NCBVRFindTerminal(gameCtrl);
  if !IsDefined(root) {
    return;
  };
  let rect: wref<inkWidget> = root.GetWidgetByPathName(n"bg_rect");
  if !IsDefined(rect) {
    return;
  };
  let was: Vector2 = rect.GetSize();
  if AbsF(was.X - 3840.0) > 1.0 || AbsF(was.Y - 2160.0) > 1.0 {
    return;
  };
  let window: Vector2 = NCBVRWindowSize(root);
  if window.X < 100.0 || window.Y < 100.0 {
    NCBVRLog(s"NCB-01 terminal background left alone: no window size (\(window.X) x \(window.Y))");
    return;
  };
  let high: Float = 3840.0 * window.Y / window.X;
  if high <= 2160.0 * 1.01 {
    NCBVRLog(s"NCB-01 terminal background left alone: its window, \(window.X) x \(window.Y), is not taller than 16:9");
    return;
  };
  let wide: Float = 3840.0 * 1.03;
  high = high * 1.03;
  rect.SetSize(Vector2(wide, high));
  let grow: Float = 1.0;
  let vignette: wref<inkWidget> = root.GetWidgetByPathName(n"vignette");
  if IsDefined(vignette) {
    let now: Vector2 = vignette.GetScale();
    if AbsF(now.X - 1.0) <= 0.01 && AbsF(now.Y - 1.0) <= 0.01 {
      grow = high / 2160.0;
      vignette.SetRenderTransformPivot(Vector2(0.5, 0.5));
      vignette.SetScale(Vector2(1.0, grow));
    };
  };
  let rootSize: Vector2 = root.GetSize();
  let rootScale: Vector2 = root.GetScale();
  NCBVRLog(s"NCB-01 terminal background widened: popup window \(window.X) x \(window.Y), rectangle \(was.X) x \(was.Y) to \(wide) x \(high), vignette height x \(grow), Codeware root \(rootSize.X) x \(rootSize.Y) scale \(rootScale.X) x \(rootScale.Y)");
}

@if(ModuleExists("Codeware") && ModuleExists("BankDropBox"))
@wrapMethod(PopupStateUtils)
public final static func SetBackgroundBlur(gameCtrl: ref<inkGameController>, enable: Bool) -> Void {
  wrappedMethod(gameCtrl, enable);
  if enable {
    NCBVRTerminalBackdrop(gameCtrl);
  };
}
