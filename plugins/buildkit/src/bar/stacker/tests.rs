use plugins::testing::Client;

use super::*;
use crate::BuildKit;

const CHAIR: Tile = Tile { x: 3, y: 7 };
const HOME: Tile = Tile { x: 1, y: 1 };
const PATIENCE: Duration = Duration::from_secs(12);
const REST: Duration = Duration::from_secs(1);

fn stacking() -> Client<BuildKit> {
    let mut client = Client::with(BuildKit::default());
    client.room_is_mine();
    client.has_furni("throne");
    client.has_furni("throne");
    client.when(|| Furniture.fits("throne", CHAIR, Direction::North), false);
    client.when(|| Room.height(CHAIR), Some(1.0f32));
    client.press_with(Modifier::Alt, Key::G);
    assert!(client.did(|| Furniture.carry_anywhere()));
    client
}

fn throne() -> OwnedFurni {
    Inventory.find("throne").expect("the inventory has one")
}

fn click(client: &mut Client<BuildKit>, class: &FurniClass, tile: Tile) -> bool {
    client.happens(PlaceFurni::new(Some(class.clone()), Some(tile), Direction::North)).is_cancelled()
}

fn is_there(client: &mut Client<BuildKit>, furni: &Furni) {
    let mut all = Furniture.all();
    all.retain(|other| other.id != furni.id);
    all.push(furni.clone());
    client.when(|| Furniture.all(), all);
    client.when(|| Furniture.with_id(furni.id), Some(furni.clone()));
    client.when(|| Furniture.of_class(&furni.class.code), vec![furni.clone()]);
}

fn stacking_tile(client: &mut Client<BuildKit>, tile: Tile, height: f32) -> Furni {
    let furni = Furni { tile: Some(tile), height, ..client.room_has("tile_stackmagic") };
    is_there(client, &furni);
    furni
}

#[test]
fn a_furni_goes_over_a_stacking_tile_where_it_does_not_fit_and_the_tile_goes_back() {
    let mut client = stacking();
    let tile = stacking_tile(&mut client, HOME, 0.0);
    let owned = throne();
    assert!(click(&mut client, &owned.class, CHAIR));
    assert!(client.did(|| Furniture.move_to(tile.id, CHAIR, Direction::North)) && client.did(|| tile.set_stack_height(1.0)));
    assert!(!client.did(|| owned.place_looking(CHAIR, Direction::North)), "the tile is not there yet");
    let ready = Furni { tile: Some(CHAIR), height: 1.0, ..tile.clone() };
    is_there(&mut client, &ready);
    client.happens(FurniMoved { furni: ready, from: Some(HOME) });
    assert!(client.did(|| owned.place_looking(CHAIR, Direction::North)));
    let placed = Furni { class: owned.class.clone(), tile: Some(CHAIR), height: 1.0, ..client.room_has("throne") };
    client.happens(FurniAdded { furni: placed });
    assert!(client.plugin().bar.stacker.line.is_empty());
    client.forget();
    client.wait(REST);
    assert!(client.did(|| Furniture.move_to(tile.id, HOME, Direction::North)) && client.did(|| tile.set_stack_height(0.0)));
}

#[test]
fn quick_clicks_wait_in_line_one_over_the_other() {
    let mut client = stacking();
    stacking_tile(&mut client, HOME, 0.0);
    let class = throne().class;
    assert!(click(&mut client, &class, CHAIR) && click(&mut client, &class, CHAIR));
    let heights = |client: &Client<BuildKit>| client.plugin().bar.stacker.line.iter().map(|job| job.height).collect::<Vec<_>>();
    assert_eq!(heights(&client), [1.0, 2.0]);
    assert!(client.did(|| Inventory.stop_placing()), "there are only two");
    assert!(click(&mut client, &class, CHAIR));
    assert_eq!(heights(&client).len(), 2);
}

#[test]
fn where_it_fits_it_is_placed_as_always() {
    let mut client = stacking();
    let class = throne().class;
    assert!(!click(&mut client, &class, Tile { x: 5, y: 5 }));
    client.press_with(Modifier::Alt, Key::G);
    assert!(client.did(|| Furniture.carry_where_it_fits()));
    assert!(!click(&mut client, &class, CHAIR), "it is off");
}

