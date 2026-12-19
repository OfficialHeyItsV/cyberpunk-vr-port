module DrugDealerVRPatch

@if(ModuleExists("DrugDealer.Map"))
import DrugDealer.Map.*

// Keep this file after Drug Dealer and Objective's HUD in redscript order.
// Only world-space Drug Dealer markers participate. The map, minimap, spawn
// profiles, immersive-mode filtering and journal tracking remain with the mods.
@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
public class DDVRPinHide extends DelayCallback {
  public let owner: wref<QuestMappinController>;
  public let pin: wref<IMappin>;

  public func Call() -> Void {
    if IsDefined(this.owner) {
      this.owner.DDVRFinishHide(this);
    }
  }
}

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrPendingHide: ref<DDVRPinHide>;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrVisiblePin: wref<IMappin>;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrIconPin: wref<IMappin>;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrIconWidget: wref<inkWidget>;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrIconType: Int32;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrJournalHash: Uint32;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addField(QuestMappinController)
private let ddvrJournalMatch: Bool;

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addMethod(QuestMappinController)
private final func DDVRIsJob() -> Bool {
  let hash: Uint32;
  let manager: ref<JournalManager>;
  let entry: ref<JournalEntry>;
  let depth: Int32;
  if !IsDefined(this.m_questMappin) {
    return false;
  }
  hash = this.m_questMappin.GetJournalPathHash();
  if hash == 0u { return false; }
  if this.ddvrJournalHash == hash { return this.ddvrJournalMatch; }
  manager = GameInstance.GetJournalManager(GetGameInstance());
  if !IsDefined(manager) { return false; }
  entry = manager.GetEntry(hash);
  // Resolve the parent once. Retry later if the journal is still streaming.
  while IsDefined(entry) && depth < 8 {
    if IsDefined(entry as JournalQuest) {
      this.ddvrJournalMatch = StrFindFirst(entry.GetId(), "dd_") == 0
        && manager.GetEntryByString("quests/street_stories/" + entry.GetId(), "gameJournalQuest") == entry;
      this.ddvrJournalHash = hash;
      return this.ddvrJournalMatch;
    }
    entry = manager.GetParentEntry(entry);
    depth += 1;
  }
  return false;
}

