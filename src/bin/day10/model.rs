pub type Coordinates = (i32, i32);
pub type Board = Vec<Vec<Tile>>;
pub type Region = Vec<Board>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Crystal,
    Path,
    Shelter,
    Robot,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Tile {
    pub fn is_goal(&self) -> bool {
        match self {
            Tile::Crystal | Tile::Robot | Tile::Path => false,
            Tile::Shelter => true,
        }
    }

    pub fn is_transitable(&self) -> bool {
        match self {
            Tile::Crystal => false,
            Tile::Shelter | Tile::Path | Tile::Robot => true,
        }
    }
}

impl Direction {
    pub const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn offset(&self) -> Coordinates {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    pub fn move_from(&self, origin: Coordinates) -> Coordinates {
        let (dx, dy) = self.offset();

        (origin.0 + dx, origin.1 + dy)
    }
}

pub fn movement(
    origin: Coordinates,
    direction: Direction,
    board: &[Vec<Tile>],
) -> Option<Coordinates> {
    let (x, y) = origin;
    if board[y as usize][x as usize].is_goal() {
        return None;
    }
    let destination = direction.move_from(origin);
    let (dx, dy) = destination;

    if dx < 0
        || dy < 0
        || dy as usize >= board.len()
        || dx as usize >= board[dy as usize].len()
    {
        return None;
    }

    if board[dy as usize][dx as usize].is_transitable() {
        return Some(destination);
    }

    None
}

pub fn find_start_and_target(board: &Board) -> (Coordinates, Coordinates) {
    let mut start = None;
    let mut target = None;

    for (y, row) in board.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let position = (x as i32, y as i32);

            match tile {
                Tile::Robot => start = Some(position),
                Tile::Shelter => target = Some(position),
                _ => {}
            }
        }
    }

    (
        start.expect("Robot not found"),
        target.expect("Shelter not found"),
    )
}

pub fn parse_input(content: &str) -> Vec<Board> {
    content
        .trim()
        .split("\n\n")
        .map(|region| {
            region.lines()
                .map(|row| {
                    row.chars()
                        .map(|c| match c {
                            '#' => Tile::Crystal,
                            '.' => Tile::Path,
                            'S' => Tile::Shelter,
                            '@' => Tile::Robot,
                            _ => panic!("Unknown tile: {c}"),
                        })
                        .collect()
                })
                .collect()
        })
        .collect()
}

pub fn split_region(board: &Board) -> Region {
    let mut boards = Vec::new();
    let mut start = 0;

    for x in 1..board[0].len() {
        let is_separator = board.iter()
            .all(|row| matches!(row[x], Tile::Crystal));

        if is_separator {
            if x > start + 1 {
                let sub_board = board.iter()
                    .map(|row| row[start..=x].to_vec())
                    .collect();

                boards.push(sub_board);
            }

            start = x;
        }
    }

    boards
}