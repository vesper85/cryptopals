use std::fs;
use base64::{self, Engine as _};
use std::convert::TryInto;
use crate::single_xor::detect_valid_xor;

fn compute_hamming_distance(b1: &[u8], b2: &[u8]) -> u8 {
    if b1.len() != b2.len() {
        return 0;
    }
    let mut distance = 0;
    for (a,b) in b1.iter().zip(b2.iter()) {
        let mut xorVal = a ^ b;
        while xorVal != 0 {
            xorVal = xorVal & (xorVal - 1);
            distance+=1;
        }
    }
    distance
}

fn transpose_blocks(byte_slices: &[u8], key_len: usize) -> Vec<Vec<u8>> {
    // 1. Collect the Chunks
    // We must collect the chunks into a vector so we can access them by index.
    // .collect() infers the type as Vec<&[u8]>
    let chunks: Vec<&[u8]> = byte_slices
        .chunks_exact(key_len)
        .collect();

    // 2. Initialize the Transposed Blocks Vector
    // This will hold `key_len` number of new blocks (columns).
    let mut transposed_blocks: Vec<Vec<u8>> = Vec::with_capacity(key_len);
    for _ in 0..key_len {
        transposed_blocks.push(Vec::new());
    }

    // 3. Transpose (Iterate Columns then Rows)
    // 'i' represents the index within the block (0 to key_len - 1), which
    // corresponds to the key byte K_i.
    for i in 0..key_len {
        // 'chunk' represents each original block (row).
        for chunk in &chunks {
            // Get the i-th byte from the current block and push it
            // to the i-th transposed block (column).
            let byte = chunk[i];
            transposed_blocks[i].push(byte);
        }
    }

    // 4. Handle the Remainder (Optional, but recommended)
    // chunks_exact() leaves a remainder; you should add those bytes if needed.
    // Example: byte_slices.chunks_exact(key_len).remainder()

    transposed_blocks
}

fn entry() {
    let path = "./src/6.txt";
    let content = fs::read_to_string(path).expect("unable to read the file");
    
    let cleaned_base64: String = content.chars()
    .filter(|c| !c.is_whitespace())
    .collect();

    let binary_data = base64::engine::general_purpose::STANDARD.decode(cleaned_base64).expect("error decoding base64 to binary");
    // let hex_content = hex::encode(binary_data);
    let byte_slices: &[u8] = binary_data.as_ref();

    let mut best_key_len = 0;
    let mut best_normalized_distance = f64::MAX;
    
    for key_length in 2..=40 {
        let mut sum = 0.0; 
        let mut count = 0; 
        
        let iter1 = byte_slices.chunks_exact(key_length);
        let iter2 = byte_slices.chunks_exact(key_length).skip(1);
        
        for (chunk1, chunk2) in iter1.zip(iter2) {
            let distance = compute_hamming_distance(chunk1, chunk2);
            sum += distance as f64 / key_length as f64;
            count += 1;
        }
        
        if count > 0 { 
            let avg = sum / count as f64;
            
            if avg < best_normalized_distance {
                best_normalized_distance = avg;
                best_key_len = key_length;
            }
        }
    }
    
    println!("best keylength: {}", best_key_len);
    println!("best normalized distance: {:.4}", best_normalized_distance);
    // transpose it
    let transposed = transpose_blocks(byte_slices, best_key_len as usize);

    let mut best_score = 0;
    let mut best_line = String::new();
    let mut best_key:u8 = 0;
    let mut full_key = Vec::new();
    for hex in transposed {
        let hex_string = hex::encode(&hex);
        let (score, result, key) = detect_valid_xor(&hex_string);
        println!("hex_string:{hex_string}");
        println!("key: {key}");
        full_key.push(key);
        if(best_score<= score) {
            best_score = score;
            best_line = result;
        }
    }
    println!("Full key: {}", String::from_utf8_lossy(&full_key));


}


#[cfg(test)]
mod tests {
    use crate::break_repeating_xor::{compute_hamming_distance, entry};

    #[test]
    fn test_breaking_xor() {
        // let str1 = "this is a test";
        // let str2 = "wokka wokka!!!";
        // let result = compute_hamming_distance(str1.as_bytes(), str2.as_bytes());
        // println!("result:{result}")
        entry();
    }
}