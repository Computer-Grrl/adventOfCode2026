use std::{
    fs::File, io::{BufReader, Read, Result}, print, println,
};

/// Tries to fetch data from a filepath and turn it into the expected format
fn get_input(path: String) -> Result<String> {
    let fs = File::open(path)?;
    let mut bufread = BufReader::new(fs);
    let mut res = String::new();

    bufread.read_to_string(&mut res)?;

    Ok(res)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Checkpoint {
    R = 0,
    O = 1,
    Y = 2,
    G = 3,
    B = 4,
    V = 5,
}

impl PartialOrd for Checkpoint {    
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        if self == other {
            return Some(std::cmp::Ordering::Equal);
        }
        Some(if (*self as u32 > *other as u32 && *other != Checkpoint::R) || *self == Checkpoint::R{
            std::cmp::Ordering::Greater
        }
        else {
            std::cmp::Ordering::Less
        })
    }
}

impl Ord for Checkpoint {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        if self == other {
            return std::cmp::Ordering::Equal;
        }
        if *self as u32 > *other as u32 || *self == Checkpoint::R{
            std::cmp::Ordering::Greater
        }
        else {
            std::cmp::Ordering::Less
        }
    }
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

fn rearrange_program(prgrm: String) -> Vec<Checkpoint> {
    let mut chkpnts: Vec<Checkpoint> = prgrm.chars().map(|c|c.into()).collect();

    chkpnts.sort();
    chkpnts.reverse();
    chkpnts
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let program = get_input(args[1].clone()).unwrap();

    println!("{}", program);
    let maximised = rearrange_program(program);
    for c in &maximised{
        print!("{:?}", c)
    }
    println!();
    let mut res = 0;
    let mut points = Checkpoints::new();
    for instruction in maximised {
        let dist = points.until_given(instruction);
        // println!("'{}' - {}", instruction, dist);
        res += dist;
    }
    println!("{}", res);
}
