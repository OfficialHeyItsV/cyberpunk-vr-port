

@addField(PlayerPuppet) public let vrShardIDs: array<ItemID>;
@addField(PlayerPuppet) public let vrShardMsgs: array<String>;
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
    let n: Int32 = ArraySize(this.vrShardIDs);
    if quests.GetFact(n"vrp_shard_held") != n {
        quests.SetFact(n"vrp_shard_held", n);
    }
}

@addMethod(PlayerPuppet)
public func VRShardWants(evt: ref<ItemAddedEvent>) -> Bool {
    if !this.VRShardAlive() || evt.flaggedAsSilent || !ItemID.IsValid(evt.itemID) {
        return false;
    }
    if NotEquals(RPGManager.GetItemType(evt.itemID), gamedataItemType.Con_Skillbook) {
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
        let n: Int32 = ArraySize(this.vrShardMsgs);
        if n > 0 {
            this.vrShardMsgs[n - 1] = Deref(message);
        }
        return;
    }
    wrappedMethod(message, msgType);
}

@addMethod(PlayerPuppet)
public func VRShardHold(itemID: ItemID) -> Void {
    ArrayPush(this.vrShardIDs, itemID);
    ArrayPush(this.vrShardMsgs, "");
    this.vrShardCaught = true;
    this.VRShardNote();
    this.VRShardWatchStart();
}

@addMethod(PlayerPuppet)
public func VRShardCount(itemID: ItemID) -> Int32 {
    let n: Int32 = 0;
    let i: Int32 = 0;
    while i < ArraySize(this.vrShardIDs) {
        if Equals(this.vrShardIDs[i], itemID) {
            n += 1;
        }
        i += 1;
    }
    return n;
}

@addMethod(PlayerPuppet)
public func VRShardPrune() -> Void {
    let ts: ref<TransactionSystem> = GameInstance.GetTransactionSystem(this.GetGame());
    let i: Int32 = ArraySize(this.vrShardIDs) - 1;
    let gone: Bool = false;
    while i >= 0 {
        let id: ItemID = this.vrShardIDs[i];
        if this.VRShardCount(id) > ts.GetItemQuantity(this, id) {
            ArrayErase(this.vrShardIDs, i);
            ArrayErase(this.vrShardMsgs, i);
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
    return ArraySize(this.vrShardIDs);
}

@addMethod(PlayerPuppet)
public func VRShardName() -> String {
    if ArraySize(this.vrShardIDs) == 0 {
        return "";
    }
    let rec: ref<Item_Record> = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(this.vrShardIDs[0]));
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
    if ArraySize(this.vrShardIDs) == 0 {
        return false;
    }
    let id: ItemID = this.vrShardIDs[0];
    let msg: String = this.vrShardMsgs[0];
    ArrayErase(this.vrShardIDs, 0);
    ArrayErase(this.vrShardMsgs, 0);
    this.VRShardNote();
    ItemActionsHelper.LearnItem(this, id, true);
    if StrLen(msg) > 0 {
        this.SetWarningMessage(msg, SimpleMessageType.Neutral);
    }
    return true;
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
        if quests.GetFact(n"vrp_shard_held") <= ArraySize(this.vrShardIDs) {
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
                let want: Int32 = ts.GetItemQuantity(this, id) - this.VRShardCount(id);
                while want > 0 {
                    ArrayPush(this.vrShardIDs, id);
                    ArrayPush(this.vrShardMsgs, VRShardLine(id));
                    want -= 1;
                    added += 1;
                }
            }
        }
    }
    this.VRShardNote();
    if added > 0 {
        this.VRShardWatchStart();
    }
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
            if Equals(RPGManager.GetItemType(id), gamedataItemType.Con_Skillbook) {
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
    if ArraySize(this.vrShardIDs) == 0 {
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
