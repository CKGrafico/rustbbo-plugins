use std::collections::BTreeMap;

use plugins::prelude::*;

const MOST_ROOM: usize = 160;
const MOST_STOCK: usize = 160;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct RoomPiece {
    pub code: String,
    pub name: String,
    pub x: i32,
    pub y: i32,
    pub rotation: i32,
    pub state: i32,
    pub height: f32,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Stock {
    pub code: String,
    pub name: String,
    pub count: u32,
    pub width: u8,
    pub length: u8,
}

#[derive(Debug, Clone, Default)]
pub struct Snapshot {
    pub width: i32,
    pub length: i32,
    pub door: Option<(i32, i32)>,
    pub room: Vec<RoomPiece>,
    pub stock: Vec<Stock>,
    pub allowed: BTreeMap<String, i32>,
    pub left_out: usize,
}

fn rotation_of(direction: Direction) -> i32 {
    Direction::ALL.iter().position(|known| *known == direction).unwrap_or(0) as i32
}

fn is_wired(code: &str) -> bool {
    code.starts_with("wf_")
}

pub fn current(send_inventory: bool) -> Option<Snapshot> {
    let room = Room.info()?;
    let mut allowed: BTreeMap<String, i32> = BTreeMap::new();
    let mut pieces = Vec::new();
    let mut left_out = 0usize;
    for furni in Furniture.all() {
        if furni.class.on_wall || is_wired(&furni.class.code) {
            continue;
        }
        let Some(tile) = furni.tile else {
            continue;
        };
        *allowed.entry(furni.class.code.clone()).or_default() += 1;
        if pieces.len() < MOST_ROOM {
            pieces.push(RoomPiece {
                code: furni.class.code.clone(),
                name: furni.class.name.clone(),
                x: tile.x,
                y: tile.y,
                rotation: rotation_of(furni.direction),
                state: furni.state,
                height: furni.height,
            });
        } else {
            left_out += 1;
        }
    }
    let mut stock = Vec::new();
    if send_inventory {
        for kind in Inventory.kinds() {
            if kind.class.on_wall || is_wired(&kind.class.code) {
                continue;
            }
            *allowed.entry(kind.class.code.clone()).or_default() += kind.count as i32;
            if stock.len() < MOST_STOCK {
                stock.push(Stock {
                    code: kind.class.code.clone(),
                    name: kind.class.name.clone(),
                    count: kind.count,
                    width: kind.class.width,
                    length: kind.class.length,
                });
            } else {
                left_out += 1;
            }
        }
    }
    Some(Snapshot {
        width: room.width,
        length: room.length,
        door: room.door.map(|door| (door.x, door.y)),
        room: pieces,
        stock,
        allowed,
        left_out,
    })
}
