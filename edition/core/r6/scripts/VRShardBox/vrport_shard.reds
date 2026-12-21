

// One queue entry belongs to one physical shard. Only inventory items survive a save.
public class VRShardRequest extends IScriptable {
    public let ticket: Int32;
    public let id: ItemID;
    public let msg: String;
    public let page: ref<NotifyShardRead>;
}

@addField(NotifyShardRead) public let vrShardLoaded: Bool;
@addField(PlayerPuppet) public let vrShardQueue: array<ref<VRShardRequest>>;
@addField(PlayerPuppet) public let vrShardSerial: Int32;
@addField(PlayerPuppet) public let vrShardDeferring: Bool;
@addField(PlayerPuppet) public let vrShardFor: ItemID;
@addField(PlayerPuppet) public let vrShardCaught: Bool;
@addField(PlayerPuppet) public let vrShardBeating: Bool;
@addField(PlayerPuppet) public let vrShardBeatAt: Float;
@addField(PlayerPuppet) public let vrShardStopped: Bool;
@addField(PlayerPuppet) public let vrShardWatching: Bool;
@addField(PlayerPuppet) public let vrShardBeats: Int32;

public static func VRShardBeatFor() -> Float {
    return 3.0;
}

public static func VRShardNow(game: GameInstance) -> Float {
    return EngineTime.ToFloat(GameInstance.GetSimTime(game));
}

@addMethod(PlayerPuppet)
public func VRShardAlive() -> Bool {
    return this.vrShardBeating && !this.vrShardStopped
        && VRShardNow(this.GetGame()) - this.vrShardBeatAt <= VRShardBeatFor();
}

@addMethod(PlayerPuppet)
public func VRShardBeat() -> Int32 {
    this.vrShardBeating = true;
    this.vrShardBeatAt = VRShardNow(this.GetGame());
    if this.vrShardBeats >= 2000000000 {
        this.vrShardBeats = 0;
    }
    this.vrShardBeats += 1;
    return this.vrShardBeats;
}

@addMethod(PlayerPuppet)
public func VRShardNote() -> Void {
    let quests: ref<QuestsSystem> = GameInstance.GetQuestsSystem(this.GetGame());
    let n: Int32 = 0;
    for request in this.vrShardQueue {
        if !IsDefined(request.page) {
            n += 1;
        }
    }
    if quests.GetFact(n"vrp_shard_held") != n {
        quests.SetFact(n"vrp_shard_held", n);
    }
}

@addMethod(PlayerPuppet)
public func VRShardWants(evt: ref<ItemAddedEvent>) -> Bool {
    if !this.VRShardAlive() || evt.flaggedAsSilent || !ItemID.IsValid(evt.itemID) {
        return false;
    }
    let kind: gamedataItemType = RPGManager.GetItemType(evt.itemID);
    if NotEquals(kind, gamedataItemType.Con_Skillbook) && NotEquals(kind, gamedataItemType.Gen_MoneyShard) {
        return false;
    }
    let data: wref<gameItemData> = evt.itemData;
    if !IsDefined(data) || data.HasStatData(gamedataStatType.ItemPurchasedAtVendor) {
        return false;
    }
    if GameInstance.GetWorkspotSystem(this.GetGame()).IsActorInWorkspot(this) {
        return false;
    }
    return true;
}

@wrapMethod(PlayerPuppet)
protected cb func OnItemAddedToInventory(evt: ref<ItemAddedEvent>) -> Bool {
    if !this.VRShardWants(evt) {
        return wrappedMethod(evt);
    }
    // The game converts the entire money-shard stack immediately. Keep each unit
    // in inventory until it is inserted, including when two pickups share an ID.
    if Equals(RPGManager.GetItemType(evt.itemID), gamedataItemType.Gen_MoneyShard) {
        this.VRShardReserve(evt.itemID, "");
        return true;
    }
    this.vrShardDeferring = true;
    this.vrShardCaught = false;
    this.vrShardFor = evt.itemID;
    let r: Bool = wrappedMethod(evt);
    this.vrShardDeferring = false;
    this.vrShardCaught = false;
    return r;
}

