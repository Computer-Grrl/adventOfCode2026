use std::{
    fs::File,
    io::{BufReader, Read, Result},
    println,
};

/// Tries to fetch data from a filepath and turn it into the expected format
fn get_input(path: String) -> Result<String> {
    let fs = File::open(path)?;
    let mut bufread = BufReader::new(fs);
    let mut res = String::new();

    bufread.read_to_string(&mut res)?;

    Ok(res)
}

#[derive(Debug, Clone, Copy)]
enum Checkpoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl Checkpoint {
    #[allow(unused)]
    fn next(&self) -> Self {
        match self {
            Checkpoint::R => Checkpoint::O,
            Checkpoint::O => Checkpoint::Y,
            Checkpoint::Y => Checkpoint::G,
            Checkpoint::G => Checkpoint::B,
            Checkpoint::B => Checkpoint::V,
            Checkpoint::V => Checkpoint::R,
        }
    }
}

impl From<char> for Checkpoint {
    fn from(value: char) -> Self {
        match value {
            'r' | 'R' => Checkpoint::R,
            'o' | 'O' => Checkpoint::O,
            'y' | 'Y' => Checkpoint::Y,
            'g' | 'G' => Checkpoint::G,
            'b' | 'B' => Checkpoint::B,
            'v' | 'V' => Checkpoint::V,
            _ => panic!(),
        }
    }
}

struct Checkpoints {
    current: Checkpoint,
}

impl Checkpoints {
    fn new() -> Self {
        Checkpoints {
            current: Checkpoint::R,
        }
    }

    #[allow(unused)]
    fn next(&mut self) {
        self.current = self.current.next();
    }

    fn until_given(&mut self, target: Checkpoint) -> u32 {
        let diff = target as i32 - self.current as i32;
        self.current = target;
        let r = diff % 6;
        if r <= 0 { (6 + r) as u32 } else { r as u32 }
    }
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let program = get_input(args[1].clone()).unwrap();

    // println!("roygbvroygbvroygbv\n{}", program);
    let mut res = 0;
    let mut points = Checkpoints::new();
    for instruction in program.chars() {
        let dist = points.until_given(instruction.into());
        // println!("'{}' - {}", instruction, dist);
        res += dist;
    }
    println!("{}", res);
}
