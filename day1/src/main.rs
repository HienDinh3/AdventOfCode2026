use std::fs::File;
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
use std::path::Path;

fn main() -> io::Result<()> {
    // create path
    let path = Path::new("src/input.txt");
    let display = path.display();

    // open and read path
    let file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    let reader = BufReader::new(file);
    
    let mut values = HashMap::new();
    let mut dups: Vec<String> = Vec::new();
    for line_result in reader.lines() {
        let line = line_result?;
        
        if values.contains_key(&line) {
            dups.push(line);
            println!("{:?}", values);
        }
        else {
            println!("inserting: {}", line);
            values.insert(line, 1);
        };
    }

    for dup in &dups {
        *values.entry(dup.to_string()).or_insert(0) += 1;
        println!("{:?}", values);
    }

    // get top 3
    let mut top: Vec<String> = Vec::new();
    for (key, val) in values.iter() {
        if top.len() < 3 {
            top.push(key.clone());
            println!("{:?}", top);
        }
        else {
            let cur = val.clone();
            let mut smallest = u32::MAX;
            let mut smallest_idx: Option<usize> = None;

            for i in 0..=top.len()-1 {
                let _sel = values.get(&top[i]);
                if let Some(&sel) = values.get(&top[i]) {
                    if sel < smallest {
                        smallest = sel;
                        smallest_idx = Some(i);
                    }
                }
            }
            
            if cur > smallest {
                if let Some(idx) = smallest_idx {
                    top[idx] = key.to_string();
                    println!("{:?}", top);
                }
            }
        };
    }

    let mut _total = 1;
    for val in top {
        let n: u32 = val.parse().expect("must be int");
        _total *= n;
    };

    println!("{}", _total);

    Ok(())
}
