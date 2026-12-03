

fn main() {
        let input: String = std::fs::read_to_string("input.txt").unwrap();

        println!("pt1: {}", walk(&input));
        println!("pt2: {}", rearrange_walk(&input));
}

fn char_to_index(c: u8) -> Option<i8> {
    match c {
        b'r' => Some(0),
        b'o' => Some(1),
        b'y' => Some(2),
        b'g' => Some(3),
        b'b' => Some(4),
        b'v' => Some(5),
        _ => None
    }
}

fn distance(current: i8, desired: i8) -> i8 {
    let d = desired - current;
    if d > 0 {
        d
    } else {
        d + 6
    }
}

fn walk(program: &str) -> usize {
    let mut current: i8 = 0;
    let mut distance_travelled = 0usize;

    for byte in program.bytes() {
        let Some(d) = char_to_index(byte)
            else{continue;};
        distance_travelled += distance(current, d) as usize;
        current = d;
    }
    distance_travelled 
}

fn rearrange_walk(program: &str) -> usize {
    let mut distances : Vec<_> = program.bytes().filter_map(char_to_index).map(|i| if i == 0 {6} else {i}).collect();
    let mut distance_travelled = 0usize;

    distances.sort();

    while let Some(maximum_distance) = distances.pop()
    {
        distance_travelled += maximum_distance as usize;

        for d in &mut distances
        {
            *d -= maximum_distance;
            if *d <= 0 {
                *d += 6;
            }
        }
    }

    distance_travelled
}

#[cfg(test)]
mod tests
{
    use super::*;

    #[test]
    fn pt1_examples(){ 
       assert_eq!(11, walk("roygbv"));
       assert_eq!(30, walk("vbgyor"));
       assert_eq!(35, walk("vvvvvv"));
    }
    
    #[test]
    fn pt2_examples(){ 
       assert_eq!(33, rearrange_walk("vrvbvg"));
       assert_eq!(55, rearrange_walk("groovyyoyo"));
       assert_eq!(103, rearrange_walk("roygbvroygbvroygbv"));
    }
}
