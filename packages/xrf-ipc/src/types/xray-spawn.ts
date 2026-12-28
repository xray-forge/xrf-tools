// Auto-generated rust bindings. Do not edit it manually.

import { Affine3d, Sphere, Vector3d } from "#/types/xrf-math";

/** Every `type` the `ActorPhysicsState` union is told apart by, so a switch or a comparison names one. */
export enum EActorPhysicsState {
  /** No saved body. */
  ABSENT = "Absent",
  /** A living body, `m_AliveState`, in packet order. */
  ALIVE = "Alive",
  /**
   * A dead body, `m_DeadBodyData` (`CActor::net_ExportDeadBody`): the low and high corners the bones are quantised
   * within, then `bone_data_size` bytes for each of `bone_count` bones.
   */
  DEAD = "Dead",
}

/**
 * Body saved in an actor's update packet after a `u16` count (`CSE_ALifeCreatureActor::UPDATE_Write`): 0 for none, 1
 * for a living body, more for the bones of a dead one.
 */
export type ActorPhysicsState =
  /** No saved body. */
  | { type: "Absent" }
  /** A living body, `m_AliveState`, in packet order. */
  | {
      type: "Alive";
      /** Enabled flag of the body, one byte. */
      enabled: number;
      angularVelocity: [RawFloat, RawFloat, RawFloat];
      linearVelocity: [RawFloat, RawFloat, RawFloat];
      force: [RawFloat, RawFloat, RawFloat];
      torque: [RawFloat, RawFloat, RawFloat];
      position: [RawFloat, RawFloat, RawFloat];
      /** Orientation quaternion as x, y, z and w. */
      rotation: [RawFloat, RawFloat, RawFloat, RawFloat];
    }
  /**
   * A dead body, `m_DeadBodyData` (`CActor::net_ExportDeadBody`): the low and high corners the bones are quantised
   * within, then `bone_data_size` bytes for each of `bone_count` bones.
   */
  | {
      type: "Dead";
      boneCount: number;
      boneDataSize: number;
      lowCorner: [RawFloat, RawFloat, RawFloat];
      highCorner: [RawFloat, RawFloat, RawFloat];
      bones: Array<number>;
    };

export type AlifeActor = {
  base: AlifeObjectActor;
  /** Script class field, saved by `se_actor`. */
  startPositionFilled: number;
};

export type AlifeAnomalousZone = {
  base: AlifeObjectAnomalyZone;
  lastSpawnTime: LastSpawnTime;
};

/**
 * The actor as Clear Sky's script class `se_actor` saves it (`se_actor.script`).
 *
 * After the server class's fields, the spawn packet adds the random task manager, the squads' id generator and the
 * minigames manager, each under its own save marker and all under the actor's. The update packet adds nothing.
 *
 * The task manager (`CRandomTask:save`, `task_manager.script`) also saves tasks, rewards and upgrade tasks. A spawn
 * holds none, so a non-zero count is refused.
 */
export type AlifeClearSkyActor = {
  base: AlifeObjectActor;
  /** Id generator of the task manager. */
  taskIds: ClearSkyObjectCollection;
  /** Id generator of the simulation board, used for squads. */
  squadIds: ClearSkyObjectCollection;
  minigames: Array<ClearSkyMinigame>;
};

/**
 * A monster as Clear Sky's script class `se_monster` saves it (`se_monster.script`).
 *
 * After the server class's fields, the spawn packet adds the job's online state, the squad and the forced online flag,
 * without a save marker. The update packet adds nothing.
 */
export type AlifeClearSkyMonster = {
  base: AlifeObjectMonsterBase;
  jobOnline: ClearSkyJobOnline;
  /** Squad id, `squad_id` saved with `tostring`; `None` for `nil`. */
  squadId: string | null;
  /** Whether the simulation forces the monster online, `sim_forced_online`, a `w_bool`. */
  simForcedOnline: number;
};

/**
 * A faction as Clear Sky's script class `se_sim_faction` saves it (`sim_faction.script`, class id `SFACTION`).
 *
 * After the smart zone's fields, the spawn packet adds the player flag, the start position flag, the expansion level,
 * the last spawn time and four tables (squad targets, random tasks, attack counts, squads), under a save marker.
 *
 * A spawn holds a `nil` time, which `utils.w_CTime` of Clear Sky writes as a lone 255, and four empty tables; any
 * other value is refused.
 */
export type AlifeClearSkySimFaction = {
  base: AlifeSmartZone;
  /** Whether the player leads the faction, `community_player`, a `w_bool`. */
  communityPlayer: number;
  /** `start_position_filled`, a `w_bool`. */
  startPositionFilled: number;
  currentExpansionLevel: number;
};

/**
 * A smart terrain as Clear Sky's script class `se_smart_terrain` saves it (`smart_terrain.script`).
 *
 * After the smart zone's fields, the spawn packet adds the combat manager, the stalkers' jobs and the death times of
 * jobs, under a save marker. A spawn holds no jobs or death times, so a non-zero count is refused.
 */
export type AlifeClearSkySmartTerrain = {
  base: AlifeSmartZone;
  combatManager: ClearSkyCombatManager;
};

/**
 * A stalker as Clear Sky's script class `se_stalker` saves it (`se_stalker.script`).
 *
 * After the server class's fields, the spawn packet adds the job's online state, the loot flag, the squad and the
 * forced online flag, without a save marker. The update packet adds nothing.
 */
export type AlifeClearSkyStalker = {
  base: AlifeObjectHumanStalker;
  jobOnline: ClearSkyJobOnline;
  /** Whether the death manager already dropped the corpse's loot, `w_bool` of `death_droped`; zero for a new object. */
  lootDropped: number;
  /** Squad id, `squad_id` saved with `tostring`; `None` for `nil`. */
  squadId: string | null;
  /** Whether the simulation forces the stalker online, `sim_forced_online`, a `w_bool`. */
  simForcedOnline: number;
};

export type AlifeGraphPoint = {
  connectionPointName: string;
  connectionLevelName: string;
  location0: number;
  location1: number;
  location2: number;
  location3: number;
};

export type AlifeLevelChanger = {
  base: AlifeObjectSpaceRestrictor;
  destGameVertexId: GameVertexId;
  destLevelVertexId: number;
  destPosition: Vector3d;
  destDirection: Vector3d;
  destLevelName: string;
  destGraphPoint: string;
  silentMode: number;
  /** Script class fields, saved by `se_level_changer` (`LevelChanger` in xrf-engine). */
  enabled: number;
  hint: string;
};

/**
 * A monster as its script class `se_monster` saves it (`Monster.ts` in xrf-engine).
 *
 * The spawn packet adds the offline state after the server class's fields, without a save marker; the update packet
 * adds nothing. The write order must match `STATE_Write` in xrf-engine's
 * `src/engine/core/objects/creature/Monster.ts`.
 */
export type AlifeMonster = {
  base: AlifeObjectMonsterBase;
  offlineState: OfflineObjectState;
};

