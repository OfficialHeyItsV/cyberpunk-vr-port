module TraumaTeamVRPatch

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRLog(text: String) -> Void {
  if !TTVRDebugOn() {
    return;
  }
  ModLog(n"TraumaTeamVRPatch", text);
}

@if(ModuleExists("Codeware"))
public func TTVRDebugOn() -> Bool {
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

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRSame(a: Vector2, b: Vector2) -> Bool {
  return AbsF(a.X - b.X) <= 0.01 * b.X && AbsF(a.Y - b.Y) <= 0.01 * b.Y;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRVideoSize(window: Vector2) -> Vector2 {
  if window.X * 9.0 <= window.Y * 16.0 {
    return Vector2(window.X, window.X * 9.0 / 16.0);
  };
  return Vector2(window.Y * 16.0 / 9.0, window.Y);
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRHudWindow() -> wref<inkVirtualWindow> {
  let ink: ref<inkSystem> = GameInstance.GetInkSystem();
  if !IsDefined(ink) {
    return null;
  };
  let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkHUDLayer");
  if !IsDefined(layer) {
    return null;
  };
  return layer.GetVirtualWindow();
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRVideoScale() -> Float {
  return 1.594;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRVideoDown() -> Float {
  return 0.045;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRCoverScale() -> Float {
  return 2.0;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRShape(window: Vector2) -> Float {
  if window.Y < 1.0 {
    return 0.0;
  };
  return window.X / window.Y;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVREyeCanvas(window: Vector2) -> Bool {
  let shape: Float = TTVRShape(window);
  return shape >= 0.85 && shape <= 1.15;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRMenuWindowText() -> String {
  let ink: ref<inkSystem> = GameInstance.GetInkSystem();
  if IsDefined(ink) {
    let layer: ref<inkLayerWrapper> = ink.GetLayer(n"inkMenuLayer");
    if IsDefined(layer) {
      let window: wref<inkVirtualWindow> = layer.GetVirtualWindow();
      if IsDefined(window) {
        let size: Vector2 = window.GetSize();
        return s"\(RoundF(size.X)) x \(RoundF(size.Y))";
      };
    };
  };
  return "not read";
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRRectText(at: RectF) -> String {
  if at.Right - at.Left < 1.0 || at.Bottom - at.Top < 1.0 {
    return "nothing";
  };
  return s"\(RoundF(at.Left))..\(RoundF(at.Right)) x \(RoundF(at.Top))..\(RoundF(at.Bottom)) px";
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public class TTVRLayer {
  public let name: CName;
  public let widget: wref<inkWidget>;
  public let isVideo: Bool;
  public let phase: Int32;
  public let tries: Int32;
  public let corrections: Int32;
  public let scale: Float;
  public let move: Vector2;
  public let box: Vector2;
  public let wantSize: Vector2;
  public let wantMiddle: Vector2;
  public let seen: RectF;
  public let hasLast: Bool;
  public let lastMove: Vector2;
  public let lastMiddle: Vector2;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public class TTVRState extends ScriptableSystem {
  private let m_layers: array<ref<TTVRLayer>>;

  public static func Get() -> ref<TTVRState> {
    let systems: ref<ScriptableSystemsContainer> = GameInstance.GetScriptableSystemsContainer(GetGameInstance());
    if !IsDefined(systems) {
      return null;
    };
    return systems.Get(n"TraumaTeamVRPatch.TTVRState") as TTVRState;
  }

  public func Of(widget: wref<inkWidget>) -> ref<TTVRLayer> {
    let found: ref<TTVRLayer>;
    let i: Int32 = ArraySize(this.m_layers) - 1;
    while i >= 0 {
      let layer: ref<TTVRLayer> = this.m_layers[i];
      if !IsDefined(layer) || !IsDefined(layer.widget) {
        ArrayErase(this.m_layers, i);
      } else {
        if Equals(layer.widget, widget) {
          found = layer;
        };
      };
      i -= 1;
    };
    return found;
  }

  public func Add(layer: ref<TTVRLayer>) -> Void {
    ArrayPush(this.m_layers, layer);
  }
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public class TTVRWatch extends DelayCallback {
  public let after: String;
  public let looksLeft: Int32;
  public let looks: Int32;
  public let seenAt: Int32;
  public let lastAt: Int32;
  public let present: Int32;
  public let fitted: Int32;

  public func Call() -> Void {
    this.looks += 1;
    this.looksLeft -= 1;
    this.present = 0;
    TTVRLook(this);
    if this.present > 0 {
      if this.seenAt == 0 {
        this.seenAt = this.looks;
      };
      this.lastAt = this.looks;
    };
    if this.seenAt > 0 && this.looks - this.lastAt >= 100 {
      TTVRLog(s"TTV-01 watch after \(this.after) ended at look \(this.looks): Trauma Team's layers were there from look \(this.seenAt) to look \(this.lastAt) and have been gone for 100 looks; \(this.fitted) fitted");
      return;
    };
    if this.looksLeft <= 0 {
      if this.seenAt > 0 {
        TTVRLog(s"TTV-01 watch after \(this.after) ended after its \(this.looks) looks: Trauma Team's layers were there from look \(this.seenAt) to look \(this.lastAt); \(this.fitted) fitted");
      } else {
        TTVRLog(s"TTV-01 watch after \(this.after) ended: none of Trauma Team's layers in \(this.looks) looks (no rescue)");
      };
      return;
    };
    let next: ref<TTVRWatch> = new TTVRWatch();
    next.after = this.after;
    next.looksLeft = this.looksLeft;
    next.looks = this.looks;
    next.seenAt = this.seenAt;
    next.lastAt = this.lastAt;
    next.fitted = this.fitted;
    let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(GetGameInstance());
    if IsDefined(delay) {
      delay.DelayCallback(next, 0.05, false);
    };
  }
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRFill(state: ref<TTVRState>, widget: wref<inkWidget>, name: CName, isVideo: Bool, size: Vector2, fit: Vector2, at: Vector2) -> Void {
  if !TTVREyeCanvas(size) {
    TTVRLog(s"TTV-02 \(NameToString(name)) left at TTV-01's size: the HUD's window \(RoundF(size.X)) x \(RoundF(size.Y)) is not one eye's picture (width over height \(TTVRShape(size)), not 0.85 to 1.15)");
    return;
  };
  let wasScale: Vector2 = widget.GetScale();
  let wasPivot: Vector2 = widget.GetRenderTransformPivot();
  if AbsF(wasScale.X - 1.0) > 0.001 || AbsF(wasScale.Y - 1.0) > 0.001 {
    TTVRLog(s"TTV-02 \(NameToString(name)) left at TTV-01's size: it has a scale already, \(wasScale.X) x \(wasScale.Y)");
    return;
  };
  let scale: Float = TTVRCoverScale();
  let down: Float = 0.0;
  if isVideo {
    scale = TTVRVideoScale();
    down = TTVRVideoDown() * size.Y;
  };
  let move: Vector2 = Vector2(at.X, at.Y + down);
  let want: Vector2 = Vector2(fit.X * scale, fit.Y * scale);
  let middle: Vector2 = Vector2(move.X + fit.X * 0.5, move.Y + fit.Y * 0.5);
  widget.SetRenderTransformPivot(Vector2(0.5, 0.5));
  widget.SetScale(Vector2(scale, scale));
  if isVideo {
    widget.SetTranslation(move);
  };
  let readBack: String = "not read back (no list to keep it in)";
  if IsDefined(state) {
    let layer: ref<TTVRLayer> = new TTVRLayer();
    layer.name = name;
    layer.widget = widget;
    layer.isVideo = isVideo;
    layer.phase = 1;
    layer.scale = scale;
    layer.move = move;
    layer.box = fit;
    layer.wantSize = want;
    layer.wantMiddle = middle;
    state.Add(layer);
    readBack = "read back at the looks after";
  };
  TTVRLog(s"TTV-02 \(NameToString(name)) scaled \(scale) about its middle and moved \(RoundF(down)) px down: asked \(RoundF(want.X)) x \(RoundF(want.Y)) px about \(RoundF(middle.X)), \(RoundF(middle.Y)) of the window \(RoundF(size.X)) x \(RoundF(size.Y)) (width over height \(TTVRShape(size)): one eye's picture); its pivot was \(wasPivot.X), \(wasPivot.Y); \(readBack)");
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRDone(layer: ref<TTVRLayer>, verdict: String, worked: Bool, at: RectF, whole: String) -> Void {
  layer.phase = 2;
  let values: String = "";
  let scale: Vector2;
  let move: Vector2;
  if IsDefined(layer.widget) {
    if worked {
      values = ", the worked values are kept";
      if layer.corrections > 0 {
        layer.widget.SetScale(Vector2(layer.scale, layer.scale));
        layer.widget.SetTranslation(layer.move);
        values = ", the worked values are put back";
      };
    };
    scale = layer.widget.GetScale();
    move = layer.widget.GetTranslation();
  };
  TTVRLog(s"TTV-02 \(NameToString(layer.name)) read back: \(verdict)\(values); measured \(TTVRRectText(at)); asked \(RoundF(layer.wantSize.X)) x \(RoundF(layer.wantSize.Y)) px about \(RoundF(layer.wantMiddle.X)), \(RoundF(layer.wantMiddle.Y)); \(whole); now scale \(scale.X), translation \(RoundF(move.X)), \(RoundF(move.Y)); \(layer.corrections) corrections");
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRReadBack(layer: ref<TTVRLayer>, window: wref<inkVirtualWindow>, size: Vector2) -> Void {
  if layer.phase != 1 || !IsDefined(layer.widget) {
    return;
  };
  layer.tries += 1;
  let at: RectF = GetScreenPosition(layer.widget);
  let wide: Float = at.Right - at.Left;
  let high: Float = at.Bottom - at.Top;
  let there: Bool = wide >= 1.0 && high >= 1.0;
  let still: Bool = there && AbsF(at.Left - layer.seen.Left) <= 1.0 && AbsF(at.Right - layer.seen.Right) <= 1.0
    && AbsF(at.Top - layer.seen.Top) <= 1.0 && AbsF(at.Bottom - layer.seen.Bottom) <= 1.0;
  layer.seen = at;
  if !still || layer.tries < 4 {
    if layer.tries >= 20 {
      TTVRDone(layer, there ? "the measure does not hold still in 20 looks" : "no measure is to be had (nothing in 20 looks)", true, at, "the window not measured");
    };
    return;
  };
  let middle: Vector2 = Vector2((at.Left + at.Right) * 0.5, (at.Top + at.Bottom) * 0.5);
  let frame: RectF = GetScreenPosition(window);
  if frame.Right - frame.Left < 1.0 || frame.Bottom - frame.Top < 1.0 {
    let asIs: Bool = AbsF(wide - layer.wantSize.X) <= 0.01 * layer.wantSize.X && AbsF(high - layer.wantSize.Y) <= 0.01 * layer.wantSize.Y
      && AbsF(layer.wantMiddle.X - middle.X) <= 3.0 && AbsF(layer.wantMiddle.Y - middle.Y) <= 3.0;
    TTVRDone(layer, asIs ? "measured as asked, counted from the window's own corner and size" : "the measure cannot be gone by without the window's own", !asIs, at, "the window itself gives no measure");
    return;
  };
  let perX: Float = (frame.Right - frame.Left) / size.X;
  let perY: Float = (frame.Bottom - frame.Top) / size.Y;
  let whole: String = s"the window measured \(TTVRRectText(frame))";
  let ratioX: Float = wide / (layer.wantSize.X * perX);
  let ratioY: Float = high / (layer.wantSize.Y * perY);
  let shownX: Bool = AbsF(ratioX - 1.0) <= 0.01;
  let shownY: Bool = AbsF(ratioY - 1.0) <= 0.01;
  let resize: Bool = !shownX && !shownY && AbsF(ratioX - ratioY) <= 0.01 && ratioX >= 0.8 && ratioX <= 1.25;
  if !shownX && !shownY && !resize {
    TTVRDone(layer, "the measure does not show the box at the scale asked", true, at, whole);
    return;
  };
  let off: Vector2 = Vector2(0.0, 0.0);
  if shownX || resize {
    off.X = frame.Left + layer.wantMiddle.X * perX - middle.X;
  };
  if shownY || resize {
    off.Y = frame.Top + layer.wantMiddle.Y * perY - middle.Y;
  };
  let placed: Bool = AbsF(off.X) <= 3.0 && AbsF(off.Y) <= 3.0;
  if placed && !resize {
    let verdict: String = "measured as asked";
    if !shownX {
      verdict = "measured as asked down; across the measure does not show the whole box";
    };
    if !shownY {
      verdict = "measured as asked across; down the measure does not show the whole box";
    };
    TTVRDone(layer, verdict, false, at, whole);
    return;
  };
  if !layer.isVideo {
    TTVRDone(layer, "measured, not as asked; a rectangle is not put right", true, at, whole);
    return;
  };
  if layer.corrections >= 3 {
    TTVRDone(layer, "measured, not as asked after 3 corrections", true, at, whole);
    return;
  };
  let scaleNow: Vector2 = layer.widget.GetScale();
  let moveNow: Vector2 = layer.widget.GetTranslation();
  let scaleNew: Float = scaleNow.X;
  if resize {
    scaleNew = scaleNow.X / ratioX;
  };
  let gain: Vector2 = Vector2(perX, perY);
  if layer.hasLast {
    if AbsF(moveNow.X - layer.lastMove.X) > 1.0 {
      gain.X = (middle.X - layer.lastMiddle.X) / (moveNow.X - layer.lastMove.X);
    };
    if AbsF(moveNow.Y - layer.lastMove.Y) > 1.0 {
      gain.Y = (middle.Y - layer.lastMiddle.Y) / (moveNow.Y - layer.lastMove.Y);
    };
  } else {
    if AbsF(moveNow.X) > 10.0 {
      gain.X = (middle.X - frame.Left - layer.box.X * 0.5 * perX) / moveNow.X;
    };
    if AbsF(moveNow.Y) > 10.0 {
      gain.Y = (middle.Y - frame.Top - layer.box.Y * 0.5 * perY) / moveNow.Y;
    };
  };
  if gain.X < 0.5 * perX || gain.X > 2.0 * perX {
    gain.X = perX;
  };
  if gain.Y < 0.5 * perY || gain.Y > 2.0 * perY {
    gain.Y = perY;
  };
  let moveNew: Vector2 = Vector2(moveNow.X + off.X / gain.X, moveNow.Y + off.Y / gain.Y);
  if scaleNew < 0.8 * layer.scale || scaleNew > 1.25 * layer.scale || AbsF(moveNew.X - layer.move.X) > 0.25 * size.X
    || AbsF(moveNew.Y - layer.move.Y) > 0.25 * size.Y {
    TTVRDone(layer, "the measure asks for more than a correction may give", true, at, whole);
    return;
  };
  layer.hasLast = true;
  layer.lastMove = moveNow;
  layer.lastMiddle = middle;
  if resize {
    layer.widget.SetScale(Vector2(scaleNew, scaleNew));
  };
  if !placed {
    layer.widget.SetTranslation(moveNew);
  };
  layer.corrections += 1;
  layer.tries = 0;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRFitVideo(watch: ref<TTVRWatch>, window: wref<inkVirtualWindow>, size: Vector2, name: CName) -> Void {
  let canvas: wref<inkCompoundWidget> = window.GetWidgetByPathName(name) as inkCompoundWidget;
  if !IsDefined(canvas) {
    return;
  };
  watch.present += 1;
  let state: ref<TTVRState> = TTVRState.Get();
  if IsDefined(state) {
    let known: ref<TTVRLayer> = state.Of(canvas);
    if IsDefined(known) {
      TTVRReadBack(known, window, size);
      return;
    };
  };
  let was: Vector2 = canvas.GetSize();
  if TTVRSame(was, size) || NotEquals(canvas.GetAnchor(), inkEAnchor.TopLeft) {
    return;
  };
  let fit: Vector2 = TTVRVideoSize(size);
  if TTVRSame(was, fit) {
    return;
  };
  let at: Vector2 = Vector2((size.X - fit.X) * 0.5, (size.Y - fit.Y) * 0.5);
  canvas.SetSize(fit);
  canvas.SetTranslation(at);
  let videos: Int32 = 0;
  let count: Int32 = canvas.GetNumChildren();
  let i: Int32 = 0;
  while i < count && i < 16 {
    let child: wref<inkVideo> = canvas.GetWidgetByIndex(i) as inkVideo;
    if IsDefined(child) {
      child.SetSize(fit);
      videos += 1;
    };
    i += 1;
  };
  watch.fitted += 1;
  TTVRLog(s"TTV-01 \(NameToString(name)) fitted: HUD window \(size.X) x \(size.Y), video canvas \(was.X) x \(was.Y) to \(fit.X) x \(fit.Y) at \(at.X), \(at.Y); \(videos) video in it sized the same");
  TTVRFill(state, canvas, name, true, size, fit, at);
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRFitCover(watch: ref<TTVRWatch>, window: wref<inkVirtualWindow>, size: Vector2, name: CName) -> Void {
  let cover: wref<inkWidget> = window.GetWidgetByPathName(name);
  if !IsDefined(cover) {
    return;
  };
  watch.present += 1;
  let state: ref<TTVRState> = TTVRState.Get();
  if IsDefined(state) {
    let known: ref<TTVRLayer> = state.Of(cover);
    if IsDefined(known) {
      TTVRReadBack(known, window, size);
      return;
    };
  };
  let was: Vector2 = cover.GetSize();
  if TTVRSame(was, size) {
    return;
  };
  cover.SetSize(size);
  watch.fitted += 1;
  TTVRLog(s"TTV-01 \(NameToString(name)) fitted: HUD window \(size.X) x \(size.Y), rectangle \(was.X) x \(was.Y) to the window's size");
  TTVRFill(state, cover, name, false, size, size, Vector2(0.0, 0.0));
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRLook(watch: ref<TTVRWatch>) -> Void {
  let window: wref<inkVirtualWindow> = TTVRHudWindow();
  if !IsDefined(window) {
    return;
  };
  let size: Vector2 = window.GetSize();
  if size.X < 100.0 || size.Y < 100.0 {
    return;
  };
  TTVRFitCover(watch, window, size, n"TTBiomonitorBackdrop");
  TTVRFitVideo(watch, window, size, n"TTBiomonitorBackdropVideo");
  TTVRFitVideo(watch, window, size, n"TTBiomonitorBackdropSecondary");
  TTVRFitCover(watch, window, size, n"TTFadeBlack");
  TTVRFitCover(watch, window, size, n"TTRevivalDim");
  TTVRFitVideo(watch, window, size, n"TTRevivalVideo");
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
public func TTVRWatchStart(game: GameInstance, after: String, looks: Int32) -> Void {
  let delay: ref<DelaySystem> = GameInstance.GetDelaySystem(game);
  if !IsDefined(delay) {
    return;
  };
  let watch: ref<TTVRWatch> = new TTVRWatch();
  watch.after = after;
  watch.looksLeft = looks;
  delay.DelayCallback(watch, 0.05, false);
  let size: Vector2;
  let window: wref<inkVirtualWindow> = TTVRHudWindow();
  if IsDefined(window) {
    size = window.GetSize();
  };
  TTVRLog(s"TTV-01 watch after \(after) started: up to \(looks) looks, 0.05 s apart; HUD window \(size.X) x \(size.Y)");
  TTVRLog(s"TTV-02 at that start: HUD window width over height \(TTVRShape(size)), one eye's picture (0.85 to 1.15): \(TTVREyeCanvas(size)); there a video canvas gets scale \(TTVRVideoScale()) and its middle \(TTVRVideoDown()) of the height down, a rectangle scale \(TTVRCoverScale()); menu window \(TTVRMenuWindowText()) (read for this line only)");
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
@wrapMethod(PlayerPuppet)
protected cb func OnDeath(evt: ref<gameDeathEvent>) -> Bool {
  let result: Bool = wrappedMethod(evt);
  TTVRWatchStart(this.GetGame(), "V's death", 800);
  return result;
}

@if(ModuleExists("Codeware") && ModuleExists("TraumaTeam.Dispatch"))
@wrapMethod(PlayerPuppet)
protected func OnResurrected() -> Void {
  wrappedMethod();
  TTVRWatchStart(this.GetGame(), "V's waking", 400);
}