@wrapMethod(ItemActionsHelper)
public final static func LearnItem(executor: wref<GameObject>, itemID: ItemID, fromInventory: Bool) -> Void {
    let player: ref<PlayerPuppet> = executor as PlayerPuppet;
    if IsDefined(player) && player.vrShardDeferring && !player.vrShardCaught && fromInventory
        && Equals(player.vrShardFor, itemID) {
        player.VRShardHold(itemID);
        return;
    }
    wrappedMethod(executor, itemID, fromInventory);
}

@wrapMethod(PlayerPuppet)
private final func SetWarningMessage(const message: script_ref<String>, opt msgType: SimpleMessageType) -> Void {
    if this.vrShardDeferring && this.vrShardCaught {
        let n: Int32 = ArraySize(this.vrShardQueue);
        if n > 0 {
            this.vrShardQueue[n - 1].msg = Deref(message);
        }
        return;
    }
    wrappedMethod(message, msgType);
}

@addMethod(PlayerPuppet)
public func VRShardHold(itemID: ItemID) -> Void {
    this.VRShardEnqueue(itemID, "", null);
    this.vrShardCaught = true;
    this.VRShardNote();
}

@addMethod(PlayerPuppet)
public func VRShardEnqueue(id: ItemID, msg: String, page: ref<NotifyShardRead>) -> Void {
    let request: ref<VRShardRequest> = new VRShardRequest();
    if this.vrShardSerial >= 2147483647 {
        this.vrShardSerial = 0;
    }
    this.vrShardSerial += 1;
    request.ticket = this.vrShardSerial;
    request.id = id;
    request.msg = msg;
    request.page = page;
    ArrayPush(this.vrShardQueue, request);
    this.VRShardWatchStart();
}

@addMethod(PlayerPuppet)
public func VRShardTicket() -> Int32 {
    if ArraySize(this.vrShardQueue) == 0 {
        return 0;
    }
    return this.vrShardQueue[0].ticket;
}

// Preserve the complete event. The port handles localization, visiting the journal
// entry and the encrypted-shard tutorial when we send it back after insertion.
@addMethod(PlayerPuppet)
public func VRShardDeferRead(evt: ref<NotifyShardRead>) -> Bool {
    if !IsDefined(evt) || evt.vrShardLoaded || !this.VRShardAlive()
        || GameInstance.GetWorkspotSystem(this.GetGame()).IsActorInWorkspot(this) {
        return false;
    }
    // Text-only popups after a successful hack are already unlocked.
    if !IsDefined(evt.entry) && !evt.isCrypted {
        return false;
    }
    for request in this.vrShardQueue {
        if IsDefined(request.page) && (Equals(request.page, evt)
            || (IsDefined(evt.entry) && Equals(request.page.entry, evt.entry) && Equals(request.page.isCrypted, evt.isCrypted))) {
            return true;
        }
    }
    this.VRShardEnqueue(evt.itemID, "", evt);
    return true;
}

// Ordinary pickups only produce a notification. Quest and explicit reads go
// through the port's NotifyShardRead hook and converge on the same queue.
@addMethod(JournalNotificationQueue)
private func VRShardCollect(entry: ref<JournalOnscreen>, itemID: ItemID, encrypted: Bool) -> Bool {
    let player: ref<PlayerPuppet> = this.GetPlayerControlledObject() as PlayerPuppet;
    if !IsDefined(entry) || !IsDefined(player) {
        return false;
    }
    let evt: ref<NotifyShardRead> = new NotifyShardRead();
    evt.entry = entry;
    evt.title = entry.GetTitle();
    evt.text = entry.GetDescription();
    evt.m_imageId = entry.GetIconID();
    evt.itemID = itemID;
    evt.isCrypted = encrypted;
    return player.VRShardDeferRead(evt);
}

