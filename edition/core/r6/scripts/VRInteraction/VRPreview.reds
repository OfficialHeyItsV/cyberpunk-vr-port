// The flat preview chooses the centre of the camera. The provider overload
// lets the game's own effect follow an animated entity in first person.
// Keep the original path for teardown, other preview types and scene actors.
@wrapMethod(DefaultTransition)
protected final func ShowAttackPreview(showIfAiming: Bool, weaponObject: ref<WeaponObject>, scriptInterface: ref<StateGameScriptInterface>, stateContext: ref<StateContext>) -> Void {
  let record: ref<WeaponItem_Record>;
  let stats: ref<StatsSystem>;
  let preview: ref<IAttack>;
  let pos: ref<IPositionProvider>;
  let orientation: ref<IOrientationProvider>;
  let localRotation: Quaternion;
  let distance: Float;
  let player: ref<PlayerPuppet>;
  if showIfAiming && IsDefined(weaponObject) && stateContext.IsStateActive(n"UpperBody", n"aimingState") {
    player = scriptInterface.executionOwner as PlayerPuppet;
    record = weaponObject.GetWeaponRecord();
    if IsDefined(player) && Equals(player, scriptInterface.GetPlayerSystem().GetLocalPlayerMainGameObject())
        && !IsDefined(player.GetMountedVehicle()) && IsDefined(record)
        && NotEquals(record.PreviewEffectName(), n"None") && Equals(record.PreviewEffectTag(), n"ricochet") {
      stats = scriptInterface.GetStatsSystem();
      preview = weaponObject.GetCurrentAttack();
      if IsDefined(preview) && IsDefined(stats)
          && stats.GetStatValue(Cast<StatsObjectID>(player.GetEntityID()), gamedataStatType.CanSeeRicochetVisuals) > 0.00
          && stats.GetStatValue(Cast<StatsObjectID>(weaponObject.GetEntityID()), gamedataStatType.RicochetCount) > 0.00 {
        pos = IPositionProvider.CreateSlotPositionProvider(weaponObject, n"Muzzle");
        localRotation = Quaternion.Conjugate(weaponObject.GetWorldOrientation()) * Transform.GetOrientation(weaponObject.GetMuzzleSlotWorldTransform());
        orientation = IOrientationProvider.CreateEntityOrientationProvider(null, n"None", weaponObject, localRotation);
        if IsDefined(pos) && IsDefined(orientation) {
          distance = stats.GetStatValue(Cast<StatsObjectID>(weaponObject.GetEntityID()), gamedataStatType.Range);
          if distance <= 0.00 {
            distance = 200.00;
          };
          preview.SetVehicleWeaponPreviewActive(true, pos, orientation, distance, 0.00, 0u, false, 1.00);
          return;
        };
      };
    };
  };
  wrappedMethod(showIfAiming, weaponObject, scriptInterface, stateContext);
}
