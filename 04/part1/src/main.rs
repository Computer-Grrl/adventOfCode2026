use std::{
    fmt::Display,
    fs::File,
    io::{BufRead, BufReader, Result},
    println,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum BarcodeItem {
    R,
    O,
    Y,
    G,
    B,
    V,
    Blank,
}

impl From<char> for BarcodeItem {
    fn from(value: char) -> Self {
        match value {
            'R' | 'r' => BarcodeItem::R,
            'O' | 'o' => BarcodeItem::O,
            'Y' | 'y' => BarcodeItem::Y,
            'G' | 'g' => BarcodeItem::G,
            'B' | 'b' => BarcodeItem::B,
            'V' | 'v' => BarcodeItem::V,
            _ => BarcodeItem::Blank,
        }
    }
}

impl Display for BarcodeItem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let c = match self {
            BarcodeItem::R => 'R',
            BarcodeItem::O => 'O',
            BarcodeItem::Y => 'Y',
            BarcodeItem::G => 'G',
            BarcodeItem::B => 'B',
            BarcodeItem::V => 'V',
            BarcodeItem::Blank => '?',
        };
        write!(f, "{}", c)?;
        Ok(())
    }
}

/// Tries to fetch data from a filepath and turn it into the expected format
fn get_input(path: String) -> Result<Vec<[BarcodeItem; 8]>> {
    let fs = File::open(path)?;
    let mut res = Vec::new();
    let bufread = BufReader::new(fs);

    for line in bufread.lines() {
        let l: Vec<char> = line?.chars().collect();
        let mut code = [BarcodeItem::Blank; 8];
        for i in 0..l.len() {
            code[i] = l[i].into();
        }
        if !l.is_empty() {
            res.push(code);
        }
    }
    Ok(res)
}

fn calc_min_instruction(code: [BarcodeItem; 8]) -> usize {
    for i in 1..8 {
        let mut check_array = [BarcodeItem::Blank; 8];
        let mut valid = true;
        for j in 0..8 {
            if !(check_array[j % i] == code[j]
                || check_array[j % i] == BarcodeItem::Blank
                || code[j] == BarcodeItem::Blank)
            {
                valid = false;
                break;
            }
            if code[j] != BarcodeItem::Blank {
                check_array[j % i] = code[j];
            }
        }
        if valid {
            println!(
                "  Result : {}",
                check_array[0..i]
                    .iter()
                    .map(|c| c.to_string())
                    .collect::<Vec<String>>()
                    .join("")
            );
            return i;
        }
    }
    8
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let list = get_input(args[1].clone()).unwrap();
    let mut min_length_sum = 0;
    for full_code in list {
        println!(
            "Calculating for {}",
            full_code.map(|c| c.to_string()).join("")
        );
        let min_inst_l = calc_min_instruction(full_code);
        println!("  Min length {}", min_inst_l);
        min_length_sum += min_inst_l;
    }
    println!("\nTotal Min Lenght {}", min_length_sum);
}
