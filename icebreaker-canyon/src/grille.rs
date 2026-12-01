//! The blocks of a canyon: the height of the rock and what its top is (rock,
//! trail, camp, river bed) by column, the level of the water, and one byte per
//! block for what stands over the rock or is dug in it.

/// What a block is, apart from the rock under `sol` and the air over it.
pub const AIR: u8 = 0;
/// Rock over the ground of its column: an arch.
pub const ROCHE: u8 = 1;
/// Air under the ground of its column: a tunnel.
pub const VIDE: u8 = 2;
/// The deck of a bridge.
pub const PLANCHE: u8 = 3;
/// The rail of a bridge.
pub const RAMBARDE: u8 = 4;

/// What the ground of a column is.
pub const ROC: u8 = 0;
/// A trail between two camps.
pub const SENTIER: u8 = 1;
pub const CAMP: u8 = 2;
/// The bed of the river.
pub const LIT: u8 = 3;
/// A trail across the bed.
pub const GUE: u8 = 4;

/// A box of blocks around the middle of the canyon (0, 0), z up; the plateau
/// is at 0. Under `sol(x, y)` is the rock; out of the box, rock everywhere.
#[derive(Clone, PartialEq)]
pub struct Grille {
    pub min: [i32; 3],
    pub taille: [i32; 3],
    /// The water of the river fills its bed up to here (not included).
    pub eau: i32,
    blocs: Vec<u8>,
    sol: Vec<i32>,
    nature: Vec<u8>,
}

impl Grille {
    /// A box of `bord` blocks on each side of the middle, from `bas` to
    /// `haut`; `sol` and `nature` are given row by row.
    pub fn new(bord: i32, bas: i32, haut: i32, eau: i32, sol: Vec<i32>, nature: Vec<u8>) -> Self {
        let cote = 2 * bord + 1;
        assert!(sol.len() == (cote * cote) as usize && nature.len() == sol.len());
        let taille = [cote, cote, haut - bas];
        Self {
            min: [-bord, -bord, bas],
            taille,
            eau,
            blocs: vec![AIR; sol.len() * taille[2] as usize],
            sol,
            nature,
        }
    }

    pub fn max(&self) -> [i32; 3] { [0, 1, 2].map(|i| self.min[i] + self.taille[i]) }

    #[inline]
    fn colonne(&self, x: i32, y: i32) -> Option<usize> {
        let (x, y) = (x - self.min[0], y - self.min[1]);
        (x >= 0 && y >= 0 && x < self.taille[0] && y < self.taille[1])
            .then(|| y as usize * self.taille[0] as usize + x as usize)
    }

    /// The index of a block of the box.
    #[inline]
    pub fn indice(&self, x: i32, y: i32, z: i32) -> Option<usize> {
        let z = z - self.min[2];
        let c = self.colonne(x, y)?;
        (z >= 0 && z < self.taille[2]).then(|| z as usize * self.sol.len() + c)
    }

    /// The lowest block over the rock of a column (out of the box: none, the
    /// rock is everywhere).
    #[inline]
    pub fn sol(&self, x: i32, y: i32) -> i32 {
        self.colonne(x, y).map_or(i32::MAX, |c| self.sol[c])
    }

    pub fn fixer_sol(&mut self, x: i32, y: i32, z: i32) {
        if let Some(c) = self.colonne(x, y) {
            self.sol[c] = z;
        }
    }

    #[inline]
    pub fn nature(&self, x: i32, y: i32) -> u8 {
        self.colonne(x, y).map_or(ROC, |c| self.nature[c])
    }

    pub fn marquer(&mut self, x: i32, y: i32, nature: u8) {
        if let Some(c) = self.colonne(x, y) {
            self.nature[c] = nature;
        }
    }

    /// What was put in this block (`AIR` if nothing).
    #[inline]
    pub fn bloc(&self, x: i32, y: i32, z: i32) -> u8 {
        self.indice(x, y, z).map_or(AIR, |i| self.blocs[i])
    }

    pub fn poser(&mut self, x: i32, y: i32, z: i32, bloc: u8) {
        if let Some(i) = self.indice(x, y, z) {
            self.blocs[i] = bloc;
        }
    }

    /// Whether a body can be in this block: over the rock or in a tunnel, and
    /// nothing built there. (Water is walked through.)
    #[inline]
    pub fn passable(&self, x: i32, y: i32, z: i32) -> bool {
        match self.indice(x, y, z) {
            Some(i) => match self.blocs[i] {
                AIR => z >= self.sol(x, y),
                VIDE => true,
                _ => false,
            },
            None => false,
        }
    }

    /// Whether this block is water of the river.
    #[inline]
    pub fn mouille(&self, x: i32, y: i32, z: i32) -> bool {
        z < self.eau && z >= self.sol(x, y) && matches!(self.nature(x, y), LIT | GUE)
    }

    /// Every block put over the rock or dug in it, with its place.
    pub fn poses(&self) -> impl Iterator<Item = ([i32; 3], u8)> + '_ {
        let (nx, plan) = (self.taille[0] as usize, self.sol.len());
        self.blocs
            .iter()
            .enumerate()
            .filter(|(_, b)| **b != AIR)
            .map(move |(i, b)| {
                (
                    [
                        (i % nx) as i32 + self.min[0],
                        (i % plan / nx) as i32 + self.min[1],
                        (i / plan) as i32 + self.min[2],
                    ],
                    *b,
                )
            })
    }

    pub fn nombre(&self) -> usize { self.blocs.len() }
}
