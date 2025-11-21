use std::fs;

use crate::single_xor::detect_valid_xor;



fn entry() {
    // read the file
    let file_path = "./src/4.txt";
    println!("file path {file_path}");
    let contents = fs::read_to_string(file_path).expect("error reading file");

    // now loop through the string till you find a \n get the hex and score it.
    let hex_strings: Vec<&str> = contents.lines().collect();
    let mut best_score = 0;
    let mut best_line = String::new();

    for hex in hex_strings {
        let (score, result, _key) = detect_valid_xor(&hex);
        if(best_score<= score) {
            best_score = score;
            best_line = result;
        }
    }

    println!("result : {best_line}");
    println!("score : {best_score}");
}


#[cfg(test)]
mod tests {
    use crate::detect_single_xor::entry;

    #[test]
    fn test_detect() {
        entry();
    }
}