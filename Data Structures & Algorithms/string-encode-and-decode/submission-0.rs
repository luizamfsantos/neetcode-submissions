impl Solution {
    pub fn encode(strs: Vec<String>) -> String {
        let mut out = String::new();
        for s in strs {
            out.push_str(&format!("{}#{}", s.len(), s));
        }
        out
    }

    pub fn decode(s: String) -> Vec<String> {
        let mut res = Vec::new();
        let bytes = s.as_bytes();
        let mut i = 0;

        while i < bytes.len() {
            let mut j = i;
            while bytes[j] != b'#' {
                j += 1;
            }
            let len: usize = s[i..j].parse().unwrap();
            let start = j + 1;
            let end = start + len;
            res.push(s[start..end].to_string());
            i = end;
        }
        res
    }
}
