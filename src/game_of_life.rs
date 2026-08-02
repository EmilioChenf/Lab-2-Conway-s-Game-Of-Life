use crate::framebuffer::Framebuffer;
use crate::patterns::*;

pub struct GameOfLife {
    width: usize,
    height: usize,
    current: Vec<bool>,
    next: Vec<bool>,
    initial: Vec<bool>,
    generation: u64,
}

impl GameOfLife {
    pub fn new(width: usize, height: usize) -> Self {
        assert!(width > 0 && height > 0);
        let cells = width * height;
        Self {
            width,
            height,
            current: vec![false; cells],
            next: vec![false; cells],
            initial: vec![false; cells],
            generation: 0,
        }
    }

    fn index(&self, x: usize, y: usize) -> usize {
        y * self.width + x
    }

    pub fn is_alive(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.current[self.index(x, y)]
    }

    pub fn set_alive(&mut self, x: usize, y: usize, alive: bool) {
        if x < self.width && y < self.height {
            let index = self.index(x, y);
            self.current[index] = alive;
        }
    }

    pub fn clear(&mut self) {
        self.current.fill(false);
        self.next.fill(false);
        self.generation = 0;
    }

    pub fn reset(&mut self) {
        self.current.clone_from(&self.initial);
        self.next.fill(false);
        self.generation = 0;
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    pub fn live_count(&self) -> usize {
        self.current.iter().filter(|cell| **cell).count()
    }

    pub fn place_pattern(&mut self, origin_x: isize, origin_y: isize, pattern: &[Cell]) {
        for &(dx, dy) in pattern {
            let x = origin_x + dx;
            let y = origin_y + dy;
            if x >= 0 && y >= 0 {
                self.set_alive(x as usize, y as usize, true);
            }
        }
    }

    pub fn count_live_neighbors(&self, x: usize, y: usize) -> u8 {
        let mut count = 0;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = (x as isize + dx).rem_euclid(self.width as isize) as usize;
                let ny = (y as isize + dy).rem_euclid(self.height as isize) as usize;
                count += u8::from(self.current[self.index(nx, ny)]);
            }
        }
        count
    }

    pub fn step(&mut self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let index = self.index(x, y);
                let neighbors = self.count_live_neighbors(x, y);
                self.next[index] =
                    matches!((self.current[index], neighbors), (true, 2 | 3) | (false, 3));
            }
        }
        std::mem::swap(&mut self.current, &mut self.next);
        self.next.fill(false);
        self.generation += 1;
    }

    pub fn load_initial_pattern(&mut self) {
        self.clear();
        let placements: &[(isize, isize, &[Cell])] = &[
            (4, 4, BLOCK),
            (14, 5, BEEHIVE),
            (25, 4, BOAT),
            (38, 4, BLINKER),
            (49, 5, TOAD),
            (63, 4, BEACON),
            (79, 3, GLIDER),
            (3, 22, LWSS),
            (18, 22, PENTADECATHLON),
            (38, 17, PULSAR),
            (60, 20, LOAF),
            (73, 20, TUB),
            (86, 20, R_PENTOMINO),
            (7, 41, GLIDER),
            (22, 44, GLIDER),
            (38, 42, ACORN),
            (56, 42, LWSS),
            (73, 43, BEACON),
            (88, 45, GLIDER),
            (6, 65, PULSAR),
            (27, 69, TOAD),
            (42, 68, BEEHIVE),
            (57, 68, PENTADECATHLON),
            (78, 69, BOAT),
            (91, 70, BLOCK),
            (12, 87, R_PENTOMINO),
            (31, 86, ACORN),
            (54, 87, GLIDER),
            (72, 86, LWSS),
            (91, 88, TUB),
        ];
        for &(x, y, pattern) in placements {
            self.place_pattern(x, y, pattern);
        }
        self.initial.clone_from(&self.current);
    }

    pub fn render_to_framebuffer(&self, framebuffer: &mut Framebuffer, live_color: u32) {
        framebuffer.clear();
        framebuffer.set_current_color(live_color);
        for y in 0..self.height {
            for x in 0..self.width {
                if self.is_alive(x, y) {
                    framebuffer.point(x, y);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn snapshot(game: &GameOfLife) -> Vec<(usize, usize)> {
        let mut cells = Vec::new();
        for y in 0..game.height {
            for x in 0..game.width {
                if game.is_alive(x, y) {
                    cells.push((x, y));
                }
            }
        }
        cells
    }

    fn game_with_pattern(pattern: &[Cell]) -> GameOfLife {
        let mut game = GameOfLife::new(40, 40);
        game.place_pattern(12, 12, pattern);
        game
    }

    fn assert_period(pattern: &[Cell], period: usize) {
        let mut game = game_with_pattern(pattern);
        let initial = snapshot(&game);
        for _ in 0..period {
            game.step();
        }
        assert_eq!(snapshot(&game), initial);
    }

    fn game_with(cells: &[(usize, usize)]) -> GameOfLife {
        let mut game = GameOfLife::new(9, 9);
        for &(x, y) in cells {
            game.set_alive(x, y, true);
        }
        game
    }

    #[test]
    fn isolated_cell_dies() {
        let mut g = game_with(&[(4, 4)]);
        g.step();
        assert!(!g.is_alive(4, 4));
    }
    #[test]
    fn cell_with_one_neighbor_dies() {
        let mut g = game_with(&[(4, 4), (5, 4)]);
        g.step();
        assert!(!g.is_alive(4, 4));
    }
    #[test]
    fn cell_with_two_neighbors_survives() {
        let mut g = game_with(&[(4, 4), (3, 4), (5, 4)]);
        g.step();
        assert!(g.is_alive(4, 4));
    }
    #[test]
    fn cell_with_three_neighbors_survives() {
        let mut g = game_with(&[(4, 4), (3, 4), (5, 4), (4, 3)]);
        g.step();
        assert!(g.is_alive(4, 4));
    }
    #[test]
    fn overpopulated_cell_dies() {
        let mut g = game_with(&[(4, 4), (3, 4), (5, 4), (4, 3), (4, 5)]);
        g.step();
        assert!(!g.is_alive(4, 4));
    }
    #[test]
    fn dead_cell_with_three_neighbors_is_born() {
        let mut g = game_with(&[(3, 4), (5, 4), (4, 3)]);
        g.step();
        assert!(g.is_alive(4, 4));
    }

    #[test]
    fn block_is_stable() {
        let mut g = game_with(&[(3, 3), (4, 3), (3, 4), (4, 4)]);
        let before = g.current.clone();
        g.step();
        assert_eq!(g.current, before);
    }

    #[test]
    fn blinker_oscillates_and_returns() {
        let mut g = game_with(&[(4, 3), (4, 4), (4, 5)]);
        let before = g.current.clone();
        g.step();
        assert!(g.is_alive(3, 4) && g.is_alive(4, 4) && g.is_alive(5, 4));
        g.step();
        assert_eq!(g.current, before);
    }

    #[test]
    fn toroidal_edges_are_neighbors() {
        let g = game_with(&[(8, 8), (0, 8), (8, 0)]);
        assert_eq!(g.count_live_neighbors(0, 0), 3);
    }

    #[test]
    fn toroidal_edges_wrap_all_cardinal_and_diagonal_directions() {
        let mut g = GameOfLife::new(5, 5);
        for &(x, y) in &[(4, 0), (0, 4), (4, 4)] {
            g.set_alive(x, y, true);
        }
        assert_eq!(g.count_live_neighbors(0, 0), 3);

        let mut opposite = GameOfLife::new(5, 5);
        for &(x, y) in &[(0, 0), (4, 0), (0, 4)] {
            opposite.set_alive(x, y, true);
        }
        assert_eq!(opposite.count_live_neighbors(4, 4), 3);
    }

    #[test]
    fn edge_pattern_does_not_panic() {
        let mut g = GameOfLife::new(5, 5);
        g.place_pattern(4, 4, BLOCK);
        g.place_pattern(-1, -1, BLOCK);
        assert!(g.is_alive(4, 4));
        assert!(g.is_alive(0, 0));
    }

    #[test]
    fn reset_restores_initial_pattern() {
        let mut g = GameOfLife::new(100, 100);
        g.load_initial_pattern();
        let initial = g.current.clone();
        g.step();
        g.reset();
        assert_eq!(g.current, initial);
        assert_eq!(g.generation(), 0);
    }

    #[test]
    fn clear_kills_every_cell() {
        let mut g = game_with(&[(1, 1), (2, 2)]);
        g.clear();
        assert_eq!(g.live_count(), 0);
    }

    #[test]
    fn named_still_lifes_are_stable() {
        for pattern in [BLOCK, BEEHIVE, LOAF, BOAT, TUB] {
            assert_period(pattern, 1);
        }
    }

    #[test]
    fn named_oscillators_have_their_classic_periods() {
        for (pattern, period) in [
            (BLINKER, 2),
            (TOAD, 2),
            (BEACON, 2),
            (PULSAR, 3),
            (PENTADECATHLON, 15),
        ] {
            assert_period(pattern, period);
        }
    }

    #[test]
    fn named_spaceships_survive_and_move() {
        for pattern in [GLIDER, LWSS] {
            let mut game = game_with_pattern(pattern);
            let initial = snapshot(&game);
            let population = game.live_count();
            for _ in 0..4 {
                game.step();
            }
            assert_eq!(game.live_count(), population);
            assert_ne!(snapshot(&game), initial);
        }
    }

    #[test]
    fn initial_composition_spans_the_board_and_remains_active() {
        let mut game = GameOfLife::new(100, 100);
        game.load_initial_pattern();
        let cells = snapshot(&game);
        assert!(cells.iter().any(|&(x, y)| x < 50 && y < 50));
        assert!(cells.iter().any(|&(x, y)| x >= 50 && y < 50));
        assert!(cells.iter().any(|&(x, y)| x < 50 && y >= 50));
        assert!(cells.iter().any(|&(x, y)| x >= 50 && y >= 50));
        assert!(
            cells.iter().map(|&(x, _)| x).max().unwrap()
                - cells.iter().map(|&(x, _)| x).min().unwrap()
                > 80
        );
        assert!(
            cells.iter().map(|&(_, y)| y).max().unwrap()
                - cells.iter().map(|&(_, y)| y).min().unwrap()
                > 80
        );

        for _ in 0..50 {
            game.step();
        }
        assert!(game.live_count() > 20);
    }
}