/**
 * An object of a spawn set (`all.spawn`), stored as two chunks with a `u16` length each.
 *
 * The spawn packet holds the header and the class's spawn fields; the update packet holds the class's update fields.
 */
export type AlifeObject = {
  clsid: ClsId;
  /**
   * Class payload with the fields of both packets. The engine applies the update packet after the spawn packet, so its
   * value wins when both store a field.
   */
  inherited: AlifeObjectInherited;
} & SpawnPacketHeader;

/** Fields every ALife object shares (`CSE_ALifeObject`). */
export type AlifeObjectAbstract = {
  gameVertexId: GameVertexId;
  distance: number | null;
  directControl: number;
  levelVertexId: number;
  flags: number;
  customData: string;
  storyId: number;
  spawnStoryId: number;
};

/**
 * The actor, `CSE_ALifeCreatureActor`: a creature and a trader with a skeleton.
 *
 * The update packet holds the creature's fields, then the actor's movement and saved body.
 */
export type AlifeObjectActor = {
  base: AlifeObjectCreature;
  trader: AlifeObjectTraderAbstract;
  skeleton: AlifeObjectSkeleton;
  holderId: number;
  /** Movement state flags, `mstate`. */
  updateMovementState: number;
  updateAcceleration: ScaledDirection;
  updateVelocity: ScaledDirection;
  updateRadiation: number | null;
  /** Active weapon slot, `weapon`. */
  updateWeapon: number;
  updateBody: ActorPhysicsState;
};

export type AlifeObjectAnomalyZone = {
  base: AlifeObjectCustomZone;
  offlineInteractiveRadius: number | null;
  artefactSpawnCount: number;
  artefactPositionOffset: number;
};

export type AlifeObjectBreakable = {
  base: AlifeObjectDynamicVisual;
  health: number | null;
};

export type AlifeObjectCar = {
  base: AlifeObjectDynamicVisual;
  skeleton: AlifeObjectSkeleton;
  health: number | null;
};

/**
 * A climbable object, `CSE_ALifeObjectClimable`. Packets up to spawn version 126 store no game material, so it takes
 * the constructor's `materials\fake_ladders`.
 */
export type AlifeObjectClimable = {
  base: AlifeObjectShape;
  gameMaterial: string;
};

/**
 * A creature, `CSE_ALifeCreatureAbstract`.
 *
 * The update packet repeats health, team, squad and group and adds the position and torso direction. The engine reads
 * it over the spawn packet, so a creature starts where its update packet says.
 */
export type AlifeObjectCreature = {
  base: AlifeObjectDynamicVisual;
  team: number;
  squad: number;
  group: number;
  health: number | null;
  dynamicOutRestrictions: Array<number>;
  dynamicInRestrictions: Array<number>;
  killerId: number;
  gameDeathTime: number;
  updateHealth: number | null;
  updateTimestamp: number;
  updateFlags: number;
  /** Position, `o_Position`. */
  updatePosition: Vector3d;
  /** Heading of the model, `o_model`. */
  updateModelYaw: number | null;
  /** Heading of the torso, `o_torso.yaw`; y of the spawn packet's direction. */
  updateTorsoYaw: number | null;
  /** Pitch of the torso, `o_torso.pitch`; x of the spawn packet's direction. */
  updateTorsoPitch: number | null;
  updateTorsoRoll: number | null;
  updateTeam: number;
  updateSquad: number;
  updateGroup: number;
};

export type AlifeObjectCustomZone = {
  base: AlifeObjectSpaceRestrictor;
  maxPower: number | null;
  ownerId: number;
  enabledTime: number;
  disabledTime: number;
  startTimeShift: number;
};

export type AlifeObjectDynamic = {
  base: AlifeObjectAbstract;
};

export type AlifeObjectDynamicVisual = {
  base: AlifeObjectAbstract;
  visualName: string;
  visualFlags: number;
};

export type AlifeObjectHangingLamp = {
  base: AlifeObjectDynamicVisual;
  skeleton: AlifeObjectSkeleton;
  mainColor: number;
  mainBrightness: number | null;
  colorAnimator: string;
  mainRange: number | null;
  lightFlags: number;
  startupAnimation: string;
  fixedBones: string;
  health: number | null;
  virtualSize: number | null;
  ambientRadius: number | null;
  ambientPower: number | null;
  ambientTexture: string;
  lightTexture: string;
  lightBone: string;
  spotConeAngle: number | null;
  glowTexture: string;
  glowRadius: number | null;
  lightAmbientBone: string;
  volumetricQuality: number | null;
  volumetricIntensity: number | null;
  volumetricDistance: number | null;
};

export type AlifeObjectHelicopter = {
  base: AlifeObjectDynamicVisual;
  motion: AlifeObjectMotion;
  skeleton: AlifeObjectSkeleton;
  startupAnimation: string;
  engineSound: string;
};

/**
 * A human, `CSE_ALifeHumanAbstract`: a trader and a monster, in that order.
 *
 * Unlike the actor's, the spawn packet opens with the trader's fields. The monster's fields follow, then the equipment
 * and weapon preferences the human brain picks at random. The update packet is the monster's.
 */
export type AlifeObjectHumanAbstract = {
  trader: AlifeObjectTraderAbstract;
  base: AlifeObjectMonsterAbstract;
  /** `CALifeHumanBrain::m_cpEquipmentPreferences`; the SDK writes five values in `0..3`. */
  equipmentPreferences: Array<number>;
  /** `CALifeHumanBrain::m_cpMainWeaponPreferences`; the SDK writes four values in `0..3`. */
  mainWeaponPreferences: Array<number>;
};

/** A stalker, `CSE_ALifeHumanStalker`: a human with a physics skeleton. The update packet ends with the start dialog. */
export type AlifeObjectHumanStalker = {
  base: AlifeObjectHumanAbstract;
  skeleton: AlifeObjectSkeleton;
  /** Start dialog, `m_start_dialog`, stored only in the update packet; empty for the default. */
  updateStartDialog: string;
};

