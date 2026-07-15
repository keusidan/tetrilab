use super::*;

impl TetriLab {
    pub(crate) fn rotate_active(&mut self, turn: i32) -> bool {
        if self.settings.rotation_system == RotationSystem::None {
            return false;
        }
        let Some(active) = self.active.clone() else {
            return false;
        };
        let from_rot = active.rot;
        let next_rot = match turn {
            1 => active.rot.cw(),
            -1 => active.rot.ccw(),
            _ => active.rot.cw().cw(),
        };
        for &(kx, ky) in self.kicks(active.piece, from_rot, next_rot, turn) {
            let rotated = ActivePiece {
                rot: next_rot,
                x: active.x + kx,
                y: active.y + ky,
                last_rotate: true,
                ..active.clone()
            };
            if !self.collides(&rotated) {
                self.active = Some(rotated);
                self.status = if kx != 0 || ky != 0 { "Kick" } else { "Rotate" }.to_owned();
                return true;
            }
        }
        false
    }

    pub(crate) fn kicks(
        &self,
        piece: Piece,
        from: Rotation,
        to: Rotation,
        turn: i32,
    ) -> &'static [(i32, i32)] {
        match self.settings.rotation_system {
            RotationSystem::None | RotationSystem::Simple => &[(0, 0)],
            RotationSystem::Srs | RotationSystem::SrsPlusTetrio | RotationSystem::AllSpinTetrio => {
                if turn == 2 {
                    &[(0, 0), (1, 0), (-1, 0), (0, -1), (0, 1), (2, 0), (-2, 0)]
                } else if piece == Piece::I
                    && matches!(
                        self.settings.rotation_system,
                        RotationSystem::SrsPlusTetrio | RotationSystem::AllSpinTetrio
                    )
                {
                    srs_plus_i_kicks(from, to)
                } else if piece == Piece::I {
                    srs_i_kicks(from, to)
                } else {
                    srs_jlstz_kicks(from, to)
                }
            }
        }
    }
}

fn srs_jlstz_kicks(from: Rotation, to: Rotation) -> &'static [(i32, i32)] {
    use Rotation::*;
    match (from, to) {
        (North, East) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
        (East, North) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
        (East, South) => &[(0, 0), (1, 0), (1, 1), (0, -2), (1, -2)],
        (South, East) => &[(0, 0), (-1, 0), (-1, -1), (0, 2), (-1, 2)],
        (South, West) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
        (West, South) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
        (West, North) => &[(0, 0), (-1, 0), (-1, 1), (0, -2), (-1, -2)],
        (North, West) => &[(0, 0), (1, 0), (1, -1), (0, 2), (1, 2)],
        _ => &[(0, 0)],
    }
}

fn srs_i_kicks(from: Rotation, to: Rotation) -> &'static [(i32, i32)] {
    use Rotation::*;
    match (from, to) {
        (North, East) => &[(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)],
        (East, North) => &[(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)],
        (East, South) => &[(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)],
        (South, East) => &[(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)],
        (South, West) => &[(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)],
        (West, South) => &[(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)],
        (West, North) => &[(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)],
        (North, West) => &[(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)],
        _ => &[(0, 0)],
    }
}

fn srs_plus_i_kicks(from: Rotation, to: Rotation) -> &'static [(i32, i32)] {
    use Rotation::*;
    match (from, to) {
        (North, East) => &[(0, 0), (-2, 0), (1, 0), (-2, 1), (1, -2)],
        (East, North) => &[(0, 0), (2, 0), (-1, 0), (2, -1), (-1, 2)],
        (East, South) => &[(0, 0), (-1, 0), (2, 0), (-1, -2), (2, 1)],
        (South, East) => &[(0, 0), (1, 0), (-2, 0), (1, 2), (-2, -1)],
        (North, West) => &[(0, 0), (2, 0), (-1, 0), (2, 1), (-1, -2)],
        (West, North) => &[(0, 0), (-2, 0), (1, 0), (-2, -1), (1, 2)],
        (South, West) => &[(0, 0), (-1, 0), (2, 0), (-1, 2), (2, -1)],
        (West, South) => &[(0, 0), (1, 0), (-2, 0), (1, -2), (-2, 1)],
        _ => &[(0, 0)],
    }
}
