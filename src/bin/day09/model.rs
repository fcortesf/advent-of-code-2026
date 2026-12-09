pub type Coordinates = (i32, i32);
#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Pipe {
    Obstruction,
    DamagedTrace,
    VerticalTrace,
    HorizontalTrace,
    CornerF,
    Corner7,
    CornerL,
    CornerJ,
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Pipe {
    pub const PIPE_OPTIONS: [Pipe; 6] = [
        Pipe::VerticalTrace,
        Pipe::HorizontalTrace,
        Pipe::CornerF,
        Pipe::Corner7,
        Pipe::CornerL,
        Pipe::CornerJ,
    ];

    fn possible_connections(&self) -> Vec<Direction> {
        use Direction::*;

        match self {
            Pipe::Obstruction => vec![],
            Pipe::DamagedTrace => vec![Up, Down, Left, Right],
            Pipe::VerticalTrace => vec![Up, Down],
            Pipe::HorizontalTrace => vec![Left, Right],
            Pipe::CornerF => vec![Down, Right],
            Pipe::Corner7 => vec![Down, Left],
            Pipe::CornerL => vec![Up, Right],
            Pipe::CornerJ => vec![Up, Left],
        }
    }

    pub fn fit(&self, board: &[Vec<Pipe>], origin: Coordinates) -> bool {
        if *self == Pipe::Obstruction {
            return false;
        }

        let possible_connections = self.possible_connections();

        for direction in Direction::ALL {
            let connects = possible_connections.contains(&direction);

            if let Some(neighbor) = get_neighbor(board, origin, &direction) {
                if *neighbor == Pipe::DamagedTrace {
                    continue;
                }

                let neighbor_connects = neighbor
                    .possible_connections()
                    .contains(&direction.opposite());

                if connects != neighbor_connects {
                    return false;
                }
            } else if connects {
                return false;
            }
        }

        true
    }

    pub fn print_cost(&self) -> usize {
        match self {
            Pipe::Obstruction | Pipe::DamagedTrace => 0,
            Pipe::VerticalTrace => 2,
            Pipe::HorizontalTrace => 3,
            Pipe::CornerF => 5,
            Pipe::Corner7 => 7,
            Pipe::CornerL => 11,
            Pipe::CornerJ => 13,
        }
    }

    pub fn fit_without_closing_loop(
        &self,
        board: &[Vec<Pipe>],
        origin: Coordinates,
        total_pipes: usize,
    ) -> bool {
        self.fit(board, origin) && !self.closes_partial_loop(board, origin, total_pipes)
    }

    fn closes_partial_loop(
        &self,
        board: &[Vec<Pipe>],
        origin: Coordinates,
        total_pipes: usize,
    ) -> bool {
        let connections = self.possible_connections();

        let mut direction = connections[0];
        let mut current = direction.move_from(origin);
        let mut visited = 1;

        while current != origin {
            let (x, y) = current;

            let pipe = &board[y as usize][x as usize];

            if *pipe == Pipe::DamagedTrace {
                return false;
            }

            visited += 1;

            direction = pipe
                .possible_connections()
                .into_iter()
                .find(|d| *d != direction.opposite())
                .expect("Invalid circuit");

            current = direction.move_from(current);
        }

        visited < total_pipes
    }
}

impl Direction {
    const ALL: [Direction; 4] = [
        Direction::Up,
        Direction::Down,
        Direction::Left,
        Direction::Right,
    ];

    fn opposite(&self) -> Direction {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }

    fn offset(&self) -> Coordinates {
        match self {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        }
    }

    fn move_from(&self, origin: Coordinates) -> Coordinates {
        let (dx, dy) = self.offset();

        (origin.0 + dx, origin.1 + dy)
    }
}

fn get_neighbor<'a>(
    board: &'a [Vec<Pipe>],
    origin: Coordinates,
    direction: &Direction,
) -> Option<&'a Pipe> {
    let (x, y) = direction.move_from(origin);

    board.get(y as usize).and_then(|row| row.get(x as usize))
}
