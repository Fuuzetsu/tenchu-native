//! Item metadata from the Xbox tables. Item IDs include the unused gaps.
//! Icon positions are tile indices into the player's disc textures.
use super::Stock;
use bytemuck::{Pod, Zeroable};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Limit {
    pub price: i16,
    pub carry: i8,
    pub stock: i8,
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub(super) struct Cell {
    pub id: i32,
    pub up: i8,
    pub down: i8,
    pub left: i8,
    pub right: i8,
}

const fn stock(flags: u16, count: u16) -> Stock {
    Stock { flags, count }
}
const fn limit(price: i16, carry: i8, stock: i8) -> Limit {
    Limit {
        price,
        carry,
        stock,
    }
}
const fn cell(id: i32, up: i8, down: i8, left: i8, right: i8) -> Cell {
    Cell {
        id,
        up,
        down,
        left,
        right,
    }
}

#[rustfmt::skip]
pub(super) const DEFAULTS: [Stock; 66] = [
    stock(0x02d, 1), stock(0x02c, 0), stock(0x02c, 0), stock(0x02c, 2), stock(0x02c, 0),
    stock(0x024, 5), stock(0x024, 0), stock(0x024, 0), stock(0x008, 5), stock(0x008, 0),
    stock(0x02c, 0), stock(0x008, 0), stock(0x008, 0), stock(0x02c, 6), stock(0x02c, 0),
    stock(0x02c, 0), stock(0x02c, 0), stock(0x02c, 0), stock(0x024, 0), stock(0x02c, 0),
    stock(0x02c, 0), stock(0x000, 0), stock(0x12c, 0), stock(0x02c, 0), stock(0x02c, 0),
    stock(0x024, 0), stock(0x02c, 0), stock(0x02c, 0), stock(0x02c, 0), stock(0x02c, 0),
    stock(0x024, 0), stock(0x000, 0), stock(0x0ac, 0), stock(0x02c, 0), stock(0x0ad, 0),
    stock(0x0ad, 0), stock(0x0ad, 0), stock(0x0ad, 0), stock(0x0ad, 0), stock(0x0ad, 0),
    stock(0x0ad, 0), stock(0x02c, 0), stock(0x02c, 0), stock(0x02c, 0), stock(0x009, 0),
    stock(0x02d, 0), stock(0x02c, 0), stock(0x0ac, 0), stock(0x02c, 0), stock(0x000, 0),
    stock(0x02c, 0), stock(0x02c, 0), stock(0x02d, 0), stock(0x000, 0), stock(0x000, 0),
    stock(0x000, 0), stock(0x000, 0), stock(0x000, 0), stock(0x02c, 2), stock(0x008, 0),
    stock(0x000, 0), stock(0x000, 0), stock(0x000, 0), stock(0x000, 0), stock(0x000, 0),
    stock(0x000, 0),
];

#[rustfmt::skip]
pub(super) const LIMITS: [Limit; 60] = [
    limit(   0,  0,  0), limit( 520,  3, 99), limit(   0,  5, 99), limit( 250, 15, 99),
    limit( 150, 15, 99), limit(   0, 15, 99), limit(  50, 15, 99), limit( 480,  5, 99),
    limit(   0, 15, 99), limit( 300, 15, 99), limit(   0, 15, 99), limit( 200, 15, 99),
    limit(   0, 15, 99), limit(   0,  5, 99), limit( 200, 15, 99), limit(   0,  2, 99),
    limit(   0,  0,  0), limit(   0,  2, 99), limit( 750,  3, 99), limit(   0,  0,  0),
    limit(   0,  3, 99), limit(   0,  1,  1), limit(   0,  1, 99), limit(   0,  5, 99),
    limit(   0,  5, 99), limit(1200,  3, 99), limit(1800,  3, 99), limit( 900,  1, 99),
    limit(   0,  0,  0), limit(1200,  3, 99), limit(   0,  5, 99), limit(   0,  0,  0),
    limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  1,  1),
    limit(   0,  1,  1), limit(   0,  0,  0), limit(   0,  1,  1), limit(   0,  1,  1),
    limit(   0,  0,  0), limit(   0,  3, 99), limit(   0,  3, 99), limit(   0,  1, 99),
    limit(   0,  1,  1), limit(   0,  1,  1), limit(   0,  0,  0), limit(   0,  0,  0),
    limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  0,  0),
    limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  0,  0), limit(   0,  0,  0),
    limit(   0,  0,  0), limit(   0,  0,  0), limit( 280,  3, 99), limit( 230,  5, 99),
];

