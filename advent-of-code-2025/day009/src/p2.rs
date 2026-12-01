use std::ops::{Add, Index, IndexMut};

use itertools::Itertools;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Tile {
    row: isize,
    col: isize,
}

impl From<&str> for Tile {
    fn from(value: &str) -> Self {
        let (c, r) = value
            .split_once(',')
            .map(|(c, r)| (c.parse().unwrap(), r.parse().unwrap()))
            .unwrap();
        Self { row: r, col: c }
    }
}

impl Add for Tile {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self {
            row: self.row + rhs.row,
            col: self.col + rhs.col,
        }
    }
}

impl Tile {
    pub fn new(row: isize, col: isize) -> Self {
        Self { row, col }
    }

    pub fn area(&self, rhs: &Self) -> usize {
        (self.row.abs_diff(rhs.row) + 1) * (self.col.abs_diff(rhs.col) + 1)
    }

    const DELTAS: [Tile; 4] = [
        Tile { row: 0, col: -1 },
        Tile { row: 0, col: 1 },
        Tile { row: -1, col: 0 },
        Tile { row: 1, col: 0 },
    ];

    pub fn neighbors(&self, min: Tile, max: Tile) -> impl Iterator<Item = Tile> {
        let tile = *self;
        Self::DELTAS
            .iter()
            .map(move |&delta| tile + delta)
            .filter(move |t| {
                t.row >= min.row && t.row <= max.row && t.col >= min.col && t.col <= max.col
            })
    }
}

fn parse(input: &str) -> impl Iterator<Item = Tile> {
    input.trim().lines().map(Tile::from)
}

#[derive(Debug, Clone, Copy)]
struct Rect {
    // r1, c1: top left
    r1: usize,
    c1: usize,
    // r2, c2: bottom right
    r2: usize,
    c2: usize,
}

impl Rect {
    pub fn new(r1: usize, c1: usize, r2: usize, c2: usize) -> Self {
        Self {
            r1: r1.min(r2),
            c1: c1.min(c2),
            r2: r2.max(r1),
            c2: c2.max(c2),
        }
    }
}

// Track the state of each tile in the compressed grid.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum TileState {
    Inside,   // Inside the boundary (also default as we'll mark outside)
    Boundary, // Path of red/green tiles
    Outside,  // Area marked by flood fill
}

struct CompressedGrid {
    // original
    rows: Vec<isize>,
    cols: Vec<isize>,

    // compressed
    tiles: Vec<Vec<TileState>>,

    // top left & bottom right to filter neighbors
    min: Tile,
    max: Tile,
}

impl Index<&Tile> for CompressedGrid {
    type Output = TileState;

    fn index(&self, tile: &Tile) -> &Self::Output {
        &self.tiles[tile.row as usize][tile.col as usize]
    }
}

impl IndexMut<&Tile> for CompressedGrid {
    fn index_mut(&mut self, index: &Tile) -> &mut Self::Output {
        &mut self.tiles[index.row as usize][index.col as usize]
    }
}

impl CompressedGrid {
    // create_axis: increasing, no dup vector with min and max added
    pub fn create_axis(mut co_ords: Vec<isize>) -> Vec<isize> {
        let min = *co_ords.iter().min().unwrap();
        let max = *co_ords.iter().max().unwrap();
        co_ords.push(min - 1);
        co_ords.push(max + 1);
        co_ords.sort_unstable();
        co_ords.dedup();
        co_ords
    }

    fn new(original_tiles: &[Tile]) -> CompressedGrid {
        let rows = Self::create_axis(original_tiles.iter().map(|t| t.row).collect());
        let cols = Self::create_axis(original_tiles.iter().map(|t| t.col).collect());

        let tiles = vec![vec![TileState::Inside; cols.len()]; rows.len()];

        let (min_tile, max_tile) = (
            Tile::new(0, 0),
            Tile::new(tiles.len() as isize - 1, tiles[0].len() as isize - 1),
        );

        Self {
            rows,
            cols,
            tiles,
            min: min_tile,
            max: max_tile,
        }
    }

    pub fn add_boundaries(&mut self, original_tiles: &[Tile]) {
        for (t1, t2) in original_tiles.iter().circular_tuple_windows() {
            //
            let rect = self.compress_rect(t1, t2);

            if rect.r1 == rect.r2 {
                // r1 == r2 => only cols change => goes horizontal
                self.tiles[rect.r1][rect.c1..=rect.c2].fill(TileState::Boundary);
                return;
            }
            
            self.tiles[rect.r1..=rect.r2]
                .iter_mut()
                .for_each(|row| row[rect.c1] = TileState::Boundary);
        }
    }

    pub fn compress_rect(&self, tile1: &Tile, tile2: &Tile) -> Rect {
        let (r1, c1) = (
            self.rows.binary_search(&tile1.row).unwrap(),
            self.cols.binary_search(&tile2.col).unwrap(),
        );

        let (r2, c2) = (
            self.rows.binary_search(&tile2.row).unwrap(),
            self.cols.binary_search(&tile2.col).unwrap(),
        );

        Rect { r1, c1, r2, c2 }
    }

    pub fn valid(&self, rect: Rect) -> bool {
        (rect.r1..=rect.r2)
            .cartesian_product(rect.c1..=rect.c2)
            .all(|(r, c)| self.tiles[r][c] != TileState::Outside)
    }
}