/** Every `type` the `AlifeObjectInherited` union is told apart by, so a switch or a comparison names one. */
export enum EAlifeObjectInherited {
  SE_ACTOR = "SeActor",
  SE_STALKER = "SeStalker",
  SE_MONSTER = "SeMonster",
  CSE_ALIFE_OBJECT_BREAKABLE = "CseAlifeObjectBreakable",
  CSE_ALIFE_OBJECT_CLIMABLE = "CseAlifeObjectClimable",
  CSE_ALIFE_GRAPH_POINT = "CseAlifeGraphPoint",
  CSE_ALIFE_SPACE_RESTRICTOR = "CseAlifeSpaceRestrictor",
  SE_SMART_COVER = "SeSmartCover",
  CSE_ALIFE_ANOMALOUS_ZONE = "CseAlifeAnomalousZone",
  CSE_ALIFE_TORRID_ZONE = "CseAlifeTorridZone",
  SE_SMART_TERRAIN = "SeSmartTerrain",
  SE_LEVEL_CHANGER = "SeLevelChanger",
  CSE_ALIFE_TEAM_BASE_ZONE = "CseAlifeTeamBaseZone",
  CSE_ALIFE_ZONE_VISUAL = "CseAlifeZoneVisual",
  CSE_ALIFE_CAR = "CseAlifeCar",
  CSE_ALIFE_TRADER = "CseAlifeTrader",
  CSE_ALIFE_OBJECT_PHYSIC = "CseAlifeObjectPhysic",
  CSE_ALIFE_HELICOPTER = "CseAlifeHelicopter",
  CSE_ALIFE_INVENTORY_BOX = "CseAlifeInventoryBox",
  CSE_ALIFE_OBJECT_HANGING_LAMP = "CseAlifeObjectHangingLamp",
  CSE_ALIFE_ITEM = "CseAlifeItem",
  CSE_ALIFE_ITEM_EXPLOSIVE = "CseAlifeItemExplosive",
  CSE_ALIFE_ITEM_PDA = "CseAlifeItemPda",
  CSE_ALIFE_ITEM_AMMO = "CseAlifeItemAmmo",
  CSE_ALIFE_ITEM_GRENADE = "CseAlifeItemGrenade",
  CSE_ALIFE_ITEM_ARTEFACT = "CseAlifeItemArtefact",
  CSE_ALIFE_ITEM_WEAPON = "CseAlifeItemWeapon",
  CSE_ALIFE_ITEM_DETECTOR = "CseAlifeItemDetector",
  CSE_ALIFE_ITEM_HELMET = "CseAlifeItemHelmet",
  CSE_ALIFE_ITEM_CUSTOM_OUTFIT = "CseAlifeItemCustomOutfit",
  CSE_ALIFE_ITEM_WEAPON_SHOTGUN = "CseAlifeItemWeaponShotgun",
  CSE_ALIFE_ITEM_WEAPON_MAGAZINED = "CseAlifeItemWeaponMagazined",
  CSE_ALIFE_ITEM_WEAPON_MAGAZINED_W_GL = "CseAlifeItemWeaponMagazinedWGl",
  CSE_ALIFE_ITEM_BOLT = "CseAlifeItemBolt",
  CSE_ALIFE_ITEM_TORCH = "CseAlifeItemTorch",
  CSE_ALIFE_ITEM_DOCUMENT = "CseAlifeItemDocument",
  CSE_ALIFE_CREATURE_CROW = "CseAlifeCreatureCrow",
  CSE_ALIFE_CREATURE_PHANTOM = "CseAlifeCreaturePhantom",
  CSE_ALIFE_DYNAMIC_OBJECT_VISUAL = "CseAlifeDynamicObjectVisual",
  CSE_ALIFE_OBJECT_PROJECTOR = "CseAlifeObjectProjector",
  CSE_ALIFE_PH_SKELETON_OBJECT = "CseAlifePhSkeletonObject",
  CSE_ALIFE_STATIONARY_M_GUN = "CseAlifeStationaryMGun",
  SIM_SQUAD_SCRIPTED = "SimSquadScripted",
  CLEAR_SKY_SE_ACTOR = "ClearSkySeActor",
  CLEAR_SKY_SE_STALKER = "ClearSkySeStalker",
  CLEAR_SKY_SE_MONSTER = "ClearSkySeMonster",
  CLEAR_SKY_SE_SMART_TERRAIN = "ClearSkySeSmartTerrain",
  CLEAR_SKY_SE_SIM_FACTION = "ClearSkySeSimFaction",
}

export type AlifeObjectInherited =
  | ({
      type: "SeActor";
    } & AlifeActor)
  | ({
      type: "SeStalker";
    } & AlifeStalker)
  | ({
      type: "SeMonster";
    } & AlifeMonster)
  | ({
      type: "CseAlifeObjectBreakable";
    } & AlifeObjectBreakable)
  | ({
      type: "CseAlifeObjectClimable";
    } & AlifeObjectClimable)
  | ({
      type: "CseAlifeGraphPoint";
    } & AlifeGraphPoint)
  | ({
      type: "CseAlifeSpaceRestrictor";
    } & AlifeObjectSpaceRestrictor)
  | ({
      type: "SeSmartCover";
    } & AlifeSmartCover)
  | ({
      type: "CseAlifeAnomalousZone";
    } & AlifeAnomalousZone)
  | ({
      type: "CseAlifeTorridZone";
    } & AlifeObjectTorridZone)
  | ({
      type: "SeSmartTerrain";
    } & AlifeSmartTerrain)
  | ({
      type: "SeLevelChanger";
    } & AlifeLevelChanger)
  | ({
      type: "CseAlifeTeamBaseZone";
    } & AlifeTeamBaseZone)
  | ({
      type: "CseAlifeZoneVisual";
    } & AlifeZoneVisual)
  | ({
      type: "CseAlifeCar";
    } & AlifeObjectCar)
  | ({
      type: "CseAlifeTrader";
    } & AlifeObjectTrader)
  | ({
      type: "CseAlifeObjectPhysic";
    } & AlifeObjectPhysic)
  | ({
      type: "CseAlifeHelicopter";
    } & AlifeObjectHelicopter)
  | ({
      type: "CseAlifeInventoryBox";
    } & AlifeObjectInventoryBox)
  | ({
      type: "CseAlifeObjectHangingLamp";
    } & AlifeObjectHangingLamp)
  | ({
      type: "CseAlifeItem";
    } & AlifeObjectItem)
  | ({
      type: "CseAlifeItemExplosive";
    } & AlifeObjectItemExplosive)
  | ({
      type: "CseAlifeItemPda";
    } & AlifeObjectItemPda)
  | ({
      type: "CseAlifeItemAmmo";
    } & AlifeObjectItemAmmo)
  | ({
      type: "CseAlifeItemGrenade";
    } & AlifeObjectItemGrenade)
  | ({
      type: "CseAlifeItemArtefact";
    } & AlifeObjectItemArtefact)
  | ({
      type: "CseAlifeItemWeapon";
    } & AlifeObjectItemWeapon)
  | ({
      type: "CseAlifeItemDetector";
    } & AlifeObjectItemDetector)
  | ({
      type: "CseAlifeItemHelmet";
    } & AlifeObjectItemHelmet)
  | ({
      type: "CseAlifeItemCustomOutfit";
    } & AlifeObjectItemCustomOutfit)
  | ({
      type: "CseAlifeItemWeaponShotgun";
    } & AlifeObjectItemWeaponShotgun)
  | ({
      type: "CseAlifeItemWeaponMagazined";
    } & AlifeObjectItemWeaponMagazined)
  | ({
      type: "CseAlifeItemWeaponMagazinedWGl";
    } & AlifeObjectItemWeaponMagazinedWgl)
  | ({
      type: "CseAlifeItemBolt";
    } & AlifeObjectItem)
  | ({
      type: "CseAlifeItemTorch";
    } & AlifeObjectItemTorch)
  | ({
      type: "CseAlifeItemDocument";
    } & AlifeObjectItemDocument)
  | ({
      type: "CseAlifeCreatureCrow";
    } & AlifeObjectCreature)
  | ({
      type: "CseAlifeCreaturePhantom";
    } & AlifeObjectCreature)
  | ({
      type: "CseAlifeDynamicObjectVisual";
    } & AlifeObjectDynamicVisual)
  | ({
      type: "CseAlifeObjectProjector";
    } & AlifeObjectDynamicVisual)
  | ({
      type: "CseAlifePhSkeletonObject";
    } & AlifeObjectPhSkeletonObject)
  | ({
      type: "CseAlifeStationaryMGun";
    } & AlifeObjectStationaryMgun)
  | ({
      type: "SimSquadScripted";
    } & AlifeSquad)
  | ({
      type: "ClearSkySeActor";
    } & AlifeClearSkyActor)
  | ({
      type: "ClearSkySeStalker";
    } & AlifeClearSkyStalker)
  | ({
      type: "ClearSkySeMonster";
    } & AlifeClearSkyMonster)
  | ({
      type: "ClearSkySeSmartTerrain";
    } & AlifeClearSkySmartTerrain)
  | ({
      type: "ClearSkySeSimFaction";
    } & AlifeClearSkySimFaction);

