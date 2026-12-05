type Barcode = (String, u8);

fn normalize(s: &str) -> Barcode {
    // trailing ? can be ignored
    let s = s.trim_end_matches('?');

    
    let mut chars = vec![];
    for c in s.chars().filter(|c| char::is_alphabetic(*c)) {
        if chars.contains(&c) {
            continue;
        }
        chars.push(c);
    }
    chars.sort();
    chars.dedup();

    return (s.to_owned(), chars.len() as u8);
}

fn test_program_size(size: usize, barcode: &Barcode) -> bool {
    let mut chars : Vec<Option<char>> = vec![None; size];

    for (i, c) in barcode.0.chars().enumerate().filter(|(_,c)| char::is_alphabetic(*c)) {
        let modi = i % size;
        match chars[modi] {
            None => {
                chars[modi] = Some(c)
            },
            Some(ch) if ch == c => continue,
            _ => {return false;}
        }
    }

    true
}

fn find_program_size(barcode: &Barcode) -> usize{
    if barcode.1 == 0 {
        return 1;
    }
    for size in (barcode.1 as usize)..=barcode.0.len() {
        if test_program_size(size, barcode) {
            return size;
        }
    }
    return 0;
}

fn main() {

    let mut input: String = std::fs::read_to_string("input.txt").unwrap();

    let barcodes : Vec<_> = input.lines().map(normalize).collect();

    let mut pt1 = 0usize;

    for b in &barcodes {
        pt1 += find_program_size(b);
    }

    println!("pt1: {pt1}");

    input.retain(|c| c != '\n');


    let pt2_bc = normalize(&input);
    println!("pt2: {}", find_program_size(&pt2_bc));
}

#[cfg(test)]
mod tests{
    use super::*;

    #[test]
    fn pt1_examples() {
        assert_eq!(3, find_program_size(&normalize("rgbrgbrgbr")));
        assert_eq!(5, find_program_size(&normalize("o??v???y")));
        assert_eq!(4, find_program_size(&normalize("??bg?v??")));
        assert_eq!(1, find_program_size(&normalize("??b?????")));
        assert_eq!(1, find_program_size(&normalize("???")));
    }
}
