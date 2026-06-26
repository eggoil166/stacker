//! Piece cell-offset tables and active-piece position state.

/// Returns `(row, col)` offsets from the piece bounding-box origin.
pub fn cells(piece: char, rot: u8) -> [(i32, i32); 4] {
    match piece {
        'I' => match rot {
            0 => [(0, -1), (0, 0), (0, 1), (0, 2)],
            1 => [(-1, 1), (0, 1), (1, 1), (2, 1)],
            2 => [(1, 2), (1, 1), (1, 0), (1, -1)],
            _ => [(2, 0), (1, 0), (0, 0), (-1, 0)],
        },
        'O' => match rot {
            0 => [(-1, 0), (-1, 1), (0, 0), (0, 1)],
            1 => [(-1, 1), (0, 1), (-1, 0), (0, 0)],
            2 => [(0, 1), (0, 0), (-1, 1), (-1, 0)],
            _ => [(0, 0), (-1, 0), (0, 1), (-1, 1)],
        },
        'T' => match rot {
            0 => [(-1, 0), (0, -1), (0, 0), (0, 1)],
            1 => [(0, 1), (-1, 0), (0, 0), (1, 0)],
            2 => [(1, 0), (0, 1), (0, 0), (0, -1)],
            _ => [(0, -1), (1, 0), (0, 0), (-1, 0)],
        },
        'S' => match rot {
            0 => [(-1, 0), (-1, 1), (0, -1), (0, 0)],
            1 => [(0, 1), (1, 1), (-1, 0), (0, 0)],
            2 => [(1, 0), (1, -1), (0, 1), (0, 0)],
            _ => [(0, -1), (-1, -1), (1, 0), (0, 0)],
        },
        'Z' => match rot {
            0 => [(-1, -1), (-1, 0), (0, 0), (0, 1)],
            1 => [(-1, 1), (0, 1), (0, 0), (1, 0)],
            2 => [(1, 1), (1, 0), (0, 0), (0, -1)],
            _ => [(1, -1), (0, -1), (0, 0), (-1, 0)],
        },
        'J' => match rot {
            0 => [(-1, -1), (0, -1), (0, 0), (0, 1)],
            1 => [(-1, 1), (-1, 0), (0, 0), (1, 0)],
            2 => [(1, 1), (0, 1), (0, 0), (0, -1)],
            _ => [(1, -1), (1, 0), (0, 0), (-1, 0)],
        },
        'L' => match rot {
            0 => [(-1, 1), (0, -1), (0, 0), (0, 1)],
            1 => [(1, 1), (-1, 0), (0, 0), (1, 0)],
            2 => [(1, -1), (0, 1), (0, 0), (0, -1)],
            _ => [(-1, -1), (1, 0), (0, 0), (-1, 0)],
        },
        other => panic!("unknown piece: {other:?}"),
    }
}

/// Active piece position using a bounding-box origin and rotation index.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PieceState {
    pub piece: char,
    pub rot: u8,
    pub row: i32,
    pub col: i32,
}

impl PieceState {
    /// Returns absolute board cell positions for this piece state.
    pub fn cells(&self) -> [(i32, i32); 4] {
        let base = cells(self.piece, self.rot);
        let mut out = [(0, 0); 4];
        for (i, (dr, dc)) in base.iter().enumerate() {
            out[i] = (self.row + dr, self.col + dc);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn i_spawn_cells_are_horizontal_row_zero() {
        assert_eq!(cells('I', 0), [(0, -1), (0, 0), (0, 1), (0, 2)]);
    }

    #[test]
    fn piece_state_translates_offsets_to_absolute_cells() {
        let ps = PieceState {
            piece: 'O',
            rot: 0,
            row: 18,
            col: 4,
        };
        assert_eq!(ps.cells(), [(17, 4), (17, 5), (18, 4), (18, 5)]);
    }
}
