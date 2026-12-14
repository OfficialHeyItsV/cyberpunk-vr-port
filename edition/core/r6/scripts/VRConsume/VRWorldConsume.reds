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
