module VRConsume

@addField(PlayerPuppet)
public let m_vrConBought: ItemID;

@addField(PlayerPuppet)
public let m_vrConItemAt: Float;

@addField(PlayerPuppet)
public let m_vrConScene: Int32;

@addField(PlayerPuppet)
public let m_vrConSceneAt: Float;

public func VRConNow(game: GameInstance) -> Float {
  return EngineTime.ToFloat(GameInstance.GetSimTime(game));
}

public func VRConMarkItem(player: ref<GameObject>) -> Void {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  if IsDefined(puppet) {
    puppet.m_vrConItemAt = VRConNow(puppet.GetGame());
  }
}

public func VRConKind(itemID: ItemID) -> Int32 {
  let record: wref<Item_Record>;
  let action: wref<ObjectAction_Record>;
  let name: CName;
  if !ItemID.IsValid(itemID) {
    return 0;
  }
  record = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(itemID));
  if !IsDefined(record) || !IsDefined(record.ItemType()) {
    return 0;
  }
  if Equals(record.ItemType().Type(), gamedataItemType.Con_LongLasting) &&
    (Equals(ItemID.GetTDBID(itemID), t"Items.BlackLaceV0") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.BlackLaceV1") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.Blackmarket_CarryCapacityBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.Blackmarket_HealthBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.OxyBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.Blackmarket_MemoryBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.Blackmarket_StaminaBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.CarryCapacityBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.MemoryBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.StaminaBooster") ||
      Equals(ItemID.GetTDBID(itemID), t"Items.HealthBooster")) {
    return 1;
  }
  if NotEquals(record.ItemType().Type(), gamedataItemType.Con_Edible) {
    return 0;
  }
  if record.TagsContains(n"Alcohol") {
    return 3;
  }
  if record.TagsContains(n"Drink") {
    return 2;
  }
  if record.TagsContains(n"Food") {
    return 1;
  }
  action = ItemActionsHelper.GetItemCustomAction(itemID);
  if !IsDefined(action) {
    return 0;
  }
  name = action.ActionName();
  if Equals(name, n"Drink") {
    return 2;
  }
  if Equals(name, n"Eat") || Equals(name, n"Consume") {
    return 1;
  }
  return 0;
}

public func VRConCard(itemID: ItemID) -> String {
  let record: wref<Item_Record>;
  let icon: String;
  if !ItemID.IsValid(itemID) {
    return "";
  }
  record = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(itemID));
  if !IsDefined(record) {
    return "";
  }
  icon = record.IconPath();
  if StrLen(icon) == 0 {
    icon = NameToString(IconsNameResolver.GetIconsNameResolver().TranslateItemToIconName(ItemID.GetTDBID(itemID), false));
  }
  return icon + "|" + GetLocalizedItemNameByCName(record.DisplayName());
}

public func VRConLook(itemID: ItemID) -> CName {
  if !ItemID.IsValid(itemID) {
    return n"";
  }
  return TweakDBInterface.GetCName(ItemID.GetTDBID(itemID) + t".appearanceName", n"");
}

public func VRConCount(player: ref<GameObject>, itemID: ItemID) -> Int32 {
  if !IsDefined(player) || !ItemID.IsValid(itemID) {
    return 0;
  }
  return GameInstance.GetTransactionSystem(player.GetGame()).GetItemQuantity(player, itemID);
}

public func VRConBit(mask: Int32, index: Int32) -> Bool {
  let i: Int32 = 0;
  let rest: Int32 = mask;
  if mask <= 0 || index < 0 || index > 29 {
    return false;
  }
  while i < index {
    rest = rest / 2;
    i += 1;
  }
  return (rest % 2) == 1;
}

public func VRConPow2(index: Int32) -> Int32 {
  let i: Int32 = 0;
  let value: Int32 = 1;
  while i < index {
    value = value * 2;
    i += 1;
  }
  return value;
}

public func VRConBite(player: ref<GameObject>, itemID: ItemID, last: Bool, ahead: Int32) -> Int32 {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  if IsDefined(puppet) && puppet.IsInCombat() {
    return -2;
  }
  return VRConBiteNow(player, itemID, last, ahead);
}

