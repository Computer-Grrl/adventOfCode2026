use std::{
    collections::BTreeMap,
    fmt::Display,
    format,
    fs::File,
    io::{BufReader, Read, Result}, println,
};

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
enum Button {
    Number(u8),
    Times(u8),
    Divide(u8),
    AToB(char, char),
    Octal,
    Bksp,
}

impl Button {
    fn press(&self, value: u32) -> u32 {
        match self {
            Button::Number(n) => (value * 10) + *n as u32,
            Button::Times(n) => value * *n as u32,
            Button::Divide(n) => (value - value % *n as u32) / *n as u32,
            Button::AToB(a, b) => value
                .to_string()
                .replace(*a, b.to_string().as_str())
                .parse()
                .unwrap(),
            Button::Octal => format!("{:o}", value).parse().unwrap(),
            Button::Bksp => (value - value % 10) / 10,
        }
    }
}

impl From<&str> for Button {
    fn from(string: &str) -> Self {
        match string {
            "[oct]" => Button::Octal,
            "[bksp]" => Button::Bksp,
            _ => {
                let bytes = string.as_bytes();
                if bytes[1] == b'*' {
                    return Button::Times(bytes[2] - b'0');
                }
                if bytes[1] == b'/' {
                    return Button::Divide(bytes[2] - b'0');
                }
                if bytes.len() == 6 {
                    let mut chars = string.chars();
                    return Button::AToB(chars.nth(1).unwrap(), chars.nth(2).unwrap());
                }
                Button::Number(bytes[1] - b'0')
            }
        }
    }
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let val = match self {
            Button::Number(n) => n.to_string(),
            Button::Times(n) => format!("*{}", n),
            Button::Divide(n) => format!("/{}", n),
            Button::AToB(a, b) => format!("{}->{}", a, b),
            Button::Octal => "oct".to_string(),
            Button::Bksp => "bksp".to_string(),
        };
        write!(f, "[{}]", val)?;
        Ok(())
    }
}

/// Tries to fetch data from a filepath and turn it into the expected format
fn get_input(path: String) -> Result<Vec<Button>> {
    let fs = File::open(path)?;
    let mut bufread = BufReader::new(fs);
    let mut str_res = String::new();
    bufread.read_to_string(&mut str_res)?;

    let a = str_res.split(" ");
    Ok(a.map(Button::from).collect())
}

/// test button combinations and returns sum
fn test_buttons(
    base: u32,
    button_list: &Vec<Button>,
    found_values: &mut Vec<u32>,
    button_path: Vec<Button>,
    max_length: usize,
) -> BTreeMap<u32, Vec<Button>> {
    let mut res = BTreeMap::new();
    for button in button_list {
        let val = button.press(base);
        let mut bpath = button_path.clone();
        bpath.push(*button);

        if !found_values.contains(&val) && val.to_string().len() <= max_length {
            found_values.push(val);
            res.insert(val, bpath.clone());
            // res.append(&mut test_buttons(val, button_list, bpath, max_length));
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
    let list = get_input(args[1].clone()).unwrap();

    println!(
        "{}\n",
        list.iter()
            .map(|a| a.to_string())
            .collect::<Vec<String>>()
            .join(" ")
    );

    let max_length = 4;

    let mut sum = 0;
    let mut base_tree = BTreeMap::from([(0, Vec::new())]);
    let mut found_values = vec![0];

    while let Some((val, comb)) = base_tree.pop_first() {
        println!(
            "{:0>3} : {}",
            val,
            comb.iter()
                .map(Button::to_string)
                .collect::<Vec<String>>()
                .join("")
        );
        sum += val;
        let x = &mut test_buttons(val, &list, &mut found_values, comb.clone(), max_length);
        base_tree.append(x);
    }

    println!("\nTotal Sum = {}", sum);
}
