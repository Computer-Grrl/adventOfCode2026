use std::{
    collections::BTreeMap,
    eprintln,
    fs::File,
    io::{BufRead, BufReader, Error, Result},
    println,
};

/// Tries to fetch data from a filepath and turn it into the expected format
fn get_input(path: String) -> Result<Vec<u32>> {
    let fs = File::open(path)?;
    let mut res = Vec::new();
    let bufread = BufReader::new(fs);

    for line in bufread.lines() {
        res.push(
            line?
                .parse()
                .map_err(|e| Error::new(std::io::ErrorKind::InvalidData, e))?,
        );
    }
    Ok(res)
}

fn main() {
    // Gets given argument or returns if invalid arguments are given
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("No input file given");
        return;
    }
    let list = get_input(args[1].clone()).unwrap();

    let mut map: BTreeMap<u32, u32> = BTreeMap::new();

    for n in list {
        map.insert(n, map.get(&n).unwrap_or(&0) + 1);
    }

    // values to mult (value, occurences)
    let mut first = (1, u32::MAX);
    let mut second = (1, u32::MAX);
    let mut third = (1, u32::MAX);

    for (&val, &occurences) in map.iter() {
        if third.1 > occurences {
            if second.1 > occurences {
                third = second;
                if first.1 > occurences {
                    second = first;
                    first = (val, occurences);
                } else {
                    second = (val, occurences);
                }
            } else {
                third = (val, occurences);
            }
        }
    }

    println!(
        "Product of the 3 least occuring numbers:\n{} × {} × {} = {}",
        first.0,
        second.0,
        third.0,
        first.0 * second.0 * third.0
    )
}
