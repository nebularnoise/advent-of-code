use std::vec::Vec;
use std::collections::{HashMap, HashSet,VecDeque};
use anyhow::Result;

type Registry = HashMap<u16, HashSet<u16>>;

fn parse_registry(s: &str) -> Result<Registry> {
    let mut registry : HashMap<u16, HashSet<u16>> = HashMap::new();
    for line in s.lines() {
        let line = line.trim();
        let Some((i,links)) = line.split_once('-')
        else{ continue; };
        let i = u16::from_str_radix(i, 10)?;
        for j in links.split(',') {
            let j = u16::from_str_radix(j, 10)?;
            registry.entry(i).or_default().insert(j);
            registry.entry(j).or_default().insert(i);
        }
    }

    Ok(registry)
} 

fn compute_distances(registry: &Registry, starting_corner: u16) -> HashSet<(u16,u16)>
{
    let mut queue : VecDeque<(u16,u16)> = VecDeque::new();
    let mut visited : HashSet<u16> = HashSet::new();
    let mut distances : HashSet<(u16,u16)> = HashSet::new(); 

    queue.push_back((starting_corner,0));
    while let Some((i,distance)) = queue.pop_front() {
        
        if visited.contains(&i) {
            continue;
        }
        visited.insert(i);

        distances.insert((i, distance));
        for neighbour in &registry[&i] {
            if visited.contains(neighbour) {
                continue;
            }
            queue.push_back((*neighbour,distance+1));
        }
    }
    distances
}

fn manhattan_circle((cx,cy): (u16,u16), d: u16) -> HashSet<(u16,u16)>{
    let mut points = HashSet::new();
    let d = d as i32;

    for dx in -d..(d+1) {
        let dy = d - dx.abs();

        let x = cx as i32 + dx;
        if x < 0 {
            continue;
        }
        let y = cy as i32 + dy;
        if y >= 0 {
            points.insert((x as u16, y as u16));
        }
        let y = cy as i32 - dy;
        if y >= 0 {
            points.insert((x as u16, y as u16));
        }
    }

    points
}

fn main() -> Result<()>{

    let input: String = std::fs::read_to_string("input.txt").unwrap();
    let registry = parse_registry(&input)?;
    let corners : Vec<_> = registry.iter().filter(|(_key,val)| val.len() == 2).map(|(i,_)| *i).collect();

    let distances_by_corners : Vec<_> = corners.iter().map(|c| compute_distances(&registry, *c)).collect();

    let pt1 = distances_by_corners.into_iter().reduce(|acc,e| acc.intersection(&e).copied().collect()).unwrap().drain().next().unwrap().0;

    println!("pt1: {pt1}");

    let distances_from_2026 : HashMap<u16, u16> = HashMap::from_iter(compute_distances(&registry,2026).drain());
    let circle1 = manhattan_circle((47,30), distances_from_2026[&1]);
    let circle2 = manhattan_circle((29,59), distances_from_2026[&2]);
    let circle3 = manhattan_circle((56,35), distances_from_2026[&3]);
    
//    let circle_center = manhattan_circle()

    println!("c1 {:?}", circle1);
    println!("c2 {:?}", circle2);
    println!("c3 {:?}", circle3);
    println!("intersection of the 3 {:?}", circle1.intersection(&circle2).copied().collect::<HashSet<_>>().intersection(&circle3));

    Ok(())

}
