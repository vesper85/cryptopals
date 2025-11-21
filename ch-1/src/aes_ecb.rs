use openssl::symm::{encrypt,decrypt,Cipher};
use base64::prelude::*;

pub fn aes_ecb(data: &[u8], key: &str) -> Vec<u8> {
    let cipher_text = decrypt(Cipher::aes_128_ecb(), key.as_bytes(), None, data).expect("Error decrypting");
    cipher_text
}

#[cfg(test)]
pub mod tests {
    use std::fs;

    use base64::{Engine, prelude::BASE64_STANDARD};

    use crate::aes_ecb::aes_ecb;

    #[test]
    fn test_aes_ecb(){
        let file_path = "./src/7.txt";
        let content = fs::read_to_string(file_path).expect("Error reading").replace("\n", "");
        let raw_bytes = BASE64_STANDARD.decode(content).expect("Invalid base64");
        // utf-8 (base64) -> utf-8(hex)
        let key = "YELLOW SUBMARINE";

        let result = aes_ecb(&raw_bytes, key);
        let result_string = String::from_utf8(result)
            .expect("Decrypted data was not valid UTF-8");

        println!("Decrypted Text:\n{}", result_string);
    }
}