/**
 * An inventory box, `CSE_ALifeInventoryBox`. Packets up to spawn version 124 store none of its own fields, so they
 * take the constructor's values: can take, not closed, `inventory_box_use` tip.
 */
export type AlifeObjectInventoryBox = {
  base: AlifeObjectDynamicVisual;
  canTake: number;
  isClosed: number;
  tip: string;
};

/**
 * An item, `CSE_ALifeItem`: a dynamic visual and an inventory item. Packets up to spawn version 123 store no upgrades,
 * so the list is empty.
 */
export type AlifeObjectItem = {
  base: AlifeObjectDynamicVisual;
  condition: number | null;
  /** Installed upgrade sections (`CSE_ALifeInventoryItem::m_upgrades`). */
  upgrades: Array<string>;
  /** Physics state of the update packet. The engine moves the item to its position, over the spawn packet's. */
  updateState: PhysicsNetState | null;
};

export type AlifeObjectItemAmmo = {
  base: AlifeObjectItem;
  ammoLeft: number;
  /** Rounds left in the update packet, which the engine reads over `ammo_left`. */
  updateAmmoLeft: number;
};

/** An artefact, `CSE_ALifeItemArtefact`: an item with no fields of its own. */
export type AlifeObjectItemArtefact = {
  base: AlifeObjectItem;
};

/** An outfit, `CSE_ALifeItemCustomOutfit`. The update packet repeats the condition after the item's fields. */
export type AlifeObjectItemCustomOutfit = {
  base: AlifeObjectItem;
  /** Quantised condition of the update packet, which the engine reads over the spawn packet's. */
  updateCondition: number;
};

/** A detector, `CSE_ALifeItemDetector`: an item with no fields of its own. */
export type AlifeObjectItemDetector = {
  base: AlifeObjectItem;
};

/** A document, `CSE_ALifeItemDocument`: an item whose spawn packet ends with an info portion. */
export type AlifeObjectItemDocument = {
  base: AlifeObjectItem;
  /** Info portion given on reading, `m_wDoc`. */
  infoPortion: string;
};

/** An explosive, `CSE_ALifeItemExplosive`: an item with no fields of its own. */
export type AlifeObjectItemExplosive = {
  base: AlifeObjectItem;
};

/** A grenade, `CSE_ALifeItemGrenade`: an item with no fields of its own. */
export type AlifeObjectItemGrenade = {
  base: AlifeObjectItem;
};

/** A helmet, `CSE_ALifeItemHelmet`. The update packet repeats the condition after the item's fields. */
export type AlifeObjectItemHelmet = {
  base: AlifeObjectItem;
  /** Quantised condition of the update packet, which the engine reads over the spawn packet's. */
  updateCondition: number;
};

export type AlifeObjectItemPda = {
  base: AlifeObjectItem;
  owner: number;
  character: string;
  infoPortion: string;
};

/** A torch, `CSE_ALifeItemTorch`: an item whose update packet ends with a flags byte. */
export type AlifeObjectItemTorch = {
  base: AlifeObjectItem;
  /** `eTorchActive`, `eNightVisionActive` and `eAttached` in the three low bits. */
  updateFlags: number;
};

/**
 * A weapon, `CSE_ALifeItemWeapon`.
 *
 * The update packet repeats the loaded rounds, state, addons and ammo type; the engine reads them over the spawn
 * packet's, so the game starts with the update values. Spawn packets up to version 122 store no loaded grenades, which
 * then default to zero.
 */
export type AlifeObjectItemWeapon = {
  base: AlifeObjectItem;
  ammoCurrent: number;
  ammoElapsed: number;
  weaponState: number;
  addonFlags: number;
  ammoType: number;
  elapsedGrenades: number;
  /** Quantised condition of the update packet, which the engine reads over the spawn packet's. */
  updateCondition: number;
  updateWeaponFlags: number;
  updateAmmoElapsed: number;
  updateAddonFlags: number;
  updateAmmoType: number;
  updateWeaponState: number;
  /** `m_bZoom`, nonzero while aiming. */
  updateZoom: number;
};

export type AlifeObjectItemWeaponMagazined = {
  base: AlifeObjectItemWeapon;
  /** Selected fire mode, `m_u8CurFireMode`. */
  updateFireMode: number;
};

export type AlifeObjectItemWeaponMagazinedWgl = {
  base: AlifeObjectItemWeaponMagazined;
  /** `m_bGrenadeMode`, nonzero while the launcher is selected. */
  updateGrenadeMode: number;
};

/** A shotgun, `CSE_ALifeItemWeaponShotGun`: a magazined weapon with a list of loaded shells. */
export type AlifeObjectItemWeaponShotgun = {
  base: AlifeObjectItemWeaponMagazined;
  /** Ammo type of each loaded shell, `m_AmmoIDs`, stored after a count byte. */
  updateAmmoIds: Array<number>;
};

/**
 * A creature the alife simulation moves offline, `CSE_ALifeMonsterAbstract`: every monster and stalker.
 *
 * After the creature's fields, the spawn packet adds space restrictions and the smart terrain, and the update packet
 * adds the game graph edge being walked.
 */
export type AlifeObjectMonsterAbstract = {
  base: AlifeObjectCreature;
  /** Restrictors the creature may not leave, `m_out_space_restrictors`, as a comma-separated list of names. */
  outSpaceRestrictors: string;
  /** Restrictors the creature may not enter, `m_in_space_restrictors`. */
  inSpaceRestrictors: string;
  /** Smart terrain of the creature's job, `m_smart_terrain_id`; `u16::MAX` for none. */
  smartTerrainId: number;
  /** Whether the creature reached its smart terrain task, a C++ `bool` stored as one byte. */
  taskReached: number;
  /** Game vertex being walked to, `m_tNextGraphID`. */
  updateNextGameVertexId: GameVertexId;
  /** Game vertex being walked from, `m_tPrevGraphID`. */
  updatePreviousGameVertexId: GameVertexId;
  updateDistanceFromPoint: number | null;
  updateDistanceToPoint: number | null;
};

