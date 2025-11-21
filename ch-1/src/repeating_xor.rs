use hex::encode;

fn repeating_xor_fn(target: &str, key: &str) -> String {
    let mut xored_bytes = Vec::new();
    let mut key_bytes = Vec::new();
    let mut idx = 0;
    for kb in key.as_bytes() {
        key_bytes.push(kb);
    }
    for byte in target.as_bytes() {
        if(key_bytes.len() == idx) {
            idx = 0;
        }
        let bx = byte ^ key_bytes[idx];
        xored_bytes.push(bx);
        idx+=1;
    }

    // convert decimal to hex
    encode(xored_bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn run() {
        let target = "Burning 'em, if you ain't quick and nimble \nI go crazy when I hear a cymbal";
        let key = "ICE";
        let targets: Vec<&str> = target.lines().collect();
        for t in targets {
            let result = repeating_xor_fn(t, key);
            println!("result: {result}")
        }
    }
}