@wrapMethod(JournalNotificationQueue)
public final func PushNotification(entry: ref<JournalOnscreen>) -> Void {
    let empty: ItemID;
    if !this.VRShardCollect(entry, empty, false) {
        wrappedMethod(entry);
    }
}

@wrapMethod(JournalNotificationQueue)
public final func PushCrackableNotification(itemID: ItemID, entry: ref<JournalOnscreen>) -> Void {
    if !this.VRShardCollect(entry, itemID, true) {
        wrappedMethod(itemID, entry);
    }
}

@addMethod(PlayerPuppet)
public func VRShardReserve(id: ItemID, msg: String) -> Int32 {
    let missing: Int32 = GameInstance.GetTransactionSystem(this.GetGame()).GetItemQuantity(this, id) - this.VRShardCount(id);
    let i: Int32 = 0;
    while i < missing {
        this.VRShardEnqueue(id, msg, null);
        i += 1;
    }
    if i > 0 {
        this.VRShardNote();
    }
    return i;
}

@addMethod(PlayerPuppet)
public func VRShardCount(itemID: ItemID) -> Int32 {
    let n: Int32 = 0;
    let i: Int32 = 0;
    while i < ArraySize(this.vrShardQueue) {
        if !IsDefined(this.vrShardQueue[i].page) && Equals(this.vrShardQueue[i].id, itemID) {
            n += 1;
        }
        i += 1;
    }
    return n;
}

@addMethod(PlayerPuppet)
public func VRShardPrune() -> Void {
    let ts: ref<TransactionSystem> = GameInstance.GetTransactionSystem(this.GetGame());
    let i: Int32 = ArraySize(this.vrShardQueue) - 1;
    let gone: Bool = false;
    while i >= 0 {
        let id: ItemID = this.vrShardQueue[i].id;
        if !IsDefined(this.vrShardQueue[i].page) && this.VRShardCount(id) > ts.GetItemQuantity(this, id) {
            ArrayErase(this.vrShardQueue, i);
            gone = true;
        }
        i -= 1;
    }
    if gone {
        this.VRShardNote();
    }
}

@addMethod(PlayerPuppet)
public func VRShardPending() -> Int32 {
    this.VRShardPrune();
    return ArraySize(this.vrShardQueue);
}

// Match the game's icon instead of localized names or individual rarity IDs.
@addMethod(PlayerPuppet)
public func VRShardCase() -> String {
    if ArraySize(this.vrShardQueue) == 0 {
        return "";
    }
    let request: ref<VRShardRequest> = this.vrShardQueue[0];
    if IsDefined(request.page) {
        if request.page.isCrypted {
            return "encrypted";
        }
        return "message";
    }
    if Equals(RPGManager.GetItemType(request.id), gamedataItemType.Gen_MoneyShard) {
        return "money";
    }
    let id: TweakDBID = ItemID.GetTDBID(request.id);
    if Equals(id, t"Items.AttributePointSkillbook") {
        return "attribute";
    }
    let item: ref<Item_Record> = TweakDBInterface.GetItemRecord(id);
    if IsDefined(item) {
        switch item.IconPath() {
            case "brawling_skillbook": return "solo";
            case "stealth_skillbook": return "headhunter";
            case "hacking_skillbook": return "netrunner";
            case "kenjutsu_skillbook": return "shinobi";
            case "engineering_skillbook": return "engineer";
            case "upgradeshard": return "cyberware";
            case "carry_capacity": return "carry";
            case "perk_point_skillbook": return "perk";
        };
    }
    return "training";
}

@addMethod(PlayerPuppet)
public func VRShardName() -> String {
    if ArraySize(this.vrShardQueue) == 0 {
        return "";
    }
    let request: ref<VRShardRequest> = this.vrShardQueue[0];
    if IsDefined(request.page) {
        return CodexUtils.GetShardTitleString(request.page.isCrypted, request.page.title);
    }
    let rec: ref<Item_Record> = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(request.id));
    if !IsDefined(rec) {
        return "";
    }
    return GetLocalizedTextByKey(rec.DisplayName());
}