/**
 * A mutant, `CSE_ALifeMonsterBase`: a monster with a physics skeleton, the base of every monster class in Call of
 * Pripyat, the psy dog's phantom included. The update packet is the monster's.
 */
export type AlifeObjectMonsterBase = {
  base: AlifeObjectMonsterAbstract;
  skeleton: AlifeObjectSkeleton;
  /** Object the monster is bound to, `m_spec_object_id`, such as a phantom's psy dog; `u16::MAX` for none. */
  specObjectId: number;
};

export type AlifeObjectMotion = {
  motionName: string;
};

/**
 * A squad's server object, `CSE_ALifeOnlineOfflineGroup`: the alife object, then a `u32` count of members and their
 * object ids. The update packet is empty.
 */
export type AlifeObjectOnlineOfflineGroup = {
  base: AlifeObjectDynamic;
  /** Object ids of the members, `m_members`, assigned by the game on creation. */
  members: Array<number>;
};

/**
 * A physics skeleton object, `CSE_ALifePHSkeletonObject`: a visual with a physics skeleton, such as a corpse used as a
 * prop. The update packet is empty.
 */
export type AlifeObjectPhSkeletonObject = {
  base: AlifeObjectDynamicVisual;
  skeleton: AlifeObjectSkeleton;
};

export type AlifeObjectPhysic = {
  base: AlifeObjectDynamicVisual;
  skeleton: AlifeObjectSkeleton;
  physicType: number;
  mass: number | null;
  fixedBones: string;
  /**
   * Physics state of the update packet. Often uninitialised in vanilla spawns, since `CPhysicObject::net_Import` drops
   * it for a local object and a single player game never applies it.
   */
  updateState: PhysicsClosingState;
};

export type AlifeObjectShape = {
  base: AlifeObjectAbstract;
  shape: Array<Shape>;
};

export type AlifeObjectSkeleton = {
  /** Startup animation of the visual (`CSE_Visual::startup_animation`), read first by `CSE_PHSkeleton::STATE_Read`. */
  name: string;
  flags: number;
  sourceId: number;
};

/**
 * A smart cover, `CSE_SmartCover`. Packets below spawn version 128 have no `can_fire`, so the engine copies the combat
 * cover flag into it.
 */
export type AlifeObjectSmartCover = {
  base: AlifeObjectDynamic;
  shape: Array<Shape>;
  description: string;
  holdPositionTime: number | null;
  enterMinEnemyDistance: number | null;
  exitMinEnemyDistance: number | null;
  isCombatCover: number;
  canFire: number;
};

export type AlifeObjectSpaceRestrictor = {
  base: AlifeObjectAbstract;
  shape: Array<Shape>;
  restrictorType: number;
};

/**
 * A stationary machine gun, `CSE_ALifeStationaryMgun`: a visual whose update packet holds the firing flag and the aim.
 * The engine leaves both uninitialised in a new gun, so the aim is kept as raw bits.
 */
export type AlifeObjectStationaryMgun = {
  base: AlifeObjectDynamicVisual;
  /** Whether the gun fires, `m_bWorking`, one byte. */
  updateWorking: number;
  /** Direction to the enemy, `m_destEnemyDir`. */
  updateEnemyDirection: [RawFloat, RawFloat, RawFloat];
};

export type AlifeObjectTorridZone = {
  base: AlifeObjectCustomZone;
  motion: AlifeObjectMotion;
  lastSpawnTime: LastSpawnTime;
};

export type AlifeObjectTrader = {
  base: AlifeObjectDynamicVisual;
  trader: AlifeObjectTraderAbstract;
};

/**
 * Trading part of a trader, a human and the actor, `CSE_ALifeTraderAbstract`. Packets up to spawn version 124 store no
 * corpse access fields, so they take the constructor's values: can take, not closed.
 */
export type AlifeObjectTraderAbstract = {
  money: number;
  specificCharacter: string;
  traderFlags: number;
  characterProfile: string;
  communityIndex: number;
  rank: number;
  reputation: number;
  characterName: string;
  deadBodyCanTake: number;
  deadBodyClosed: number;
};

export type AlifeObjectVisual = {
  visualName: string;
  visualFlags: number;
};

/**
 * A smart cover as its script class `se_smart_cover` saves it.
 *
 * Packets below script version 9 store no last description or loopholes, so both are empty, as in `__init` of
 * `se_smart_cover.script`. Call of Pripyat's script fills them from smart cover descriptions, which no packet holds.
 */
export type AlifeSmartCover = {
  base: AlifeObjectSmartCover;
  lastDescription: string;
  loopholes: Array<AlifeSmartCoverLoophole>;
};

export type AlifeSmartCoverLoophole = {
  name: string;
  enabled: number;
};

export type AlifeSmartTerrain = {
  base: AlifeSmartZone;
  /**
   * Script class fields, saved by `se_smart_terrain` (`SmartTerrain` in xrf-engine): list counts and presence flags,
   * all zero in a compiled spawn.
   */
  arrivingObjectsCount: number;
  objectJobDescriptorsCount: number;
  deadObjectsInfosCount: number;
  smartTerrainActorControl: number;
  respawnPoint: number;
  stayingObjectsCount: number;
};

export type AlifeSmartZone = {
  base: AlifeObjectSpaceRestrictor;
};

/**
 * A squad as its script class `sim_squad_scripted` saves it (`Squad` in xrf-engine).
 *
 * The spawn packet adds four `tostring` strings closed by a save marker: the target, the respawn point, the respawn
 * section and the smart terrain. The update packet adds nothing.
 */
export type AlifeSquad = {
  base: AlifeObjectOnlineOfflineGroup;
  /** Object the squad moves to, `current_target_id`. */
  currentTargetId: number | null;
  /** Smart terrain that respawns the squad, `respawn_point_id`. */
  respawnPointId: number | null;
  /** Respawn section the squad came from, `respawn_point_prop_section`. */
  respawnPointSection: string | null;
  /** Smart terrain the squad is assigned to, `smart_id` (`assignedTerrainId` in xrf-engine). */
  assignedTerrainId: number | null;
};

/**
 * A stalker as its script class `se_stalker` saves it (`Stalker.ts` in xrf-engine).
 *
 * The spawn packet adds the offline state and the loot flag after the server class's fields, without a save marker;
 * the update packet adds nothing. The write order must match `STATE_Write` in xrf-engine's
 * `src/engine/core/objects/creature/Stalker.ts`.
 */
export type AlifeStalker = {
  base: AlifeObjectHumanStalker;
  offlineState: OfflineObjectState;
  /**
   * Whether the death manager already dropped the corpse's loot, `w_bool` of `death_droped` (`isCorpseLootDropped` in
   * xrf-engine); zero for a new object.
   */
  lootDropped: number;
};