public func VRConBiteNow(player: ref<GameObject>, itemID: ItemID, last: Bool, ahead: Int32) -> Int32 {
  let game: GameInstance;
  let action: wref<ObjectAction_Record>;
  let effects: array<wref<ObjectActionEffect_Record>>;
  let status: wref<StatusEffect_Record>;
  let system: ref<StatusEffectSystem>;
  let mask: Int32 = 0;
  let i: Int32 = 0;
  if !IsDefined(player) || !ItemID.IsValid(itemID) || VRConKind(itemID) == 0 {
    return -1;
  }
  game = player.GetGame();
  if GameInstance.GetTransactionSystem(game).GetItemQuantity(player, itemID) <= 0 {
    return -1;
  }
  action = ItemActionsHelper.GetItemCustomAction(itemID);
  if !IsDefined(action) {
    return -1;
  }
  action.CompletionEffects(effects);
  system = GameInstance.GetStatusEffectSystem(game);
  VRConMarkItem(player);
  if last {
    if !ItemActionsHelper.ProcessItemAction(game, player, RPGManager.GetItemData(game, player, itemID), action.GetID(), true) {
      return -1;
    }
    while i < ArraySize(effects) && i < 30 {
      if VRConBit(ahead, i) && IsDefined(effects[i]) {
        status = effects[i].StatusEffect();
        if IsDefined(status) {
          system.RemoveStatusEffect(player.GetEntityID(), status.GetID(), 1u);
        }
      }
      i += 1;
    }
    return 0;
  }
  while i < ArraySize(effects) && i < 30 {
    if IsDefined(effects[i]) {
      status = effects[i].StatusEffect();
      if IsDefined(status) && !system.HasStatusEffect(player.GetEntityID(), status.GetID()) {
        if StatusEffectHelper.ApplyStatusEffect(player, status.GetID(), ItemID.GetTDBID(itemID)) {
          if QuickHackableQueueHelper.IsStatusEffectStackable(status) {
            mask += VRConPow2(i);
          }
        }
      }
    }
    i += 1;
  }
  return mask;
}

public func VRConDiscard(player: ref<GameObject>, itemID: ItemID, bites: Int32, ahead: Int32) -> Int32 {
  if !IsDefined(player) || !ItemID.IsValid(itemID) || VRConKind(itemID) == 0 {
    return 0;
  }
  if GameInstance.GetTransactionSystem(player.GetGame()).GetItemQuantity(player, itemID) <= 0 {
    return 0;
  }
  if bites > 0 {
    if VRConBiteNow(player, itemID, true, ahead) == 0 {
      return 1;
    }
  }
  if GameInstance.GetTransactionSystem(player.GetGame()).RemoveItem(player, itemID, 1) {
    return 1;
  }
  return 0;
}

public func VRConSound(player: ref<GameObject>, kind: Int32) -> Void {
  if !IsDefined(player) {
    return;
  }
  if kind == 1 {
    GameInstance.GetAudioSystem(player.GetGame()).Play(n"ui_loot_eat");
  } else {
    GameInstance.GetAudioSystem(player.GetGame()).Play(n"ui_loot_drink");
  }
}

public func VRConHealItem(player: ref<GameObject>) -> ItemID {
  let data: ref<EquipmentSystemPlayerData>;
  let itemID: ItemID;
  let record: wref<Item_Record>;
  let kind: gamedataItemType;
  if !IsDefined(player) {
    return ItemID.None();
  }
  data = EquipmentSystem.GetData(player);
  if !IsDefined(data) {
    return ItemID.None();
  }
  itemID = data.GetActiveConsumable();
  if !ItemID.IsValid(itemID) {
    return ItemID.None();
  }
  if GameInstance.GetTransactionSystem(player.GetGame()).GetItemQuantity(player, itemID) <= 0 {
    return ItemID.None();
  }
  if NotEquals(TweakDBInterface.GetCName(ItemID.GetTDBID(itemID) + t".cyberwareType", n""), n"") {
    return ItemID.None();
  }
  record = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(itemID));
  if !IsDefined(record) || !IsDefined(record.ItemType()) {
    return ItemID.None();
  }
  kind = record.ItemType().Type();
  if NotEquals(kind, gamedataItemType.Con_Inhaler) && NotEquals(kind, gamedataItemType.Con_Injector) {
    return ItemID.None();
  }
  return itemID;
}

public func VRConHealKind(itemID: ItemID) -> Int32 {
  let record: wref<Item_Record>;
  if !ItemID.IsValid(itemID) {
    return 0;
  }
  record = TweakDBInterface.GetItemRecord(ItemID.GetTDBID(itemID));
  if !IsDefined(record) || !IsDefined(record.ItemType()) {
    return 0;
  }
  if Equals(record.ItemType().Type(), gamedataItemType.Con_Inhaler) {
    return 1;
  }
  if Equals(record.ItemType().Type(), gamedataItemType.Con_Injector) {
    return 2;
  }
  return 0;
}

public func VRConHealReady(player: ref<GameObject>) -> Int32 {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  let game: GameInstance;
  let board: ref<IBlackboard>;
  let tier: Int32;
  if !IsDefined(puppet) {
    return 0;
  }
  if !ItemID.IsValid(VRConHealItem(player)) {
    return 0;
  }
  game = puppet.GetGame();
  if puppet.IsDead() || puppet.GetIsInWorkspotFinisher() {
    return -2;
  }
  if PlayerGameplayRestrictions.IsHotkeyRestricted(game, EHotkey.DPAD_UP) {
    return -2;
  }
  if puppet.GetHealingItemCharges() <= 0 {
    return -1;
  }
  board = puppet.GetPlayerStateMachineBlackboard();
  if IsDefined(board) {
    tier = board.GetInt(GetAllBlackboardDefs().PlayerStateMachine.HighLevel);
    if tier >= EnumInt(gamePSMHighLevel.SceneTier3) && tier <= EnumInt(gamePSMHighLevel.SceneTier5) {
      return -2;
    }
    if board.GetBool(GetAllBlackboardDefs().PlayerStateMachine.Carrying) {
      return -2;
    }
  }
  return 1;
}

