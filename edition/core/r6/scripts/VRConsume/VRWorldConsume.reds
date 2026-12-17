module VRConsume

// Only the explicit Eat, Drink and Consume loot choices go through this bridge.
// The game still handles acquisition. The same action as the wheel spends one
// unit on physical use. These fields do not persist across saves.
@addField(PlayerPuppet)
public let m_vrConWorldItem: ItemID;

@addField(PlayerPuppet)
public let m_vrConWorldAt: Float;

@addField(PlayerPuppet)
public let m_vrConReaderUntil: Float;

public func VRConWorldPending(player: ref<GameObject>) -> ItemID {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  let now: Float;
  if !IsDefined(puppet) {
    return ItemID.None();
  }
  now = VRConNow(puppet.GetGame());
  puppet.m_vrConReaderUntil = now + 2.0;
  if now < puppet.m_vrConWorldAt || now - puppet.m_vrConWorldAt > 12.0 {
    puppet.m_vrConWorldItem = ItemID.None();
  }
  return puppet.m_vrConWorldItem;
}

public func VRConWorldTaken(player: ref<GameObject>, itemID: ItemID) -> Void {
  let puppet: ref<PlayerPuppet> = player as PlayerPuppet;
  if IsDefined(puppet) && puppet.m_vrConWorldItem == itemID {
    puppet.m_vrConWorldItem = ItemID.None();
  }
}

// Physical pull. A loose drop that exposes no transaction stock needs
// its own native Take prompt (0). A refused transfer must never be retried
// through a second input (-1). Success still needs a player count receipt.
public func VRConPull(player: ref<GameObject>, source: ref<GameObject>, itemID: ItemID) -> Int32 {
  let ts: ref<TransactionSystem>;
  if !IsDefined(player) || !IsDefined(source) || !Equals(player, GetPlayer(source.GetGame())) ||
     Equals(source.GetEntityID(), player.GetEntityID()) || VRConKind(itemID) == 0 {
    return -1;
  }
  ts = GameInstance.GetTransactionSystem(player.GetGame());
  if ts.GetItemQuantity(source, itemID) <= 0 {
    return 0;
  }
  if ts.TransferItem(source, player, itemID, 1) {
    return 1;
  }
  return -1;
}

@wrapMethod(RPGManager)
public final static func ConsumeItem(obj: wref<GameObject>, evt: ref<InteractionChoiceEvent>) -> Bool {
  let choice: LootChoiceActionWrapper;
  let player: ref<PlayerPuppet>;
  let ts: ref<TransactionSystem>;
  let amount: Int32;
  let now: Float;
  if !IsDefined(obj) || !IsDefined(evt) {
    return wrappedMethod(obj, evt);
  }
  player = evt.activator as PlayerPuppet;
  if !IsDefined(player) || !Equals(player, GetPlayer(obj.GetGame())) || Equals(obj.GetEntityID(), player.GetEntityID()) {
    return wrappedMethod(obj, evt);
  }
  now = VRConNow(player.GetGame());
  if player.m_vrConReaderUntil <= now || player.m_vrConReaderUntil > now + 2.0 {
    return wrappedMethod(obj, evt);
  }
  choice = LootChoiceActionWrapper.Unwrap(evt);
  if !LootChoiceActionWrapper.IsValid(choice) ||
     (!Equals(choice.action, n"Consume") && !Equals(choice.action, n"Eat") && !Equals(choice.action, n"Drink")) ||
     VRConKind(choice.itemId) == 0 {
    return wrappedMethod(obj, evt);
  }
  ts = GameInstance.GetTransactionSystem(player.GetGame());
  amount = ts.GetItemQuantity(obj, choice.itemId);
  // Keep the stack transfer used by the original choice. Never run the
  // immediate consume action after a failed or repeated transfer.
  if amount > 0 && ts.TransferItem(obj, player, choice.itemId, amount) {
    player.m_vrConWorldItem = choice.itemId;
    player.m_vrConWorldAt = now;
  }
  return true;
}

// The base game's OnItemAddedToInventory calls ConsumeItem(..., true)
// immediately for a permanent upgrade. Defer only that nested call while
// the VR reader is live. Retain all other inventory callbacks, the vendor
// and world draw paths, and the game's own permanent-bonus calculation.
@addField(PlayerPuppet)
private let m_vrConGrant: ItemID;

@wrapMethod(PlayerPuppet)
protected cb func OnItemAddedToInventory(evt: ref<ItemAddedEvent>) -> Bool {
  let previous: ItemID = this.m_vrConGrant;
  let result: Bool;
  let record: TweakDBID;
  let now: Float;
  this.m_vrConGrant = ItemID.None();
  if IsDefined(evt) && ItemID.IsValid(evt.itemID) {
    record = ItemID.GetTDBID(evt.itemID);
    if Equals(record, t"Items.PermanentHealthFood") ||
       Equals(record, t"Items.PermanentMemoryRegenFood") ||
       Equals(record, t"Items.PermanentStaminaRegenFood") {
      now = VRConNow(this.GetGame());
      if this.m_vrConReaderUntil > now && this.m_vrConReaderUntil <= now + 2.0 {
        this.m_vrConGrant = evt.itemID;
      }
    }
  }
  result = wrappedMethod(evt);
  this.m_vrConGrant = previous;
  return result;
}

@addMethod(PlayerPuppet)
public final func VRConDefersGrant(id: ItemID) -> Bool {
  return ItemID.IsValid(this.m_vrConGrant) && this.m_vrConGrant == id;
}

@wrapMethod(ItemActionsHelper)
public final static func ConsumeItem(executor: wref<GameObject>, itemID: ItemID, fromInventory: Bool) -> Void {
  let player: ref<PlayerPuppet> = executor as PlayerPuppet;
  if fromInventory && IsDefined(player) && player.VRConDefersGrant(itemID) {
    return;
  }
  wrappedMethod(executor, itemID, fromInventory);
}
