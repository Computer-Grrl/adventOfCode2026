use std::{
    fmt::Display, fs::File, io::{BufReader, Read, Result}, println,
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
fn get_input(path: String) -> Result<Vec<BarcodeItem>> {
    let fs = File::open(path)?;
    let mut res = Vec::new();
    let mut bufread = BufReader::new(fs);
    let mut str_res = String::new();
    bufread.read_to_string(&mut str_res)?;

    for c in str_res.chars(){
        match c{
            'R' | 'r' => res.push(BarcodeItem::R),
            'O' | 'o' => res.push(BarcodeItem::O),
            'Y' | 'y' => res.push(BarcodeItem::Y),
            'G' | 'g' => res.push(BarcodeItem::G),
            'B' | 'b' => res.push(BarcodeItem::B),
            'V' | 'v' => res.push(BarcodeItem::V),
            '?' => res.push(BarcodeItem::Blank),
            _ => ()
        }
    }

    Ok(res)
}

fn calc_min_instruction(code: Vec<BarcodeItem>) -> usize {
    for i in 1..code.len() {
        let mut check_array = vec![BarcodeItem::Blank; i];
        let mut valid = true;
        for j in 0..code.len() {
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
    code.len()
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let full_code = get_input(args[1].clone()).unwrap();
    
    let min_inst_l = calc_min_instruction(full_code);
    println!("\nTotal Min Lenght {}", min_inst_l);
}
