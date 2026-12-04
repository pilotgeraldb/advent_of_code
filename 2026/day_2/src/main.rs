use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead, BufReader};

fn main() -> io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);
    let result = process(reader);
    println!("{}", result);
    Ok(())
}

fn process<R: BufRead>(mut reader: R) -> i32 {
    //let mut result = 0;
    let letters = get_letters();
    let mut content = String::new();
    reader.read_to_string(&mut content).unwrap();
    let mut counts = get_counts(&content);
    let mut new_program = String::new();

    let mut c = 'r';
    for _ in 0..content.len() {
        new_program.push(c);
        use_char(c, &mut counts);
        c = next_furthest_char(c, &counts)
    }
    return get_score(&new_program, &letters);
}

fn get_letters() -> HashMap<char, i32> {
    return HashMap::from([('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6)]);
}

//rybryb
//rrbbyy

// r: 1
// b: 2
// y: 2

fn next_furthest_char(c: char, counts: &HashMap<char, i32>) -> char {
    let letters = get_letters();
    let mut max: i32 = 0;
    let mut nxt: char = 'r';
    for (ch, count) in counts {
        if *count < 1 {
            continue;
        }
        let l = *letters.get(&ch).unwrap();
        let l2 = *letters.get(&c).unwrap();
        let d = distance(l2, l);
        if d > max {
            max = d;
            nxt = *ch;
        }
    }
    return nxt;
}

fn use_char(c: char, counts: &mut HashMap<char, i32>) -> bool {
    if let Some(count) = counts.get_mut(&c) {
        if *count > 0 {
            *count -= 1;
            return true;
        }
    }
    false
}

fn get_score(content: &str, letters: &HashMap<char, i32>) -> i32 {
    let mut result = 0;
    let mut ptr = letters[&'r'];
    for c in content.chars() {
        let nxt = letters[&c];
        let d = distance(ptr, nxt);
        ptr = nxt;
        result += d;
    }
    result
}

fn get_counts(content: &str) -> HashMap<char, i32> {
    let mut h = HashMap::new();
    for c in content.chars() {
        *h.entry(c).or_insert(0) += 1;
    }
    h
}

fn distance(cur: i32, next: i32) -> i32 {
    if cur == next {
        return 6;
    }
    if cur < next {
        return next - cur;
    }
    return 6 - (cur - next);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process() {
        use std::io::Cursor;
        let reader = BufReader::new(Cursor::new(include_str!("../testData/input.txt")));
        assert_eq!(process(reader), 55);
    }

    #[test]
    fn test_get_score() {
        let cases = [
            ("vbgyor", 30),
            ("rvgyyyoooo", 55),
            ("vvvvvv", 35),
            ("roygbv", 11),
        ];

        let letters = get_letters();

        for (content, expected) in cases {
            let actual = get_score(content, &letters);

            assert_eq!(actual, expected, "failed for input: {}", content);
        }
    }

    #[test]
    fn test_next_furthest_char() {
        let p = "rybryb";
        let mut counts = get_counts(p);
        use_char('r', &mut counts);
        let actual = next_furthest_char('r', &counts);
        assert_eq!(actual, 'r');
    }
}

// 5865 too low
