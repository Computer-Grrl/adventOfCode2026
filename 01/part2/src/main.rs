use std::{
    collections::BTreeMap, eprintln, ffi::OsString, fs::File, io::{BufRead, BufReader, Error, Result}, iter::Map, print, println,
};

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
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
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
                if first.1 > occurences {
                    third = second;
                    second = first;
                    first = (val, occurences);
                }
                else{
                    third = second;
                    second = (val, occurences);
                }
            }
            else{
                    third = (val, occurences);
                }
        }
    }

    println!("{} × {} × {} = {}", first.0, second.0, third.0, first.0 * second.0 * third.0) 
}