/**
 * A multiplayer team's base, `CSE_ALifeTeamBaseZone` (`zone_team_base`, class `Z_TEAMBS`): a space restrictor with the
 * team that respawns and scores there.
 */
export type AlifeTeamBaseZone = {
  base: AlifeObjectSpaceRestrictor;
  /** Team, `m_team`; the Level Editor offers 0 to 16. */
  team: number;
};

export type AlifeZoneVisual = {
  base: AlifeObjectAnomalyZone;
  visual: AlifeObjectVisual;
  /** Idle animation of the zone (`CSE_Visual::startup_animation`). */
  idleAnimation: string;
  attackAnimation: string;
  lastSpawnTime: LastSpawnTime;
};

export type ArtefactSpawnPoint = {
  position: Vector3d;
  levelVertexId: number;
  distance: number | null;
};

/**
 * Combat state of a Clear Sky smart terrain: `CCombat_manager:save` with `CCover_manager:save` (`sim_combat.script`,
 * `cover_manager.script`), each under its own save marker.
 *
 * A spawn holds no squads in combat or forced online, no covers and no time the actor was last seen; any other value
 * is refused.
 */
export type ClearSkyCombatManager = {
  /** `actor_defence_come`, a `w_bool`. */
  actorDefenceCome: number;
  /** `combat_quest` as written; the constructor sets the text `nil`. */
  combatQuest: string;
  /** Task id, `u16::MAX` for none. */
  taskId: number;
  /** `see_actor_enemy`, saved with `tostring`; `None` for `nil`. */
  seeActorEnemy: string | null;
  /** `force_online`, a `w_bool`. */
  forceOnline: number;
  /** `is_valid` of the cover manager, a `w_bool`. */
  coverIsValid: number;
};

/**
 * State of the crow shooting minigame (`CMGCrowKiller:save`, `minigame_crowkiller.script`): the manager's parameters,
 * then the game's own counters, under a save marker.
 */
export type ClearSkyCrowKiller = {
  highscore: number;
  timer: number;
  /** Parameter `win`, a `w_bool`. */
  win: number;
  crowsToKill: Array<number>;
  moneyMultiplier: number;
  championMultiplier: number;
  selected: number;
  gameType: string;
  /** Game counter `high_score`. */
  currentHighScore: number;
  /** Game counter `timer`. */
  currentTimer: number;
  timeOut: number;
  killedCounter: number;
  /** Game value `win`, a `w_bool`. */
  currentWin: number;
};

/** Every `type` the `ClearSkyJobOnline` union is told apart by, so a switch or a comparison names one. */
export enum EClearSkyJobOnline {
  /** `true`, written as 0. */
  ONLINE = "Online",
  /** `false`, written as 1. */
  OFFLINE = "Offline",
  /** `nil`, written as 2: the job does not decide. */
  UNSET = "Unset",
  /** Condition list that decides, written as 3 and the list's text. */
  CONDLIST = "Condlist",
}

/**
 * Whether the job of a Clear Sky stalker or monster keeps it online, `job_online` of `se_stalker` and `se_monster`.
 *
 * Stored as a byte, with a condition list after a 3. The scripts read any byte past 2 as a condition list and write 3,
 * so only 0 to 3 are accepted. A spawn holds `Unset`.
 */
export type ClearSkyJobOnline =
  /** `true`, written as 0. */
  | { type: "Online" }
  /** `false`, written as 1. */
  | { type: "Offline" }
  /** `nil`, written as 2: the job does not decide. */
  | { type: "Unset" }
  /** Condition list that decides, written as 3 and the list's text. */
  | { type: "Condlist"; value: string };

/**
 * A minigame of Clear Sky's minigames manager (`CMinigames:save`, `minigames_manager.script`): its name, profile name
 * and state, then the game's own state.
 */
export type ClearSkyMinigame = {
  name: string;
  /** State in the manager: `valiable` (sic), `enabled`, `started` or `running`. */
  state: string;
  game: ClearSkyMinigameGame;
};

/** Every `type` the `ClearSkyMinigameGame` union is told apart by, so a switch or a comparison names one. */
export enum EClearSkyMinigameGame {
  CROW_KILLER = "CrowKiller",
  SHOOTING = "Shooting",
}

/**
 * Game of a Clear Sky minigame, selected by the profile name saved before its state. `CMinigames:load` creates only
 * these two, so any other profile is refused.
 */
export type ClearSkyMinigameGame =
  | ({
      type: "CrowKiller";
    } & ClearSkyCrowKiller)
  | ({
      type: "Shooting";
    } & ClearSkyShooting);

/**
 * An id generator of Clear Sky's scripts (`object_collection:save`, `object_collection.script`).
 *
 * Stores the id count, the last id, then the lists of freed and given ids, under a save marker. A spawn holds a
 * generator that gave no ids, so a non-empty list is refused.
 */
export type ClearSkyObjectCollection = {
  /** `m_count`. */
  count: number;
  /** `m_last_id`. */
  lastId: number;
};

/**
 * State of the shooting range minigame (`CMGShooting:save`, `minigame_shooting.script`): the manager's parameters, the
 * inventory taken from the actor and the game in progress, under a save marker.
 *
 * A spawn holds no targets, no taken inventory and a `nil` game; any other value is refused.
 */
export type ClearSkyShooting = {
  gameType: string;
  wpnType: string;
  /** Patrol path names, saved with `tostring`; `None` for `nil`. */
  standWay: string | null;
  lookWay: string | null;
  standWayBack: string | null;
  lookWayBack: string | null;
  /** Name of the target object; `None` for `nil`. */
  objName: string | null;
  win: ClearSkyShootingWin;
  distance: number;
  ammo: number;
  targetCounter: number;
  prevTime: number;
};

/** Every `type` the `ClearSkyShootingWin` union is told apart by, so a switch or a comparison names one. */
export enum EClearSkyShootingWin {
  FLAG = "Flag",
  COUNT = "Count",
}

/**
 * Parameter `win` of the shooting minigame, stored after a kind byte: 0 for a `w_bool`, 1 for a `u16` count. The
 * script reads any other kind as a count and writes 1, so other kinds are refused.
 */
export type ClearSkyShootingWin = { type: "Flag"; value: number } | { type: "Count"; value: number };

/**
 * Class id of a spawned object, set by the `class` key of its config section. `SpawnSectionClasses` maps sections to
 * class ids.
 */
