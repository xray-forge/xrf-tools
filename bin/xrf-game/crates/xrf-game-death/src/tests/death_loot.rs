//! Loot plan of a dead stalker.

use xrf_game_config::ConfigFile;
use xrf_game_contract::ItemTypes;
use xrf_game_objects::{ObjectId, ObjectRegistry};
use xrf_random::{RandomAddress, RandomStream};

use crate::loot::death_loot::DeathLoot;
use crate::loot::death_loot_config::DeathLootConfig;
use crate::loot::death_loot_plan::DeathLootPlan;
use crate::loot::death_loot_scene::DeathLootScene;
use crate::loot::loot_counts_definitions::LootCountsDefinitions;
use crate::loot::loot_make::LootMake;
use crate::tests::fixtures::{LOOT_COUNTS, config, create, item_types, read_loot_counts};

struct Body {
  objects: ObjectRegistry,
  item_types: ItemTypes,
  loot_counts: LootCountsDefinitions,
  body: ObjectId,
  rifle: ObjectId,
  ammo: ObjectId,
  pda: ObjectId,
  binoculars: ObjectId,
}

impl Body {
  fn new() -> Self {
    let mut objects: ObjectRegistry = ObjectRegistry::default();
    let body: ObjectId = create(&mut objects, "stalker", None);
    let rifle: ObjectId = create(&mut objects, "wpn_ak74", Some(body));
    let ammo: ObjectId = create(&mut objects, "ammo_5.45x39_fmj", Some(body));
    let pda: ObjectId = create(&mut objects, "device_pda", Some(body));
    let binoculars: ObjectId = create(&mut objects, "wpn_binoc", Some(body));

    create(&mut objects, "device_pda_quest", Some(body));
    create(&mut objects, "bolt", Some(body));
    create(&mut objects, "medkit", Some(body));
    create(&mut objects, "af_medusa", Some(body));
    create(&mut objects, "grenade_f1", Some(body));

    Self {
      objects,
      item_types: item_types(),
      loot_counts: read_loot_counts(LOOT_COUNTS).0,
      body,
      rifle,
      ammo,
      pda,
      binoculars,
    }
  }

  fn plan<'a>(&'a self, config: &'a DeathLootConfig, change: impl FnOnce(&mut DeathLootScene<'a>)) -> DeathLootPlan {
    let mut random: RandomStream = RandomStream::new(
      7,
      RandomAddress {
        domain: RandomAddress::domain("death.loot"),
        entity: self.body.get_raw(),
        step: 0,
        ordinal: 0,
      },
    );
    let mut scene: DeathLootScene<'_> = DeathLootScene {
      objects: &self.objects,
      config,
      loot_counts: &self.loot_counts,
      counts_name: LootCountsDefinitions::DEFAULT,
      item_types: &self.item_types,
      body: self.body,
      community: Some("stalker"),
      level: "shore",
      custom_data: None,
    };

    change(&mut scene);

    DeathLoot::plan(&scene, &mut random)
  }
}

#[test]
fn releases_ammo_a_pda_and_binoculars_wears_the_rifle_and_keeps_the_rest() {
  let body: Body = Body::new();
  let plan: DeathLootPlan = body.plan(&config(), |scene| scene.community = Some("monolith"));

  assert_eq!(plan.released, [body.ammo, body.pda, body.binoculars]);
  assert_eq!(plan.worn.len(), 1);
  assert_eq!(plan.worn[0].item, body.rifle);
  assert!(
    (0.4..=0.8).contains(&plan.worn[0].condition),
    "{}",
    plan.worn[0].condition
  );
  assert!(plan.made.is_empty(), "the monolith drops nothing");
}

#[test]
fn wears_a_weapon_keep_items_names_as_any_kept_weapon() {
  let mut body: Body = Body::new();
  let quest: ObjectId = create(&mut body.objects, "wpn_ak74_quest", Some(body.body));
  let plan: DeathLootPlan = body.plan(&config(), |_| ());

  assert!(!plan.released.contains(&quest));
  assert_eq!(
    plan.worn.iter().map(|wear| wear.item).collect::<Vec<ObjectId>>(),
    [body.rifle, quest]
  );
}

#[test]
fn an_item_in_a_bag_has_a_fate_of_its_own() {
  let mut body: Body = Body::new();
  let bag: ObjectId = create(&mut body.objects, "backpack", Some(body.body));
  let ammo: ObjectId = create(&mut body.objects, "ammo_9x18_fmj", Some(bag));
  let packed: ObjectId = create(&mut body.objects, "wpn_ak74", Some(bag));

  create(&mut body.objects, "medkit", Some(bag));

  let plan: DeathLootPlan = body.plan(&config(), |scene| scene.community = Some("monolith"));

  assert_eq!(plan.released, [body.ammo, body.pda, body.binoculars, bag, ammo]);
  assert_eq!(
    plan.worn.iter().map(|wear| wear.item).collect::<Vec<ObjectId>>(),
    [body.rifle, packed]
  );
}

#[test]
fn drops_ammo_for_a_held_weapon_alone_and_nothing_a_level_multiplies_away() {
  let body: Body = Body::new();
  let plan: DeathLootPlan = body.plan(&config(), |_| ());

  // The rifle's rounds drop and the pistol's do not. Shore multiplies medkits to none, and bandages have a chance of 0.
  let [LootMake::Rounds { entity, rounds }] = plan.made.as_slice() else {
    panic!("one ammo drop: {:?}", plan.made);
  };

  assert_eq!(entity.as_str(), "ammo_5_45x39_fmj");
  assert!((10..=30).contains(rounds), "{rounds}");
}

#[test]
fn keeps_an_inventory_its_custom_data_keeps_and_drops_nothing_where_it_says_so() {
  let body: Body = Body::new();
  let config: DeathLootConfig = config();
  let keeps: ConfigFile = ConfigFile::parse("keeps.ltx", "[keep_items]\n").expect("the custom data parses");
  let drops_nothing: ConfigFile =
    ConfigFile::parse("drops_nothing.ltx", "[dont_spawn_loot]\n").expect("the custom data parses");

  let kept: DeathLootPlan = body.plan(&config, |scene| scene.custom_data = Some(&keeps));

  assert!(kept.released.is_empty() && kept.worn.is_empty());
  assert_eq!(kept.made.len(), 1, "drops still come");
  assert!(
    body
      .plan(&config, |scene| scene.custom_data = Some(&drops_nothing))
      .made
      .is_empty()
  );
  assert_eq!(
    body.plan(&config, |_| ()),
    body.plan(&config, |_| ()),
    "one seed, one loot"
  );
}