#[rustfmt::skip]
pub(super) const ICONS: [[i8; 2]; 60] = [
    [ 0, 0], [ 3, 3], [ 1, 0], [ 2, 0], [ 3, 0], [ 4, 0], [ 5, 0], [ 6, 0], [ 7, 0], [ 0, 1],
    [ 1, 1], [ 2, 1], [ 3, 1], [ 4, 1], [ 5, 1], [ 1, 2], [ 0, 4], [ 7, 1], [ 0, 2], [ 1, 2],
    [ 2, 2], [ 3, 2], [ 4, 2], [ 5, 2], [ 6, 2], [ 5, 4], [ 0, 3], [ 1, 3], [ 2, 3], [ 4, 3],
    [ 6, 1], [ 0, 0], [ 6, 3], [ 6, 3], [ 6, 5], [ 7, 5], [ 6, 6], [ 7, 6], [ 6, 7], [ 7, 7],
    [ 0, 0], [ 0, 4], [ 1, 4], [ 2, 3], [ 7, 3], [ 7, 4], [ 3, 4], [ 0, 0], [ 2, 4], [ 6, 4],
    [ 0, 0], [ 0, 0], [ 0, 0], [ 0, 0], [ 0, 0], [ 0, 0], [ 0, 0], [ 0, 0], [14, 0], [13, 0],
];

#[rustfmt::skip]
pub(super) const MENU: [[Cell; 32]; 3] = [
    [ // Rikimaru
        cell(17,-1, 4,-1, 1), cell(15,30, 5, 0, 2), cell(20,31, 6, 1, 3), cell(22,-1, 7, 2,-1),
        cell(23, 0, 8,-1, 5), cell(44, 1, 9, 4, 6), cell(18, 2,10, 5, 7), cell(21, 3,11, 6,-1),
        cell(24, 4,12,-1, 9), cell(45, 5,13, 8,10), cell(43, 6,14, 9,11), cell(41, 7,15,10,-1),
        cell( 5, 8,16,-1,13), cell( 3, 9,17,12,14), cell( 8,10,18,13,15), cell(13,11,19,14,20),
        cell( 7,12,-1,-1,17), cell(11,13,-1,16,18), cell( 9,14,-1,17,19), cell(12,15,-1,18,22),
        cell(10,-1,22,15,21), cell( 4,-1,23,20,26), cell(30,20,-1,19,23), cell(14,21,-1,22,27),
        cell( 2,-1,26,-1,25), cell(42,-1,26,24,-1), cell(35,24,27,21,-1), cell(36,26,-1,23,-1),
        cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(59,-1, 1,-1,31), cell(58,-1, 2,30,-1),
    ],
    [ // Ayame
        cell(17,-1, 4,-1, 1), cell(15,30, 5, 0, 2), cell(20,31, 6, 1, 3), cell(22,-1, 7, 2,-1),
        cell(23, 0, 8,-1, 5), cell(44, 1, 9, 4, 6), cell(18, 2,10, 5, 7), cell(21, 3,11, 6,-1),
        cell(24, 4,12,-1, 9), cell(45, 5,13, 8,10), cell(43, 6,14, 9,11), cell(41, 7,15,10,28),
        cell( 5, 8,16,-1,13), cell( 3, 9,17,12,14), cell( 8,10,18,13,15), cell(13,11,19,14,20),
        cell( 7,12,-1,-1,17), cell(11,13,-1,16,18), cell( 9,14,-1,17,19), cell(12,15,-1,18,22),
        cell(10,29,22,15,21), cell( 4,29,23,20,24), cell(30,20,-1,19,23), cell(14,21,-1,22,-1),
        cell( 2,-1,-1,21,25), cell(42,-1,-1,24,-1), cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1),
        cell(38,-1,-1,11,29), cell(39,-1,20,28,-1), cell(59,-1, 1,-1,31), cell(58,-1, 2,30,-1),
    ],
    [ // Tesshu
        cell(26,-1, 5,-1, 1), cell(25,30, 5, 0, 2), cell(29,31, 6, 1, 3), cell(18,-1, 6, 2,-1),
        cell(-1,-1,-1,-1,-1), cell(27, 1,13,-1, 6), cell( 1, 2,14, 5,-1), cell(-1,-1,-1,-1,-1),
        cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1),
        cell(-1,-1,-1,-1,-1), cell( 6, 5,17,-1,14), cell( 3, 6,18,13,22), cell(-1,-1,-1,-1,-1),
        cell(-1,-1,-1,-1,-1), cell( 7,13,-1,-1,18), cell(11,14,-1,17,19), cell( 9,14,-1,18,22),
        cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell( 4,-1,-1,19,23), cell(14,-1,-1,22,-1),
        cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1),
        cell(-1,-1,-1,-1,-1), cell(-1,-1,-1,-1,-1), cell(59,-1, 1,-1,31), cell(58,-1, 2,30,-1),
    ],
];