public func VRConHealUse(player: ref<GameObject>) -> Int32 {
  let ready: Int32 = VRConHealReady(player);
  let game: GameInstance;
  let itemID: ItemID;
  let perks: ref<IBlackboard>;
  let sound: ref<SoundPlayEvent>;
  if ready == -1 {
    sound = new SoundPlayEvent();
    sound.soundName = n"ui_inhaler_injector_empty";
    player.QueueEvent(sound);
  }
  if ready != 1 {
    return ready;
  }
  game = player.GetGame();
  itemID = VRConHealItem(player);
  if ItemID.IsOfTDBID(itemID, t"Items.Old_Inhaler") || ItemID.IsOfTDBID(itemID, t"Items.Old_Injector") {
    ItemActionsHelper.ConsumeItem(player, itemID, false);
  } else {
    ItemActionsHelper.UseHealCharge(player, itemID);
  }
  perks = GameInstance.GetBlackboardSystem(game).Get(GetAllBlackboardDefs().PlayerPerkData);
  if IsDefined(perks) {
    perks.SetUint(GetAllBlackboardDefs().PlayerPerkData.StartedUsingHealingItemOrCyberware,
      perks.GetUint(GetAllBlackboardDefs().PlayerPerkData.StartedUsingHealingItemOrCyberware) + 1u);
  }
  GameInstance.GetTelemetrySystem(game).LogConsumableUsed(player, itemID);
  return 1;
}

public func VRConTakeScene(player: ref<GameObject>) -> Int32 {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  let board: ref<IBlackboard>;
  let kind: Int32;
  let now: Float;
  if !IsDefined(puppet) || puppet.m_vrConScene == 0 {
    return 0;
  }
  kind = puppet.m_vrConScene;
  now = VRConNow(puppet.GetGame());
  if now < puppet.m_vrConSceneAt || now - puppet.m_vrConSceneAt > 45.0 {
    puppet.m_vrConScene = 0;
    return 0;
  }
  board = puppet.GetPlayerStateMachineBlackboard();
  if IsDefined(board) && board.GetInt(GetAllBlackboardDefs().PlayerStateMachine.HighLevel) >= EnumInt(gamePSMHighLevel.SceneTier3) {
    return 0;
  }
  puppet.m_vrConScene = 0;
  return kind;
}

public func VRConTakeBought(player: ref<GameObject>) -> ItemID {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  let itemID: ItemID;
  if !IsDefined(puppet) {
    return ItemID.None();
  }
  itemID = puppet.m_vrConBought;
  puppet.m_vrConBought = ItemID.None();
  if !ItemID.IsValid(itemID) || VRConKind(itemID) == 0 {
    return ItemID.None();
  }
  if GameInstance.GetTransactionSystem(puppet.GetGame()).GetItemQuantity(puppet, itemID) <= 0 {
    return ItemID.None();
  }
  return itemID;
}

@wrapMethod(MarketSystem)
private func OnBuyRequest(request: ref<BuyRequest>) -> Void {
  let player: ref<PlayerPuppet>;
  let i: Int32 = 0;
  wrappedMethod(request);
  if !IsDefined(request) || !IsDefined(request.owner) {
    return;
  }
  if !IsDefined(request.owner as ScriptedPuppet) {
    return;
  }
  player = GetPlayer(request.owner.GetGame());
  if !IsDefined(player) {
    return;
  }
  while i < ArraySize(request.items) {
    if VRConKind(request.items[i].itemID) != 0 {
      player.m_vrConBought = request.items[i].itemID;
    }
    i += 1;
  }
}

@wrapMethod(ConsumeAction)
public func CompleteAction(gameInstance: GameInstance) -> Void {
  VRConMarkItem(GetPlayer(gameInstance));
  wrappedMethod(gameInstance);
}

@wrapMethod(PlayerPuppet)
protected cb func OnStatusEffectApplied(evt: ref<ApplyStatusEffectEvent>) -> Bool {
  let result: Bool = wrappedMethod(evt);
  let kind: Int32 = 0;
  let now: Float;
  let id: TweakDBID;
  if !IsDefined(evt) || !IsDefined(evt.staticData) || evt.isAppliedOnSpawn {
    return result;
  }
  id = evt.staticData.GetID();
  if Equals(id, t"BaseStatusEffect.Drunk") {
    kind = 3;
  } else {
    if Equals(id, t"BaseStatusEffect.Sated") {
      kind = 2;
    } else {
      if Equals(id, t"BaseStatusEffect.WellFed") {
        kind = 1;
      }
    }
  }
  if kind == 0 {
    return result;
  }
  now = VRConNow(this.GetGame());
  if this.m_vrConItemAt > 0.0 && now >= this.m_vrConItemAt && now - this.m_vrConItemAt < 1.5 {
    return result;
  }
  this.m_vrConScene = kind;
  this.m_vrConSceneAt = now;
  return result;
}
