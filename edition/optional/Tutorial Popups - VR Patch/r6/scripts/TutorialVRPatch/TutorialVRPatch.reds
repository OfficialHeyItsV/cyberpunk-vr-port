module TutorialVRPatch

@if(ModuleExists("Codeware"))
public func TUVRLog(text: String) -> Void {
  if !TUVRDebugOn() {
    return;
  }
  ModLog(n"TutorialVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func TUVRDebugOn() -> Bool {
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
public func TUVRYes(value: Bool) -> String {
  return value ? "yes" : "no";
}

@if(ModuleExists("Codeware"))
public func TUVRWindowSize(widget: wref<inkWidget>) -> Vector2 {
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
public func TUVRShown(widget: wref<inkWidget>) -> Bool {
  let at: wref<inkWidget> = widget;
  let steps: Int32 = 0;
  while IsDefined(at) && steps < 64 {
    if at.IsA(n"inkVirtualWindow") {
      return true;
    };
    if !at.IsVisible() {
      return false;
    };
    at = at.GetParentWidget();
    steps += 1;
  };
  return false;
}

@if(ModuleExists("Codeware"))
public func TUVRInMenu() -> Bool {
  let boards: ref<BlackboardSystem> = GameInstance.GetBlackboardSystem(GetGameInstance());
  if !IsDefined(boards) {
    return false;
  };
  let board: ref<IBlackboard> = boards.Get(GetAllBlackboardDefs().UI_System);
  if !IsDefined(board) {
    return false;
  };
  return board.GetBool(GetAllBlackboardDefs().UI_System.IsInMenu);
}

@if(ModuleExists("Codeware"))
public func TUVRMenuWindow() -> Vector2 {
  let ink: ref<inkSystem> = GameInstance.GetInkSystem();
  if IsDefined(ink) {
    let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkMenuLayer");
    if IsDefined(layer) {
      let window: wref<inkVirtualWindow> = layer.GetVirtualWindow();
      if IsDefined(window) {
        return window.GetSize();
      };
    };
  };
  return Vector2(0.0, 0.0);
}

@if(ModuleExists("Codeware"))
public func TUVRSettingsText() -> String {
  let boards: ref<BlackboardSystem> = GameInstance.GetBlackboardSystem(GetGameInstance());
  if !IsDefined(boards) {
    return "not read";
  };
  let board: ref<IBlackboard> = boards.Get(GetAllBlackboardDefs().UIGameData);
  if !IsDefined(board) {
    return "not read";
  };
  let value: Variant = board.GetVariant(GetAllBlackboardDefs().UIGameData.Popup_Settings);
  if !IsNameValid(VariantTypeName(value)) {
    return "none";
  };
  let settings: PopupSettings = FromVariant<PopupSettings>(value);
  return s"fullscreen \(TUVRYes(settings.fullscreen)), hideInMenu \(TUVRYes(settings.hideInMenu)), position \(EnumInt(settings.position))";
}

@if(ModuleExists("Codeware"))
public func TUVRAbout(data: wref<TutorialPopupData>) -> String {
  let text: String = "no data";
  if IsDefined(data) {
    let title: String = data.title;
    if StrLen(title) > 60 {
      title = StrLeft(title, 60) + "...";
    };
    text = s"title '\(title)', isModal \(TUVRYes(data.isModal)), position \(EnumInt(data.position)), closeAtInput \(TUVRYes(data.closeAtInput)), pauseGame \(TUVRYes(data.pauseGame))";
  };
  return text + "; on the blackboard now: " + TUVRSettingsText();
}

@if(ModuleExists("Codeware"))
public func TUVROnScreen(at: RectF) -> Bool {
  return at.Right - at.Left >= 1.0 && at.Bottom - at.Top >= 1.0;
}

@if(ModuleExists("Codeware"))
public func TUVRRectText(at: RectF) -> String {
  if !TUVROnScreen(at) {
    return "not on screen";
  };
  return s"\(RoundF(at.Left))..\(RoundF(at.Right)) x \(RoundF(at.Top))..\(RoundF(at.Bottom)) px";
}

@if(ModuleExists("Codeware"))
public func TUVRBoxText(at: RectF, own: Vector2) -> String {
  if !TUVROnScreen(at) {
    return "not on screen";
  };
  let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
  return s"\(TUVRRectText(at)) (\(at.Right - at.Left) x \(at.Bottom - at.Top)), its middle \(middle.X - own.X * 0.5), \(middle.Y - own.Y * 0.5) px from the popup window's middle";
}

@if(ModuleExists("Codeware"))
public class TUVRLook extends DelayCallback {
  public let watch: ref<TUVRWatch>;

  public func Call() -> Void {
    if IsDefined(this.watch) {
      this.watch.Look();
    };
  }
}

@if(ModuleExists("Codeware"))
public class TUVRWatch {
  private let m_controller: wref<inkGameController>;
  private let m_panel: wref<inkWidget>;
  private let m_number: Int32;
  private let m_about: String;
  private let m_ended: Bool;
  private let m_looks: Int32;
  private let m_state: Int32;
  private let m_tries: Int32;
  private let m_corrections: Int32;
  private let m_late: Int32;
  private let m_exact: Bool;
  private let m_noWindow: Int32;
  private let m_logged: Bool;
  private let m_menuWindow: Vector2;
  private let m_ownWindow: Vector2;
  private let m_inMenu: Bool;
  private let m_box: wref<inkWidget>;
  private let m_boxIsPicture: Bool;
  private let m_seen: RectF;
  private let m_root: RectF;
  private let m_rootSize: Vector2;
  private let m_rootMeasured: Bool;
  private let m_first: RectF;
  private let m_wasScale: Vector2;
  private let m_wasMove: Vector2;
  private let m_want: Vector2;
  private let m_wantWide: Float;
  private let m_menuPixels: Float;
  private let m_parentPixels: Float;
  private let m_parentHow: String;
  private let m_smaller: String;
  private let m_overTop: Float;
  private let m_overBottom: Float;
  private let m_factor: Float;
  private let m_move: Vector2;
  private let m_lastMiddle: Vector2;
  private let m_lastWide: Float;
  private let m_lastTold: Vector2;
  private let m_lastPure: Bool;
  private let m_perX: Float;
  private let m_perY: Float;

  public func Setup(controller: wref<inkGameController>, panel: wref<inkWidget>, number: Int32, about: String) -> Void {
    this.m_controller = controller;
    this.m_panel = panel;
    this.m_number = number;
    this.m_about = about;
    this.m_factor = 1.0;
  }

  public func IsFor(controller: wref<inkGameController>) -> Bool {
    return IsDefined(this.m_controller) && Equals(this.m_controller, controller);
  }

  public func Gone() -> Bool {
    return this.m_ended || !IsDefined(this.m_controller) || !IsDefined(this.m_panel);
  }

  public func Start() -> Void {
    this.Queue(0.01);
  }

  private func Queue(seconds: Float) -> Void {
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if !IsDefined(delay) {
      this.End("no delay system");
      return;
    };
    let look: ref<TUVRLook> = new TUVRLook();
    look.watch = this;
    delay.DelayCallback(look, seconds, false);
  }

  public func Look() -> Void {
    if this.m_ended {
      return;
    };
    if !IsDefined(this.m_controller) || !IsDefined(this.m_panel) {
      this.m_state = 0;
      this.Closed();
      return;
    };
    this.m_looks += 1;
    let soon: Bool = this.Step();
    if this.m_ended {
      return;
    };
    this.Queue(soon ? 0.01 : 0.05);
  }

  private func Step() -> Bool {
    let shown: Bool = TUVRShown(this.m_panel);
    let inMenu: Bool = TUVRInMenu();
    let own: Vector2 = TUVRWindowSize(this.m_panel);
    let menu: Vector2 = TUVRMenuWindow();
    let sized: Bool = menu.X >= 100.0 && menu.Y >= 100.0 && own.X >= 100.0 && own.Y >= 100.0;
    let differ: Bool = sized && (AbsF(menu.X - own.X) > 2.0 || AbsF(menu.Y - own.Y) > 2.0);
    this.m_menuWindow = menu;
    this.m_ownWindow = own;
    this.m_inMenu = inMenu;
    if shown && inMenu && differ {
      this.m_noWindow = 0;
      if this.m_state == 0 {
        return this.Place();
      };
      if this.m_state == 1 {
        this.Check();
      } else {
        if this.m_state == 2 {
          this.Keep();
        };
      };
      return false;
    };
    let why: String = "no menu";
    if !shown {
      why = "it is hidden";
    } else {
      if inMenu && !sized {
        why = "no window size";
      } else {
        if inMenu {
          why = "the menu and the popups have the same window";
        };
      };
    };
    if this.m_state == 1 || this.m_state == 2 {
      this.GiveBack(why);
    };
    this.m_state = 0;
    this.m_tries = 0;
    this.m_corrections = 0;
    this.m_late = 0;
    if shown && inMenu {
      let fit: ref<TUVRFit> = TUVRFit.Get();
      if sized {
        this.m_noWindow = 0;
        if IsDefined(fit) {
          fit.SameWindow(menu);
        };
      } else {
        this.m_noWindow += 1;
        if this.m_noWindow < 40 {
          return true;
        };
        if IsDefined(fit) {
          fit.NoWindow(menu, own);
        };
      };
    } else {
      this.m_noWindow = 0;
    };
    if !this.m_logged {
      let at: RectF = this.Measure();
      if !TUVROnScreen(at) && this.m_looks < 40 {
        return true;
      };
      this.Lines(s"left as it is: \(why)", at);
    };
    return false;
  }

  private func FindPicture() -> wref<inkWidget> {
    let panel: wref<inkCompoundWidget> = this.m_panel as inkCompoundWidget;
    if !IsDefined(panel) {
      return null;
    };
    let container: wref<inkCompoundWidget> = panel.GetWidgetByPathName(n"container") as inkCompoundWidget;
    if !IsDefined(container) {
      return null;
    };
    let wrapper: wref<inkCompoundWidget> = container.GetWidgetByPathName(n"background_wrapper") as inkCompoundWidget;
    if IsDefined(wrapper) {
      let count: Int32 = wrapper.GetNumChildren();
      let i: Int32 = 0;
      while i < count && i < 16 {
        let part: wref<inkWidget> = wrapper.GetWidgetByIndex(i);
        if IsDefined(part as inkImage) && part.IsVisible() {
          return part;
        };
        i += 1;
      };
      return null;
    };
    let background: wref<inkWidget> = container.GetWidgetByPathName(n"background");
    if IsDefined(background as inkImage) && background.IsVisible() {
      return background;
    };
    return null;
  }

  private func Measure() -> RectF {
    let picture: wref<inkWidget> = this.FindPicture();
    if IsDefined(picture) {
      let at: RectF = GetScreenPosition(picture);
      if TUVROnScreen(at) {
        this.m_box = picture;
        this.m_boxIsPicture = true;
        return at;
      };
    };
    this.m_box = this.m_panel;
    this.m_boxIsPicture = false;
    return GetScreenPosition(this.m_panel);
  }

  private func MeasureRoot() -> Void {
    this.m_rootMeasured = false;
    if !IsDefined(this.m_controller) {
      return;
    };
    let root: wref<inkWidget> = this.m_controller.GetRootWidget();
    if !IsDefined(root) {
      return;
    };
    this.m_rootSize = root.GetSize();
    this.m_root = GetScreenPosition(root);
    this.m_rootMeasured = this.m_rootSize.X >= 1.0 && TUVROnScreen(this.m_root);
  }

  private func FixedPoint(middle: Vector2) -> Vector2 {
    let whole: RectF = GetScreenPosition(this.m_panel);
    if !TUVROnScreen(whole) {
      return middle;
    };
    let pivot: Vector2 = this.m_panel.GetRenderTransformPivot();
    return Vector2(whole.Left + pivot.X * (whole.Right - whole.Left), whole.Top + pivot.Y * (whole.Bottom - whole.Top));
  }

  private func Place() -> Bool {
    let panel: wref<inkWidget> = this.m_panel;
    let menu: Vector2 = this.m_menuWindow;
    let own: Vector2 = this.m_ownWindow;
    let at: RectF = this.Measure();
    if !TUVROnScreen(at) {
      this.m_tries += 1;
      if this.m_tries > 40 {
        this.m_state = 3;
        this.Lines("left as it is: not on screen within 40 looks over the menu", at);
        return false;
      };
      return true;
    };
    let settled: Bool = AbsF(at.Left - this.m_seen.Left) <= 1.0 && AbsF(at.Right - this.m_seen.Right) <= 1.0
      && AbsF(at.Top - this.m_seen.Top) <= 1.0 && AbsF(at.Bottom - this.m_seen.Bottom) <= 1.0;
    this.m_seen = at;
    if !settled && this.m_tries <= 40 {
      this.m_tries += 1;
      return true;
    };
    let wide: Float = at.Right - at.Left;
    let high: Float = at.Bottom - at.Top;
    let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    let wasScale: Vector2 = panel.GetScale();
    let wasMove: Vector2 = panel.GetTranslation();
    if middle.X < 0.0 || middle.X > own.X || middle.Y < 0.0 || middle.Y > own.Y {
      this.m_state = 3;
      this.Lines("left as it is: its box is measured outside the popups' window", at);
      return false;
    };
    let menuPixels: Float = MinF(menu.X / 3840.0, menu.Y / 2160.0);
    let parentPixels: Float = MinF(own.X / 3840.0, own.Y / 2160.0);
    this.m_parentHow = "from the popups' window, the root not measured";
    this.MeasureRoot();
    if this.m_rootMeasured {
      let measured: Float = (this.m_root.Right - this.m_root.Left) / this.m_rootSize.X;
      if AbsF(measured - parentPixels) > 0.1 * parentPixels {
        this.m_state = 3;
        this.Lines(s"left as it is: the popup's root measures \(measured) px per unit where its window gives \(parentPixels)", at);
        return false;
      };
      parentPixels = measured;
      this.m_parentHow = "measured on the popup's root";
    };
    let factor: Float = menuPixels / parentPixels;
    this.m_smaller = "";
    if wide * factor > own.X {
      factor = own.X / wide;
      this.m_smaller = ", made smaller to be as wide as the popups' window";
    };
    let overTop: Float = 0.0;
    let overBottom: Float = 0.0;
    if this.m_rootMeasured {
      overTop = MaxF(0.0, this.m_root.Top - at.Top);
      overBottom = MaxF(0.0, at.Bottom - this.m_root.Bottom);
    };
    let inner: Float = high - overTop - overBottom;
    if inner >= 1.0 && inner * factor > own.Y + 2.0 {
      factor = own.Y / inner;
      this.m_smaller = ", made smaller to be as high as the popups' window";
    };
    if wasScale.X < 0.01 || wasScale.Y < 0.01 || factor < 0.25 || factor > 4.0 {
      this.m_state = 3;
      this.Lines(s"left as it is: its sizes are not what this was made for (factor \(factor))", at);
      return false;
    };
    let wantWide: Float = wide * factor;
    let wantHigh: Float = high * factor;
    let want: Vector2;
    want.X = MaxF(MinF(menu.X * 0.5, own.X - wantWide * 0.5), wantWide * 0.5);
    want.Y = menu.Y * 0.5 + (middle.Y - own.Y * 0.5) * factor;
    this.m_overTop = overTop * factor + 1.0;
    this.m_overBottom = overBottom * factor + 1.0;
    let least: Float = wantHigh * 0.5 - this.m_overTop;
    let most: Float = own.Y - wantHigh * 0.5 + this.m_overBottom;
    if least <= most {
      want.Y = MaxF(MinF(want.Y, most), least);
    } else {
      want.Y = own.Y * 0.5;
    };
    let fixed: Vector2 = this.FixedPoint(middle);
    let scaled: Vector2 = Vector2(fixed.X + (middle.X - fixed.X) * factor, fixed.Y + (middle.Y - fixed.Y) * factor);
    let move: Vector2 = Vector2((want.X - scaled.X) / parentPixels, (want.Y - scaled.Y) / parentPixels);
    this.m_first = at;
    this.m_wasScale = wasScale;
    this.m_wasMove = wasMove;
    this.m_want = want;
    this.m_wantWide = wantWide;
    this.m_menuPixels = menuPixels;
    this.m_parentPixels = parentPixels;
    panel.SetScale(Vector2(wasScale.X * factor, wasScale.Y * factor));
    panel.SetTranslation(Vector2(wasMove.X + move.X, wasMove.Y + move.Y));
    this.m_factor = factor;
    this.m_move = move;
    this.m_state = 1;
    this.m_tries = 0;
    this.m_corrections = 0;
    this.m_late = 0;
    this.m_lastMiddle = middle;
    this.m_lastWide = wide;
    this.m_lastTold = move;
    this.m_lastPure = false;
    this.m_perX = parentPixels;
    this.m_perY = parentPixels;
    return false;
  }

  private func Check() -> Void {
    let panel: wref<inkWidget> = this.m_panel;
    if !IsDefined(this.m_box) {
      this.Fitted("set by the worked numbers (its box cannot be measured again)", false);
      return;
    };
    let at: RectF = GetScreenPosition(this.m_box);
    let wide: Float = at.Right - at.Left;
    let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    let off: Vector2 = Vector2(this.m_want.X - middle.X, this.m_want.Y - middle.Y);
    let wideOff: Bool = AbsF(this.m_wantWide - wide) > 0.01 * this.m_wantWide;
    if wide >= 1.0 && AbsF(off.X) <= 3.0 && AbsF(off.Y) <= 3.0 && !wideOff {
      this.Fitted("fitted to the menu", true);
      return;
    };
    let seen: Bool = wide >= 1.0 && (AbsF(middle.X - this.m_lastMiddle.X) > 1.0 || AbsF(middle.Y - this.m_lastMiddle.Y) > 1.0 || AbsF(wide - this.m_lastWide) > 1.0);
    if !seen {
      this.m_tries += 1;
      if this.m_tries >= 6 {
        this.Fitted("set by the worked numbers (the measurement does not show the change)", false);
      };
      return;
    };
    if this.m_corrections >= 3 {
      this.Fitted("set, not exactly where asked after 3 corrections", false);
      return;
    };
    if this.m_lastPure {
      if AbsF(this.m_lastTold.X) > 10.0 {
        let gotX: Float = (middle.X - this.m_lastMiddle.X) / this.m_lastTold.X;
        if gotX > 0.05 && gotX < 20.0 {
          this.m_perX = gotX;
        };
      };
      if AbsF(this.m_lastTold.Y) > 10.0 {
        let gotY: Float = (middle.Y - this.m_lastMiddle.Y) / this.m_lastTold.Y;
        if gotY > 0.05 && gotY < 20.0 {
          this.m_perY = gotY;
        };
      };
    };
    let now: Vector2 = middle;
    let pure: Bool = true;
    if wideOff {
      let again: Float = this.m_wantWide / wide;
      if again < 0.5 || again > 2.0 {
        this.Fitted("set, not at the width asked for", false);
        return;
      };
      let fixed: Vector2 = this.FixedPoint(middle);
      now = Vector2(fixed.X + (middle.X - fixed.X) * again, fixed.Y + (middle.Y - fixed.Y) * again);
      let scale: Vector2 = panel.GetScale();
      panel.SetScale(Vector2(scale.X * again, scale.Y * again));
      this.m_factor = this.m_factor * again;
      pure = false;
    };
    this.m_corrections += 1;
    this.m_tries = 0;
    this.Nudge(Vector2((this.m_want.X - now.X) / this.m_perX, (this.m_want.Y - now.Y) / this.m_perY));
    this.m_lastMiddle = middle;
    this.m_lastWide = wide;
    this.m_lastPure = pure;
  }

  private func Nudge(told: Vector2) -> Void {
    let move: Vector2 = this.m_panel.GetTranslation();
    this.m_panel.SetTranslation(Vector2(move.X + told.X, move.Y + told.Y));
    this.m_move = Vector2(this.m_move.X + told.X, this.m_move.Y + told.Y);
    this.m_lastTold = told;
  }

  private func Fitted(verdict: String, exact: Bool) -> Void {
    this.m_state = 2;
    this.m_exact = exact;
    this.m_logged = true;
    let at: RectF;
    if IsDefined(this.m_box) {
      at = GetScreenPosition(this.m_box);
    };
    let scale: Vector2 = this.m_panel.GetScale();
    let move: Vector2 = this.m_panel.GetTranslation();
    TUVRLog(this.Head(verdict));
    TUVRLog(s"TUT-01 tutorial \(this.m_number) before: panel scale \(this.m_wasScale.X) x \(this.m_wasScale.Y), translation \(this.m_wasMove.X), \(this.m_wasMove.Y) units; box (\(this.BoxName())) \(TUVRBoxText(this.m_first, this.m_ownWindow)); the popup's root \(this.RootText())");
    TUVRLog(s"TUT-01 tutorial \(this.m_number) asked: factor \(this.m_factor)\(this.m_smaller) (menu \(this.m_menuPixels) px per unit, the panel's parent \(this.m_parentPixels) \(this.m_parentHow)); the box \(this.m_wantWide) px wide with its middle at \(this.m_want.X), \(this.m_want.Y)");
    TUVRLog(s"TUT-01 tutorial \(this.m_number) after: box \(TUVRBoxText(at, this.m_ownWindow)); panel scale \(scale.X) x \(scale.Y), translation \(move.X), \(move.Y) units, of which this script's \(this.m_move.X), \(this.m_move.Y); \(this.m_corrections) corrections");
  }

  private func Keep() -> Void {
    if !this.m_exact || this.m_late >= 3 || !IsDefined(this.m_box) {
      return;
    };
    let at: RectF = GetScreenPosition(this.m_box);
    if !TUVROnScreen(at) {
      return;
    };
    let wide: Float = at.Right - at.Left;
    let high: Float = at.Bottom - at.Top;
    let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
    let want: Vector2 = middle;
    want.X = MaxF(MinF(this.m_menuWindow.X * 0.5, this.m_ownWindow.X - wide * 0.5), wide * 0.5);
    let least: Float = high * 0.5 - this.m_overTop;
    let most: Float = this.m_ownWindow.Y - high * 0.5 + this.m_overBottom;
    if least <= most {
      want.Y = MaxF(MinF(middle.Y, most), least);
    };
    if AbsF(want.X - middle.X) <= 3.0 && AbsF(want.Y - middle.Y) <= 3.0 {
      return;
    };
    this.m_late += 1;
    this.Nudge(Vector2((want.X - middle.X) / this.m_perX, (want.Y - middle.Y) / this.m_perY));
    TUVRLog(s"TUT-01 tutorial \(this.m_number) put right later (\(this.m_late) of 3): its box was \(TUVRBoxText(at, this.m_ownWindow)); its middle is moved to \(want.X), \(want.Y) by \(this.m_lastTold.X), \(this.m_lastTold.Y) units");
  }

  private func GiveBack(why: String) -> Void {
    if (this.m_state == 1 || this.m_state == 2) && IsDefined(this.m_panel) && this.m_factor > 0.01 {
      let scale: Vector2 = this.m_panel.GetScale();
      let move: Vector2 = this.m_panel.GetTranslation();
      this.m_panel.SetScale(Vector2(scale.X / this.m_factor, scale.Y / this.m_factor));
      this.m_panel.SetTranslation(Vector2(move.X - this.m_move.X, move.Y - this.m_move.Y));
      TUVRLog(s"TUT-01 tutorial \(this.m_number) given back (\(why)): scale divided by \(this.m_factor), translation minus \(this.m_move.X), \(this.m_move.Y) units; panel scale now \(scale.X / this.m_factor) x \(scale.Y / this.m_factor), translation \(move.X - this.m_move.X), \(move.Y - this.m_move.Y) units");
    };
    this.m_state = 0;
    this.m_exact = false;
    this.m_factor = 1.0;
    this.m_move = Vector2(0.0, 0.0);
  }

  public func End(why: String) -> Void {
    if this.m_ended {
      return;
    };
    this.GiveBack(why);
    this.m_ended = true;
    if !this.m_logged {
      let at: RectF;
      this.Lines(s"left as it is: \(why)", at);
    };
  }

  public func Closed() -> Void {
    if this.m_ended {
      return;
    };
    this.m_ended = true;
    if !this.m_logged {
      let at: RectF;
      this.Lines("left as it is: it closed before it was on screen", at);
    };
  }

  private func BoxName() -> String {
    return this.m_boxIsPicture ? "its background picture" : "the panel's own rectangle";
  }

  private func RootText() -> String {
    if !this.m_rootMeasured {
      return "not measured";
    };
    return s"\(this.m_rootSize.X) x \(this.m_rootSize.Y) units at \(TUVRRectText(this.m_root))";
  }

  private func Head(verdict: String) -> String {
    let name: String = "gone";
    if IsDefined(this.m_panel) {
      name = NameToString(this.m_panel.GetName());
    };
    return s"TUT-01 tutorial \(this.m_number) \(verdict): \(this.m_about); panel \(name); in a menu: \(TUVRYes(this.m_inMenu)); menu window \(RoundF(this.m_menuWindow.X)) x \(RoundF(this.m_menuWindow.Y)), popup window \(RoundF(this.m_ownWindow.X)) x \(RoundF(this.m_ownWindow.Y))";
  }

  private func Lines(verdict: String, at: RectF) -> Void {
    this.m_logged = true;
    TUVRLog(this.Head(verdict));
    if !IsDefined(this.m_panel) {
      return;
    };
    this.MeasureRoot();
    let scale: Vector2 = this.m_panel.GetScale();
    let move: Vector2 = this.m_panel.GetTranslation();
    TUVRLog(s"TUT-01 tutorial \(this.m_number) as the game shows it: panel scale \(scale.X) x \(scale.Y), translation \(move.X), \(move.Y) units; box (\(this.BoxName())) \(TUVRBoxText(at, this.m_ownWindow)); the popup's root \(this.RootText())");
  }
}

@if(ModuleExists("Codeware"))
public class TUVRFit extends ScriptableSystem {
  private let m_watches: array<ref<TUVRWatch>>;
  private let m_count: Int32;
  private let m_sameLogged: Bool;
  private let m_noWindowLogged: Bool;

  public static func Get() -> ref<TUVRFit> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"TutorialVRPatch.TUVRFit") as TUVRFit;
  }

  public func Shown(controller: wref<inkGameController>, panel: wref<inkWidget>, about: String) -> Void {
    this.Drop(controller, false);
    this.m_count += 1;
    if !IsDefined(controller) || !IsDefined(panel) {
      TUVRLog(s"TUT-01 tutorial \(this.m_count) left as it is: the game showed none of its panels: \(about)");
      return;
    };
    let watch: ref<TUVRWatch> = new TUVRWatch();
    watch.Setup(controller, panel, this.m_count, about);
    ArrayPush(this.m_watches, watch);
    watch.Start();
  }

  public func Closing(controller: wref<inkGameController>) -> Void {
    this.Drop(controller, true);
  }

  private func Drop(controller: wref<inkGameController>, closing: Bool) -> Void {
    let i: Int32 = ArraySize(this.m_watches) - 1;
    while i >= 0 {
      let watch: ref<TUVRWatch> = this.m_watches[i];
      if !IsDefined(watch) {
        ArrayErase(this.m_watches, i);
      } else {
        if watch.IsFor(controller) {
          if closing {
            watch.Closed();
          } else {
            watch.End("the game set the popup up again");
          };
          ArrayErase(this.m_watches, i);
        } else {
          if watch.Gone() {
            watch.Closed();
            ArrayErase(this.m_watches, i);
          };
        };
      };
      i -= 1;
    };
  }

  public func SameWindow(menu: Vector2) -> Void {
    if !this.m_sameLogged {
      this.m_sameLogged = true;
      TUVRLog(s"TUT-01 nothing is set: the menu and the popups have the same window, \(menu.X) x \(menu.Y) (said once a session)");
    };
  }

  public func NoWindow(menu: Vector2, own: Vector2) -> Void {
    if !this.m_noWindowLogged {
      this.m_noWindowLogged = true;
      TUVRLog(s"TUT-01 nothing is set: no window size in 40 looks (menu \(menu.X) x \(menu.Y), popups \(own.X) x \(own.Y)) (said once a session)");
    };
  }
}

@if(ModuleExists("Codeware"))
@wrapMethod(TutorialPopupGameController)
private final func SetupView() -> Void {
  wrappedMethod();
  let fit: ref<TUVRFit> = TUVRFit.Get();
  if IsDefined(fit) {
    let panel: wref<inkWidget>;
    if inkWidgetRef.IsValid(this.m_targetPopup) && inkWidgetRef.IsVisible(this.m_targetPopup) {
      panel = inkWidgetRef.Get(this.m_targetPopup);
    };
    fit.Shown(this, panel, TUVRAbout(this.m_data));
  };
}

@if(ModuleExists("Codeware"))
@wrapMethod(TutorialPopupGameController)
protected cb func OnUninitialize() -> Bool {
  let result: Bool = wrappedMethod();
  let fit: ref<TUVRFit> = TUVRFit.Get();
  if IsDefined(fit) {
    fit.Closing(this);
  };
  return result;
}