export enum EClsId {
  AI_CROW = "AiCrow",
  AI_GRAPH = "AiGraph",
  AI_PHANT = "AiPhant",
  AI_STL_S = "AiStlS",
  AI_TRD_S = "AiTrdS",
  AMMO_S = "AmmoS",
  ARTEFACT = "Artefact",
  C_HLCP_S = "CHlcpS",
  D_FLARE = "DFlare",
  D_PDA = "DPda",
  DET_ADVA = "DetAdva",
  DET_ELIT = "DetElit",
  DET_SIMP = "DetSimp",
  DET_SCIE = "DetScie",
  E_HLMET = "EHlmet",
  E_STLK = "EStlk",
  GF1_S = "GF1S",
  G_FAKE = "GFake",
  G_RGD5_S = "GRgd5S",
  G_RPG7 = "GRpg7",
  II_ATTCH = "IIAttch",
  II_BOLT = "IIBolt",
  II_BTTCH = "IIBttch",
  II_DOC = "IIDoc",
  LVL_CHNG = "LvlChng",
  NW_ATTCH = "NwAttch",
  O_BRKBL = "OBrkbl",
  O_CLMBL = "OClmbl",
  O_DSTR_S = "ODstrS",
  O_PHYS_S = "OPhysS",
  O_SEARCH = "OSearch",
  ON_OFF_S = "OnOffS",
  P_SKELET = "PSkelet",
  S_ACTOR = "SActor",
  S_EXPLO = "SExplo",
  /** `SFACTION`, `se_sim_faction` of Clear Sky. */
  S_FACTION = "SFaction",
  S_FOOD = "SFood",
  S_INV_BOX = "SInvBox",
  SM209 = "SM209",
  SOG7_B = "SOG7B",
  S_PDA = "SPda",
  S_VOG25 = "SVog25",
  SCRIPT_ZN = "ScriptZn",
  SCRPT_ART = "ScrptArt",
  SCRPT_CAR = "ScrptCar",
  SCRPT_OBJ = "ScrptObj",
  SM_BLOOD = "SmBlood",
  SM_BOAR_W = "SmBoarW",
  SM_BURER = "SmBurer",
  SM_CAT_S = "SmCatS",
  SM_CHIMS = "SmChims",
  SM_CONTR = "SmContr",
  SM_DOG_F = "SmDogF",
  SM_DOG_P = "SmDogP",
  SM_DOG_S = "SmDogS",
  SM_FLESH = "SmFlesh",
  SM_GIANT = "SmGiant",
  SM_IZLOM = "SmIzlom",
  SM_P_DOG = "SmPDog",
  SM_POLTR = "SmPoltr",
  SM_RAT = "SmRat",
  SM_SNORK = "SmSnork",
  SM_TUSHK = "SmTushk",
  SM_ZOMBI = "SmZombi",
  SMRT_CS = "SmrtCS",
  SMRT_TRRN = "SmrtTrrn",
  SO_H_LAMP = "SoHLamp",
  SPC_RS_S = "SpcRsS",
  TORCH_S = "TorchS",
  WSTM_GUN = "WSTMGun",
  WP_AK74 = "WpAk74",
  WP_ASH_TG = "WpAshTG",
  WP_BM16 = "WpBM16",
  WP_BINOC = "WpBinoc",
  WP_G_LAUN = "WpGLaun",
  WP_GROZA = "WpGroza",
  WP_HPSA = "WpHPSA",
  WP_KNIFE = "WpKnife",
  WP_LR300 = "WpLR300",
  WP_PM = "WpPM",
  WP_RG6 = "WpRG6",
  WP_RPG7 = "WpRPG7",
  WP_SVD = "WpSVD",
  WP_SVU = "WpSVU",
  WP_SCOPE = "WpScope",
  WP_SILEN = "WpSilen",
  WP_VAL = "WpVAL",
  Z_ACID_F = "ZAcidF",
  Z_AMEBA = "ZAmeba",
  ZB_FUZZ = "ZBFuzz",
  ZC_FIRE = "ZCFire",
  Z_DEAD = "ZDead",
  Z_GALANT = "ZGalant",
  Z_MBALD = "ZMbald",
  Z_MINCER = "ZMincer",
  Z_NO_GRAV = "ZNoGrav",
  Z_RADIO = "ZRadio",
  Z_RUSTY_H = "ZRustyH",
  Z_TEAM_BS = "ZTeamBs",
  Z_TORRID = "ZTorrid",
  ZS_AMEBA = "ZsAmeba",
  ZS_B_FUZZ = "ZsBFuzz",
  ZS_GALAN = "ZsGalan",
  ZS_M_BALD = "ZsMBald",
  ZS_MINCE = "ZsMince",
  ZS_N_GRAV = "ZsNGrav",
  ZS_RADIO = "ZsRadio",
  ZS_TORRD = "ZsTorrd",
}

/** Every `EClsId` as the spelling it crosses IPC as, for a value no member has narrowed. */
export type ClsId = `${EClsId}`;

/**
 * Id of a game graph vertex, its index in the graph (`GameGraph::_GRAPH_ID`).
 *
 * Wider than the 16 bits a spawn file stores, which only the file's readers and writers convert.
 */
export type GameVertexId = number;

/**
 * Cross table of one level, `CGameLevelCrossTable`: a header naming the level and the game graph it was built for,
 * then one cell per AI node in node order.
 */
export type GraphCrossTable = {
  version: number;
  /** AI node count of the level, equal to the number of cells. */
  nodesCount: number;
  /** Game vertex count of the level. */
  verticesCount: number;
  levelGuid: string;
  gameGuid: string;
};

export type GraphEdge = {
  gameVertexId: GameVertexId;
  distance: number | null;
};

export type GraphHeader = {
  version: number;
  verticesCount: number;
  edgesCount: number;
  pointsCount: number;
  guid: string;
  levelsCount: number;
};

/** A level of the game graph (`GameGraph::SLevel::load`). */
export type GraphLevel = {
  name: string;
  offset: Vector3d;
  id: number;
  section: string;
  guid: string;
};

export type GraphLevelPoint = {
  position: Vector3d;
  levelVertexId: number;
  distance: number | null;
};

export type GraphVertex = {
  levelPoint: Vector3d;
  gamePoint: Vector3d;
  levelId: number;
  levelVertexId: number;
  vertexType: U32Bytes;
  edgesOffset: number;
  levelPointsOffset: number;
  edgesCount: number;
  levelPointsCount: number;
};

/** Every `type` the `LastSpawnTime` union is told apart by, so a switch or a comparison names one. */
export enum ELastSpawnTime {
  /** The packet ends after the server class's fields. */
  ABSENT = "Absent",
  /** A flag without a time. */
  UNSET = "Unset",
  /** A flag and a time. */
  SET = "Set",
}

/** Last spawn time the script class `se_zone_anom` appends after the server class's fields. */
export type LastSpawnTime =
  /** The packet ends after the server class's fields. */
  | { type: "Absent" }
  /** A flag without a time. */
  | { type: "Unset" }
  /** A flag and a time. */
  | { type: "Set"; value: Time };

/**
 * Offline state of a stalker or monster, saved by `se_stalker` and `se_monster` after the server class's fields.
 *
 * Two `tostring` strings without a save marker: the last level vertex and the active logic section. Both are `nil` for
 * a new object and in a compiled spawn.
 */
export type OfflineObjectState = {
  levelVertexId: number | null;
  activeSection: string | null;
};