public static func VRShardLine(itemID: ItemID) -> String {
    let rec: ref<Item_Record> = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(itemID));
    if !IsDefined(rec) {
        return "";
    }
    return GetLocalizedText("LocKey#46534") + "\n" + GetLocalizedText(LocKeyToString(rec.LocalizedDescription()));
}

@addMethod(PlayerPuppet)
public func VRShardApply() -> Bool {
    this.VRShardPrune();
    if ArraySize(this.vrShardQueue) == 0 {
        return false;
    }
    let request: ref<VRShardRequest> = this.vrShardQueue[0];
    ArrayErase(this.vrShardQueue, 0);
    if IsDefined(request.page) {
        request.page.vrShardLoaded = true;
        GameInstance.GetUISystem(this.GetGame()).QueueEvent(request.page);
        return true;
    }
    this.VRShardNote();
    if Equals(RPGManager.GetItemType(request.id), gamedataItemType.Gen_MoneyShard) {
        let ts: ref<TransactionSystem> = GameInstance.GetTransactionSystem(this.GetGame());
        let price: Int32 = RPGManager.CalculateSellPrice(this.GetGame(), this, request.id);
        if !ts.RemoveItem(this, request.id, 1) {
            this.VRShardReserve(request.id, "");
            return false;
        }
        if !ts.GiveMoney(this, price, n"money") {
            ts.GiveItem(this, request.id, 1);
            return false;
        }
        return true;
    }
    ItemActionsHelper.LearnItem(this, request.id, true);
    if StrLen(request.msg) > 0 {
        this.SetWarningMessage(request.msg, SimpleMessageType.Neutral);
    }
    return true;
}

@addMethod(PlayerPuppet)
public func VRShardLoad(ticket: Int32) -> Bool {
    // The backpack may have consumed the first item while it was being held.
    this.VRShardPrune();
    return ticket > 0 && this.VRShardTicket() == ticket && this.VRShardApply();
}

@addMethod(PlayerPuppet)
public func VRShardFlush() -> Int32 {
    let n: Int32 = 0;
    while this.VRShardApply() {
        n += 1;
    }
    return n;
}

@addMethod(PlayerPuppet)
public func VRShardStop() -> Int32 {
    this.vrShardStopped = true;
    return this.VRShardFlush();
}

@addMethod(PlayerPuppet)
public func VRShardAdopt() -> Int32 {
    if this.vrShardStopped {
        return 0;
    }
    let quests: ref<QuestsSystem> = GameInstance.GetQuestsSystem(this.GetGame());
    if quests.GetFact(n"vrp_shard_r50") == 0 {
        quests.SetFact(n"vrp_shard_r50", 1);
    } else {
        if quests.GetFact(n"vrp_shard_held") <= 0 {
            return 0;
        }
    }
    let ts: ref<TransactionSystem> = GameInstance.GetTransactionSystem(this.GetGame());
    let items: array<wref<gameItemData>>;
    if !ts.GetItemList(this, items) {
        return 0;
    }
    let added: Int32 = 0;
    for data in items {
        if IsDefined(data) {
            let id: ItemID = data.GetID();
            if Equals(RPGManager.GetItemType(id), gamedataItemType.Con_Skillbook) {
                added += this.VRShardReserve(id, VRShardLine(id));
            } else {
                if Equals(RPGManager.GetItemType(id), gamedataItemType.Gen_MoneyShard) {
                    added += this.VRShardReserve(id, "");
                }
            }
        }
    }
    this.VRShardNote();
    return added;
}

