use super::*;

impl TetriLab {
    pub(crate) fn shift_board(&mut self, dy: i32) {
        self.push_history();
        let mut next = vec![Cell::Empty; self.board.len()];
        for y in 0..self.height {
            let ny = y as i32 + dy;
            if (0..self.height as i32).contains(&ny) {
                for x in 0..self.width {
                    next[ny as usize * self.width + x] = self.board[self.idx(x, y)];
                }
            }
        }
        self.board = next;
    }

    pub(crate) fn roll_board(&mut self, dx: i32) {
        self.push_history();
        let mut next = vec![Cell::Empty; self.board.len()];
        for y in 0..self.height {
            for x in 0..self.width {
                let nx = (x as i32 + dx).rem_euclid(self.width as i32) as usize;
                next[y * self.width + nx] = self.board[self.idx(x, y)];
            }
        }
        self.board = next;
    }

    pub(crate) fn mirror_board(&mut self) {
        self.push_history();
        for y in 0..self.height {
            for x in 0..self.width / 2 {
                let a = self.idx(x, y);
                let b = self.idx(self.width - 1 - x, y);
                self.board.swap(a, b);
            }
        }
        for cell in &mut self.board {
            if let Cell::Piece(piece) = cell {
                *piece = piece.mirrored();
            }
        }
        if let Some(active) = &mut self.active {
            active.piece = active.piece.mirrored();
            active.x = self.width as i32 - active.x - 4;
            active.rot = active.rot.flip();
        }
        if self.settings.mirror_queue_hold {
            self.queue.iter_mut().for_each(|p| *p = p.mirrored());
            self.hold = self.hold.map(Piece::mirrored);
        }
        self.sync_text_fields();
        self.status = "Mirrored".to_owned();
    }
}