/**
 * A patrol path (`CPatrolPathStorage::load`, `CPatrolPath::load_raw`), one chunk of the patrols list:
 *
 * - 0: metadata, the name.
 * - 1: data, made of three child chunks: 0 points count, 1 points, 2 links.
 */
export type Patrol = {
  name: string;
  points: Array<PatrolPoint>;
  links: Array<PatrolLink>;
};

export type PatrolLink = {
  index: number;
  links: Array<[number, number | null]>;
};

/** A point of a patrol path (`CPatrolPoint::load_raw`, `CPatrolPoint::load`). */
export type PatrolPoint = {
  name: string;
  position: Vector3d;
  flags: number;
  levelVertexId: number;
  gameVertexId: GameVertexId;
};

/** Every `type` the `PhysicsClosingState` union is told apart by, so a switch or a comparison names one. */
export enum EPhysicsClosingState {
  /** The packet ends before the state. */
  ABSENT = "Absent",
  /** A lone zero byte, which the engine writes for no state. */
  UNSET = "Unset",
  /** A state, including one the SDK wrote after a zero byte. */
  SET = "Set",
}

/**
 * Physics state at the end of a physic object's update packet (`CSE_ALifeObjectPhysic::UPDATE_Read`), kept as stored.
 *
 * The engine reads an empty packet and a lone zero byte both as no state. The SDK's 2009 `xrSE_Factory` can write a
 * zero byte with a state after it, for an object of no items with both velocities set; the engine skips that state.
 */
export type PhysicsClosingState =
  /** The packet ends before the state. */
  | { type: "Absent" }
  /** A lone zero byte, which the engine writes for no state. */
  | { type: "Unset" }
  /** A state, including one the SDK wrote after a zero byte. */
  | { type: "Set"; value: PhysicsNetState };

/**
 * Physics state in the update packet of an inventory item or a physic object, `SPHNetState`
 * (`CSE_ALifeInventoryItem::UPDATE_Write`, `CSE_ALifeObjectPhysic::UPDATE_Write`).
 *
 * The opening byte holds the item count in its low five bits, then a flag for an enabled body and one for each zero
 * velocity left out. A zero byte means no state; a physic object's packet has more cases (`PhysicsClosingState`).
 * Floats keep their raw bits because the SDK writes some states uninitialised.
 */
export type PhysicsNetState = {
  /** Number of synchronised items, `m_u8NumItems`, at most 31. */
  itemCount: number;
  enabled: boolean;
  force: [RawFloat, RawFloat, RawFloat];
  torque: [RawFloat, RawFloat, RawFloat];
  /** Position of the body. An item's `UPDATE_Read` moves the object here (`o_Position`). */
  position: [RawFloat, RawFloat, RawFloat];
  /** Orientation quaternion as x, y, z and w. */
  rotation: [RawFloat, RawFloat, RawFloat, RawFloat];
  /** Angular velocity; `None` when the opening byte marks it as zero. */
  angularVelocity: [RawFloat, RawFloat, RawFloat] | null;
  /** Linear velocity; `None` when the opening byte marks it as zero. */
  linearVelocity: [RawFloat, RawFloat, RawFloat] | null;
  /**
   * Closing byte: zero freezes the object, any other value leaves it awake. `None` when the packet ends before it,
   * which the engine reads as awake (`r_eof`).
   */
  awake: number | null;
};

/**
 * A float kept as its stored bits, for state the SDK writes uninitialised. Vanilla spawns hold NaNs with payloads and
 * whole states of `0xffffffff`, which decimal text cannot preserve.
 *
 * LTX and JSON hold a finite value as a number and any other as its bits in hex (`0xffffffff`).
 */
export type RawFloat = number | string;

/** A vector as `NET_Packet::w_sdir` writes it: a direction compressed into a `u16` (`pvCompress`), then a length. */
export type ScaledDirection = {
  /** Unit direction packed by `pvCompress`. */
  direction: number;
  magnitude: number | null;
};

/** One shape of an object's volume, `CShapeData::shape_def`, in the object's own space. */
export type Shape =
  | ({ Sphere: Sphere } & { Box?: never })
  /** Transform of the unit cube centred on the origin: the axes are the box's sides and the translation is its centre. */
  | ({ Box: Affine3d } & { Sphere?: never });

/**
 * ALife spawns chunk, made of three child chunks:
 *
 * - 0: object count.
 * - 1: objects, one child chunk each.
 * - 2: vertices, always empty.
 */
export type SpawnALifeSpawnsChunk = {
  objects: Array<AlifeObject>;
};

/** Artefact spawn points, a counted list in one plain chunk. */
export type SpawnArtefactSpawnsChunk = {
  nodes: Array<ArtefactSpawnPoint>;
};

/** Game graph of a spawn set (`GameGraph::CHeader::load`, `GameGraph::SLevel::load`, `CGameGraph::Initialize`). */
export type SpawnGraphsChunk = {
  header: GraphHeader;
  levels: Array<GraphLevel>;
  vertices: Array<GraphVertex>;
  edges: Array<GraphEdge>;
  points: Array<GraphLevelPoint>;
  crossTables: Array<GraphCrossTable>;
};

export type SpawnHeaderChunk = {
  version: number;
  guid: string;
  graphGuid: string;
  objectsCount: number;
  levelsCount: number;
};

/**
 * Id of an object in its built spawn (`m_tSpawnID`), unique there. Not the id of the running object.
 *
 * Wider than the 16 bits a spawn packet stores, which only the packet's reader and writer convert.
 */
export type SpawnId = number;

/** Header of every entity's spawn packet (`CSE_Abstract::Spawn_Write`), up to the size of the class's own fields. */
export type SpawnPacketHeader = {
  /** Id of the running object (`ID`), mostly `0xffff` in a built spawn, so only the spawn id tells objects apart there. */
  id: number;
  /** Net action, always `M_SPAWN`; the engine asserts it. */
  netAction: number;
  /** Config section of the entity. */
  section: string;
  /** Name of the entity on its level, `s_name_replace`. */
  name: string;
  scriptGameId: number;
  scriptRp: number;
  position: Vector3d;
  direction: Vector3d;
  respawnTime: number;
  parentId: number;
  phantomId: number;
  /** `s_flags`; the spawn version is stored only while `M_SPAWN_VERSION` is set. */
  scriptFlags: number;
  version: number;
  gameType: number;
  scriptVersion: number;
  /** Saved state of the client object (`CSE_Abstract::client_data`), kept as raw bytes. The field form cannot hold any. */
  clientData: Array<number>;
  /** Id in the built spawn, [`SpawnId::NONE`] before the build. */
  spawnId: SpawnId;
};

/** Patrol paths of a spawn set (`CPatrolPathStorage::load`). */
export type SpawnPatrolsChunk = {
  patrols: Array<Patrol>;
};

export type Time = {
  year: number;
  month: number;
  day: number;
  hour: number;
  minute: number;
  second: number;
  millis: number;
};

export type U32Bytes = [number, number, number, number];