@addMethod(PlayerPuppet)
public func VRShardStrays() -> String {
    let text: String = "";
    let ts: ref<TransactionSystem> = GameInstance.GetTransactionSystem(this.GetGame());
    let items: array<wref<gameItemData>>;
    if !ts.GetItemList(this, items) {
        return text;
    }
    for data in items {
        if IsDefined(data) {
            let id: ItemID = data.GetID();
            if Equals(RPGManager.GetItemType(id), gamedataItemType.Con_Skillbook) || Equals(RPGManager.GetItemType(id), gamedataItemType.Gen_MoneyShard) {
                let n: Int32 = ts.GetItemQuantity(this, id) - this.VRShardCount(id);
                if n > 0 {
                    if StrLen(text) > 0 {
                        text = text + ", ";
                    }
                    text = text + TDBID.ToStringDEBUG(ItemID.GetTDBID(id)) + " x" + IntToString(n);
                }
            }
        }
    }
    return text;
}


public class VRShardWatch extends DelayCallback {
    public let player: wref<PlayerPuppet>;

    public func Call() -> Void {
        let p: ref<PlayerPuppet> = this.player;
        if IsDefined(p) {
            p.VRShardWatchTick();
        }
    }
}

@addMethod(PlayerPuppet)
public func VRShardWatchStart() -> Void {
    if this.vrShardWatching {
        return;
    }
    this.vrShardWatching = true;
    this.VRShardWatchLater();
}

@addMethod(PlayerPuppet)
public func VRShardWatchLater() -> Void {
    let cb: ref<VRShardWatch> = new VRShardWatch();
    cb.player = this;
    GameInstance.GetDelaySystem(this.GetGame()).DelayCallback(cb, 2.0);
}

@addMethod(PlayerPuppet)
public func VRShardWatchTick() -> Void {
    if ArraySize(this.vrShardQueue) == 0 {
        this.vrShardWatching = false;
        return;
    }
    if !this.VRShardAlive() {
        this.VRShardFlush();
        this.vrShardWatching = false;
        return;
    }
    this.VRShardWatchLater();
}


@addField(PlayerPuppet) public let vrShardBarOn: Bool;
@addField(PlayerPuppet) public let vrShardBarHeader: String;
@addField(PlayerPuppet) public let vrShardBarTypeSends: Int32;

@addMethod(PlayerPuppet)
public func VRShardBarShow(header: String) -> Bool {
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) {
        return false;
    }
    if !this.vrShardBarOn && bb.GetBool(def.Active) {
        return false;
    }
    this.vrShardBarOn = true;
    this.vrShardBarHeader = header;
    this.vrShardBarTypeSends = 0;
    bb.SetFloat(def.ProgressBump, 0.0, true);
    bb.SetFloat(def.Progress, 0.0, true);
    bb.SetBool(def.Active, true, true);
    bb.SetString(def.Header, header, true);
    bb.SetString(def.BottomText, "", true);
    bb.SetVariant(def.MessageType, ToVariant(SimpleMessageType.Connection), true);
    return true;
}

@addMethod(PlayerPuppet)
public func VRShardBarProgress(progress: Float) -> Void {
    if !this.vrShardBarOn {
        return;
    }
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) {
        return;
    }
    if NotEquals(bb.GetString(def.Header), this.vrShardBarHeader) {
        this.vrShardBarOn = false;    // someone else's bar now: left to them
        return;
    }
    if this.vrShardBarTypeSends < 2 {
        this.vrShardBarTypeSends += 1;
        bb.SetVariant(def.MessageType, ToVariant(SimpleMessageType.Connection), true);
    }
    bb.SetFloat(def.Progress, ClampF(progress, 0.0, 1.0), true);
}

@addMethod(PlayerPuppet)
public func VRShardBarHide(progress: Float) -> Void {
    if !this.vrShardBarOn {
        return;
    }
    this.vrShardBarOn = false;
    let def: ref<UI_HUDProgressBarDef> = GetAllBlackboardDefs().UI_HUDProgressBar;
    let bb: ref<IBlackboard> = GameInstance.GetBlackboardSystem(this.GetGame()).Get(def);
    if !IsDefined(bb) || NotEquals(bb.GetString(def.Header), this.vrShardBarHeader) {
        return;
    }
    bb.SetFloat(def.Progress, ClampF(progress, 0.0, 1.0), true);
    bb.SetBool(def.Active, false, true);
}
