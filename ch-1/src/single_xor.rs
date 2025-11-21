use std::{collections::HashMap, vec};

use hex::FromHexError;

fn single_xor(bytes: &[u8], key: u8) -> Vec<u8> {
    let res = bytes.iter().map(|&b| b ^ key).collect();
    res
}

fn compute_score(target: &[u8], score_map: &HashMap<char, i32>) -> i32 {
    let mut score = 0;
    for &b in target {
        if b >= 32 && b <= 126 {
            let c = if b.is_ascii_alphabetic() {
                (b.to_ascii_lowercase() as u8) as char
            } else {
                b as char
            };
            // Penalize unknown characters heavily.
            let freq = score_map.get(&c).copied().unwrap_or(-10);
            score += freq;
        } else {
            score -= 50
        }
    }
    score
}

fn hex_to_bytes(hex: &str) -> Vec<u8> {
    let mut bytes = Vec::new();
    for chunk in hex.as_bytes().chunks_exact(2) {
        // println!("chunk: {:?}", chunk);
        let byte_str = std::str::from_utf8(chunk).unwrap();
        // println!("byte_str: {}", byte_str);
        let byte = u8::from_str_radix(byte_str, 16).unwrap();
        // println!("byte: {}", byte);
        bytes.push(byte);
    }
    bytes
}

pub fn detect_valid_xor(target: &str) -> (i32, String, u8) {
    let scoring_string = "Life of John Brown by Michael Gold The sunken world by Stanton A. Coblentz Lord Lister No. 0035: De man, die veertig draken doodde by Matull and Blankensee Everest by Isaac Asimov Futility : a novel on Russian themes by William Alexander Gerhardie" ;
    // convert the string to characters frequency
    let mut scoring_map = HashMap::new();
    for s in scoring_string.to_lowercase().chars() {
        *scoring_map.entry(s).or_insert(0) += 1;
    }
    let sample_bytes  = hex_to_bytes(target);
    let mut best_score = 0;
    let mut best_result = Vec::new();
    let mut result_key: u8 = 0;
    for key in 0u8..=255u8 {
        let result = single_xor(&sample_bytes, key);
        let score = compute_score(&result, &scoring_map);

        if best_score < score {
            best_score = score;
            best_result = result;
            result_key = key;
        }
    }

    println!("score: {}", best_score);
    let my_string = String::from_utf8_lossy(&best_result);
    println!("String: {}", my_string);

    (best_score, my_string.to_string(), result_key)

}


#[cfg(test)] 
mod new_tests {
    use super::*;

    #[test]
    fn test_entry() {
        let target = "1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736";
        let score  = detect_valid_xor(&target);

        
    }
}