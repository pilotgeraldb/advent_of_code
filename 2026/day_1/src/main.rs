use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let result = process(reader);
    println!("Result: {}", result);
    Ok(())
}

fn process<R: BufRead>(reader: R) -> i32 {
    let mut counts: HashMap<i32, i32> = HashMap::new();
    for line in reader.lines() {
        let line = line.unwrap();
        let n: i32 = line.trim().parse().unwrap();
        *counts.entry(n).or_insert(0) += 1;
    }

    return find_least_common(&counts, 3).iter().product();
}

fn find_most_common(numbers: &HashMap<i32, i32>, count: usize) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (&number, &count) in numbers {
        heap.push((count, number));
    }

    let mut result = Vec::new();
    for _ in 0..count {
        if let Some((_, number)) = heap.pop() {
            result.push(number);
        }
    }
    result
}

fn find_least_common(numbers: &HashMap<i32, i32>, count: usize) -> Vec<i32> {
    let mut heap = BinaryHeap::new();
    for (&number, &count) in numbers {
        heap.push(Reverse((count, number)));
    }

    let mut result = Vec::new();
    for _ in 0..count {
        if let Some(Reverse((_, number))) = heap.pop() {
            result.push(number);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        use std::io::Cursor;
        let reader = BufReader::new(Cursor::new(include_str!("../testData/input.txt")));
        assert_eq!(process(reader), 186276);
    }
}
