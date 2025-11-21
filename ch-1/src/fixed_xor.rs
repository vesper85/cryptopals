use hex::{self, FromHexError};

fn fixed_xor(a: &str, b: &str) -> Result<String, FromHexError> {
    // check if straing a and b are of equal length
    assert_eq!(a.len(), b.len());

    // xor a and b
    let hex_a = hex::decode(a)?;
    let hex_b = hex::decode(b)?;
    // let xored = hex_a.iter().zip(hex_b.iter()).map(|(&a, &b)| a ^ b).collect();
    let xored: Vec<u8> = hex_a
        .iter()
        .zip(hex_b.iter())  // Pair bytes from both vectors
        .map(|(&a, &b)| a ^ b)  // XOR each pair
        .collect();

    Ok(hex::encode(xored))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_fixed_xor() {
        let input1 = "1c0111001f010100061a024b53535009181c";
        let input2 = "686974207468652062756c6c277320657965";
        let expected = "746865206b696420646f6e277420706c6179";

        let result = fixed_xor(input1, input2).unwrap();
        assert_eq!(result, expected);
    }
}