// Objective's HUD has no redscript module of its own. Read the same option
// defaults it instantiates, and delegate if it is absent or its API changes.
@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addMethod(QuestMappinController)
private final func DDVRReadHUD(out hideUntracked: Bool, out requireSight: Bool) -> Bool {
  let cls = Reflection.GetClass(n"ObjectivesHUDOptions");
  let hide: ref<ReflectionProp>;
  let sight: ref<ReflectionProp>;
  let options: ref<ISerializable>;
  let a: Variant;
  let b: Variant;
  if !IsDefined(cls) { return false; }
  hide = cls.GetProperty(n"hideUntrackedQuests");
  sight = cls.GetProperty(n"requireLineOfSight");
  if !IsDefined(hide) || !IsDefined(sight) { return false; }
  options = cls.MakeHandle();
  if !IsDefined(options) { return false; }
  a = hide.GetValue(ToVariant(options));
  b = sight.GetValue(ToVariant(options));
  if NotEquals(VariantTypeName(a), n"Bool") || NotEquals(VariantTypeName(b), n"Bool") { return false; }
  hideUntracked = FromVariant<Bool>(a);
  requireSight = FromVariant<Bool>(b);
  return true;
}

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@addMethod(QuestMappinController)
public final func DDVRFinishHide(request: ref<DDVRPinHide>) -> Void {
  if this.ddvrPendingHide != request { return; }
  this.ddvrPendingHide = null;
  if IsDefined(request.pin) && request.pin == this.m_mappin && request.pin == this.GetMappin() {
    this.ddvrVisiblePin = null;
    this.UpdateVisibility();
  }
}

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@wrapMethod(QuestMappinController)
protected cb func OnUninitialize() -> Bool {
  this.ddvrPendingHide = null;
  this.ddvrVisiblePin = null;
  this.ddvrIconPin = null;
  this.ddvrIconWidget = null;
  this.ddvrJournalHash = 0u;
  return wrappedMethod();
}

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@wrapMethod(QuestMappinController)
private func UpdateVisibility() -> Void {
  let pin = this.m_mappin;
  let hide: Bool;
  let sight: Bool;
  let pending: ref<DDVRPinHide>;
  if IsDefined(pin) && Equals(pin.GetVariant(), gamedataMappinVariant.GetUpVariant)
    && IsDefined(pin.GetScriptData() as DrugDealerMappinData) {
    // A brief loss of visibility at the edge of the view should not flash
    // a visible location off and on. Never reveal a previously hidden pin.
    if pin.IsActive() && !this.isCurrentlyClamped && !Equals(pin.GetPhase(), gamedataMappinPhase.CompletedPhase) {
      if pin.IsVisible() {
        this.ddvrVisiblePin = pin;
        this.ddvrPendingHide = null;
        wrappedMethod();
        return;
      }
      if this.ddvrVisiblePin == pin && this.DDVRReadHUD(hide, sight) && !sight {
        if !IsDefined(this.ddvrPendingHide) {
          pending = new DDVRPinHide();
          pending.owner = this;
          pending.pin = pin;
          this.ddvrPendingHide = pending;
          GameInstance.GetDelaySystem(GetGameInstance()).DelayCallback(pending, 0.15, false);
        }
        return;
      }
    }
  }
  this.ddvrVisiblePin = null;
  this.ddvrPendingHide = null;
  // Native visibility is false for an untracked job. Objective's HUD then
  // makes it visible again. Apply just the final decision for these jobs.
  if IsDefined(pin) && !this.IsTracked() && this.DDVRIsJob()
    && this.DDVRReadHUD(hide, sight) && !hide {
    this.SetRootVisible(pin.IsActive() && !Equals(pin.GetPhase(), gamedataMappinPhase.CompletedPhase)
      && !(sight && this.isCurrentlyClamped) && !this.m_questMappin.IsInsideTrigger());
    return;
  }
  wrappedMethod();
}

@if(ModuleExists("DrugDealer.Map") && ModuleExists("Codeware"))
@wrapMethod(QuestMappinController)
protected func UpdateIcon() -> Void {
  let pin = this.m_mappin;
  let data: ref<DrugDealerMappinData>;
  let widget: wref<inkWidget>;
  let scale: Float;
  if IsDefined(pin) && Equals(pin.GetVariant(), gamedataMappinVariant.GetUpVariant) {
    data = pin.GetScriptData() as DrugDealerMappinData;
  }
  if !IsDefined(data) {
    this.ddvrIconPin = null;
    this.ddvrIconWidget = null;
    wrappedMethod();
    return;
  }
  // Avoid requesting the stock GetUp part from a Drug Dealer atlas.
  widget = inkWidgetRef.Get(this.iconWidget);
  if this.ddvrIconPin != pin || this.ddvrIconWidget != widget
    || this.ddvrIconType != EnumInt(data.mappinType)
    || NotEquals(inkImageRef.GetTexturePart(this.iconWidget), n"icon") {
    this.UpdateDrugDealerIcon();
    this.ddvrIconPin = pin;
    this.ddvrIconWidget = widget;
    this.ddvrIconType = EnumInt(data.mappinType);
  }
  this.m_isCompletedPhase = Equals(pin.GetPhase(), gamedataMappinPhase.CompletedPhase);
  inkWidgetRef.SetOpacity(this.iconWidget, this.m_isCompletedPhase ? MappinUtils.GetGlobalProfile().CompletedPOIOpacity() : 1.0);
  scale = this.IsGPSPortal() ? MappinUtils.GetGlobalProfile().GpsPortalIconScale() : 1.0;
  inkWidgetRef.SetScale(this.iconWidget, new Vector2(scale, scale));
}