#[test]
fn the_tile_comes_from_the_builders_club_when_there_is_no_other() {
    let mut client = stacking();
    client.builders_lend("tile_stackmagic");
    let class = throne().class;
    click(&mut client, &class, CHAIR);
    let look = FurniLook { direction: Some(Direction::North), ..FurniLook::default() };
    assert!(client.did(|| Inventory.place_lent_at("tile_stackmagic", CHAIR, look)));
    let brought = stacking_tile(&mut client, CHAIR, 0.0);
    client.happens(FurniAdded { furni: brought.clone() });
    let aside = Tile { x: 11, y: 11 };
    assert!(!client.did(|| Furniture.move_to(brought.id, aside, Direction::North)));
    client.press_with(Modifier::Alt, Key::G);
    assert!(client.did(|| Furniture.move_to(brought.id, aside, Direction::North)), "it waits out of the way");
    assert!(!client.did(|| brought.pick_up()), "it is not picked up");
}

#[test]
fn the_same_tile_is_used_again_although_the_hotel_has_not_moved_it_yet() {
    let mut client = stacking();
    client.builders_lend("tile_stackmagic");
    let class = throne().class;
    click(&mut client, &class, CHAIR);
    let look = FurniLook { direction: Some(Direction::North), ..FurniLook::default() };
    let brought = stacking_tile(&mut client, CHAIR, 0.0);
    client.happens(FurniAdded { furni: brought.clone() });
    let placed = Furni { class: class.clone(), tile: Some(CHAIR), height: 1.0, ..client.room_has("throne") };
    client.happens(FurniAdded { furni: placed });
    client.wait(REST);
    client.forget();
    assert!(click(&mut client, &class, CHAIR));
    assert!(client.did(|| Furniture.move_to(brought.id, CHAIR, Direction::North)), "it was on its way to rest");
    assert!(!client.did(|| Inventory.place_lent_at("tile_stackmagic", CHAIR, look)), "there is one already");
}

#[test]
fn a_tile_that_comes_late_is_kept_for_the_next_time() {
    let mut client = stacking();
    client.builders_lend("tile_stackmagic");
    let class = throne().class;
    click(&mut client, &class, CHAIR);
    client.press_with(Modifier::Alt, Key::G);
    client.press_with(Modifier::Alt, Key::G);
    client.forget();
    click(&mut client, &class, CHAIR);
    let look = FurniLook { direction: Some(Direction::North), ..FurniLook::default() };
    assert!(!client.did(|| Inventory.place_lent_at("tile_stackmagic", CHAIR, look)), "one is on its way");
    let brought = stacking_tile(&mut client, CHAIR, 0.0);
    client.happens(FurniAdded { furni: brought });
    assert!(client.did(|| throne().place_looking(CHAIR, Direction::North)));
}

#[test]
fn a_tile_is_set_aside_where_there_is_nothing() {
    let mut client = stacking();
    let tile = stacking_tile(&mut client, HOME, 2.0);
    assert_eq!(free_place(&tile), Some(Tile { x: 11, y: 11 }));
    let sofa = Furni { tile: Some(Tile { x: 11, y: 11 }), ..client.room_has("sofa") };
    is_there(&mut client, &sofa);
    let place = free_place(&tile).expect("there are more");
    assert!(place != Tile { x: 11, y: 11 } && place.distance_to(HOME) == 10);
}

#[test]
fn it_gives_up_when_there_is_no_tile_or_the_hotel_does_not_answer() {
    let mut client = stacking();
    let class = throne().class;
    click(&mut client, &class, CHAIR);
    assert!(client.plugin().bar.stacker.line.is_empty(), "there is no stacking tile");
    stacking_tile(&mut client, HOME, 0.0);
    click(&mut client, &class, CHAIR);
    assert!(!client.plugin().bar.stacker.line.is_empty());
    client.wait(PATIENCE);
    assert!(client.plugin().bar.stacker.line.is_empty());
}

#[test]
fn what_is_left_waits_for_an_inventory_that_takes_long() {
    let mut client = stacking();
    client.when(|| Inventory.is_loaded(Belongings::Furni), false);
    let class = throne().class;
    assert!(click(&mut client, &class, CHAIR));
    client.wait(PATIENCE);
    assert_eq!(client.plugin().bar.stacker.line.len(), 1, "it is still waiting");
    let tile = client.has_furni("tile_stackmagic");
    client.when(|| Inventory.is_loaded(Belongings::Furni), true);
    client.happens(InventoryLoaded { part: Belongings::Furni });
    assert!(client.did(|| tile.place_looking(CHAIR, Direction::North)));
}

#[test]
fn the_height_the_player_wrote_does_not_need_the_wired() {
    let mut client = stacking();
    let tile = stacking_tile(&mut client, HOME, 0.0);
    client.open(super::super::QuickBar::BAR).click("z.png").number("Height", 3.5);
    let class = throne().class;
    click(&mut client, &class, CHAIR);
    assert!(client.did(|| tile.set_stack_height(3.5)));
}
