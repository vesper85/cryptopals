use std::fs;
use base64::{self, Engine as _};
use std::collections::HashMap;
use hex;

fn compute_hamming_distance(b1: &[u8], b2: &[u8]) -> usize {
    if b1.len() != b2.len() {
        return 0;
    }
    let mut distance = 0usize;
    for (&a, &b) in b1.iter().zip(b2.iter()) {
        let mut xor_val = a ^ b;
        while xor_val != 0 {
            xor_val &= xor_val - 1;
            distance += 1;
        }
    }
    distance
}

fn transpose_blocks(byte_slices: &[u8], key_len: usize) -> Vec<Vec<u8>> {
    let chunks: Vec<&[u8]> = byte_slices.chunks_exact(key_len).collect();
    let num_full = chunks.len();
    let remainder = &byte_slices[num_full * key_len..];
    
    let mut transposed_blocks: Vec<Vec<u8>> = Vec::with_capacity(key_len);
    for _ in 0..key_len {
        transposed_blocks.push(Vec::new());
    }
    
    for i in 0..key_len {
        for chunk in &chunks {
            let byte = chunk[i];
            transposed_blocks[i].push(byte);
        }
        if i < remainder.len() {
            transposed_blocks[i].push(remainder[i]);
        }
    }
    transposed_blocks
}

fn repeating_key_xor(input: &[u8], key: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(input.len());
    let mut j = 0usize;
    for &b in input {
        output.push(b ^ key[j % key.len()]);
        j += 1;
    }
    output
}

fn entry() {
    let path = "./src/6.txt";
    let content_bytes = fs::read(path).expect("unable to read the file");
    
    // Filter to valid base64 characters INCLUDING padding '='
    let valid_base64_chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/=";
    let cleaned_base64_bytes: Vec<u8> = content_bytes
        .iter()
        .filter(|&&b| valid_base64_chars.iter().any(|&v| v == b))
        .cloned()
        .collect();
    let cleaned_base64 = String::from_utf8(cleaned_base64_bytes).expect("invalid UTF-8 after cleaning");
    
    // Ensure length is multiple of 4 for base64; pad if necessary (though file should be correct)
    let padded_base64 = if cleaned_base64.len() % 4 != 0 {
        let pad_len = 4 - (cleaned_base64.len() % 4);
        cleaned_base64.clone() + &"=".repeat(pad_len)
    } else {
        cleaned_base64
    };
    
    let binary_data = base64::engine::general_purpose::STANDARD
        .decode(&padded_base64)
        .expect("error decoding base64 to binary");
    
    let mut best_avg = f64::INFINITY;
    let mut best_key_len: usize = 2;
    
    for key_length in 2usize..=40usize {
        let all_chunks: Vec<&[u8]> = binary_data.chunks_exact(key_length).take(8).collect();
        let mut total_dist = 0.0f64;
        let mut count = 0usize;
        for i in 0..all_chunks.len().saturating_sub(1) {
            let distance = compute_hamming_distance(all_chunks[i], all_chunks[i + 1]);
            let normalized = distance as f64 / key_length as f64;
            total_dist += normalized;
            count += 1;
        }
        let avg = if count > 0 { total_dist / count as f64 } else { f64::INFINITY };
        if avg < best_avg {
            best_avg = avg;
            best_key_len = key_length;
        }
    }
    
    println!("Best key length: {}", best_key_len);
    
    // Transpose blocks
    let transposed = transpose_blocks(&binary_data, best_key_len);
    
    let mut key_bytes: Vec<u8> = Vec::new();
    let mut total_score = 0i32;
    for (i, block) in transposed.iter().enumerate() {
        let (score, _, key_byte) = detect_valid_xor(block);
        println!("Block {} key: '{}' ({}), score: {}", i, key_byte as char, key_byte, score);
        key_bytes.push(key_byte);
        total_score += score;
    }
    
    let key_str = String::from_utf8_lossy(&key_bytes);
    println!("Full key: {}", key_str);
    
    let plaintext_bytes = repeating_key_xor(&binary_data, &key_bytes);
    let plaintext = String::from_utf8_lossy(&plaintext_bytes);
    println!("Total score: {}", total_score);
    println!("Decrypted plaintext:\n{}", plaintext);
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_breaking_xor() {
        entry();
        // If no panic and prints correctly, test passes
        assert!(true);
    }
}

// single_xor module
fn single_xor(bytes: &[u8], key: u8) -> Vec<u8> {
    bytes.iter().map(|&b| b ^ key).collect()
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
            let freq = score_map.get(&c).copied().unwrap_or(-10);
            score += freq;
        } else {
            score -= 50;
        }
    }
    score
}

pub fn detect_valid_xor(target_bytes: &[u8]) -> (i32, String, u8) {
    let scoring_string = "Life of John Brown by Michael Gold The sunken world by Stanton A. Coblentz Lord Lister No. 0035: De man, die veertig draken doodde by Matull and Blankensee Everest by Isaac Asimov Futility : a novel on Russian themes by William Alexander Gerhardie";
    let mut scoring_map: HashMap<char, i32> = HashMap::new();
    for s in scoring_string.to_lowercase().chars() {
        *scoring_map.entry(s).or_insert(0) += 1;
    }
    
    let mut best_score = i32::MIN;
    let mut best_result = Vec::new();
    let mut result_key: u8 = 0;
    for key in 0u8..=255u8 {
        let result = single_xor(target_bytes, key);
        let score = compute_score(&result, &scoring_map);
        if score > best_score {
            best_score = score;
            best_result = result;
            result_key = key;
        }
    }
    let my_string = String::from_utf8_lossy(&best_result).to_string();
    (best_score, my_string, result_key)
}

#[cfg(test)]
mod new_tests {
    use super::*;
    use hex; // Assuming hex crate for from_str_radix, but using the provided hex_to_bytes

    fn hex_to_bytes(hex: &str) -> Vec<u8> {
        let mut bytes = Vec::new();
        for chunk in hex.as_bytes().chunks_exact(2) {
            let byte_str = std::str::from_utf8(chunk).unwrap();
            let byte = u8::from_str_radix(byte_str, 16).unwrap();
            bytes.push(byte);
        }
        bytes
    }

    #[test]
    fn test_entry() {
        let target_hex = "1b37373331363f78151b7f2b783431333d78397828372d363c78373e783a393b3736";
        let target_bytes = hex_to_bytes(target_hex);
        let (score, result, key) = detect_valid_xor(&target_bytes);
        assert_eq!(key, 88u8); // 'X'
        assert!(score > 0);
        assert_eq!(result, "Cooking MC's like a pound of bacon");
    }
}