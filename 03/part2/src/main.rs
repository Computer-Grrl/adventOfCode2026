use core::fmt;
use std::{
    cmp,
    fmt::Display,
    fs::File,
    io::{BufRead, BufReader, Result},
    print, println,
};

#[derive(Debug, PartialEq, Eq)]
enum Tile {
    Ground,
    Tree,
}

impl Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Ground => '.',
                Self::Tree => '#',
            }
        )?;
        Ok(()) // Unneccessary, but the LSP was giving me issues so w/e
    }
}

fn get_input(path: String) -> Result<Vec<Vec<Tile>>> {
    let fs = File::open(path)?;
    let bufread = BufReader::new(fs);
    let mut res = Vec::new();

    for line in bufread.lines() {
        let mut current_line = Vec::new();
        for c in line?.chars() {
            current_line.push(match c {
                '#' => Tile::Tree,
                /*'.' |*/ _ => Tile::Ground,
            });
        }
        if !current_line.is_empty() {
            res.push(current_line);
        }
    }

    Ok(res)
}

fn check_squares(field: &[Vec<Tile>], line: usize, col: usize) -> u32 {
    let mut res = 0;
    // I'm not gonna bother explaing *how*, but the math in the loop defs is to ensue we stay in-bounds
    for i in 1..cmp::min(field[line].len() - (col), field.len() - line) {
        for j in 0..cmp::max(cmp::min(field.len() - line - i, col + 1), 0) {
            if field[line+j][col + i] == Tile::Tree 
            && field[line+i+j][col + i - j] == Tile::Tree 
            && field[line+i][col - j] == Tile::Tree {
                res += 1;
            }
        }
    }
    res
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let field = get_input(args[1].clone()).unwrap();

    for l in &field {
        for c in l {
            print!("{}", c);
        }
        println!()
    }
    let mut res = 0;

    for i in 0..(field.len() - 1) {
        for j in 0..field[i].len() {
            if field[i][j] == Tile::Tree {
                res += check_squares(&field, i, j)
            }
        }
    }
    println!("Total squares : {}", res);
}
